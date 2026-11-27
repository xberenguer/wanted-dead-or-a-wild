use wanted_round::win_groups::{self, Error, Group, Multipliers, Win};
const FIXTURE: &[u8] = include_bytes!("fixtures/win_groups/source-cases.bin");
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let out = self.0[..N].try_into().unwrap();
        self.0 = &self.0[N..];
        out
    }
    fn byte(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn word(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn dword(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    fn money(&mut self) -> i64 {
        i64::from_le_bytes(self.take())
    }
    fn base(&mut self) -> Option<i64> {
        let present = self.byte() != 0;
        let amount = self.money();
        present.then_some(amount)
    }
}
#[test]
fn all_literal_source_groups_amounts_masks_counts_order_and_truthiness_match() {
    let mut r = Reader(FIXTURE);
    assert_eq!(&r.take::<8>(), b"WINGRP01");
    let cases = r.word();
    assert_eq!(cases, 250);
    let mut rejected = 0;
    for case in 0..cases {
        let size = r.byte();
        let failure = r.byte() != 0;
        let mut inputs = Vec::new();
        for _ in 0..size {
            let symbol = r.byte();
            let mask = r.dword();
            let count = r.byte();
            let amount = r.money();
            let base_amount = r.base();
            let present = r.byte() != 0;
            let len = r.byte();
            let values = core::array::from_fn(|_| r.word());
            inputs.push(Win {
                symbol,
                mask,
                count,
                amount,
                base_amount,
                multipliers: present.then_some(Multipliers { values, len }),
            });
        }
        let original = inputs.clone();
        let result = win_groups::group(&inputs);
        if failure {
            assert!(
                matches!(result, Err(Error::MissingBaseAmount)),
                "source failure case{case}"
            );
            rejected += 1;
        } else {
            let expected_size = r.byte();
            let any_multipliers = r.byte() != 0;
            let expected: Vec<Group> = (0..expected_size)
                .map(|_| Group {
                    first_index: r.byte(),
                    mask: r.dword(),
                    count: r.byte(),
                    amount: r.money(),
                    base_amount: r.base(),
                })
                .collect();
            let actual = result.unwrap();
            assert_eq!(actual.as_slice(), expected, "source case{case}");
            assert_eq!(
                actual.any_win_multipliers(),
                any_multipliers,
                "array truthiness case{case}"
            );
            for group in actual.as_slice() {
                assert_eq!(
                    actual.first(group),
                    inputs.get(usize::from(group.first_index))
                );
            }
        }
        // The source mutates its first event. This presentation adapter returns
        // that semantic mutation separately; it never changes the paid inputs.
        assert_eq!(inputs, original);
    }
    assert_eq!(rejected, 35);
    assert!(r.0.is_empty(), "unconsumed independent fixture");
}

#[test]
fn invalid_native_shapes_fail_without_touching_the_inputs() {
    let valid = Win {
        symbol: 1,
        mask: 7,
        count: 3,
        amount: 100,
        base_amount: None,
        multipliers: None,
    };
    assert!(matches!(
        win_groups::group(&[valid; 16]),
        Err(Error::Capacity)
    ));
    let bad = Win {
        mask: 1 << 25,
        ..valid
    };
    assert!(matches!(win_groups::group(&[bad]), Err(Error::Mask)));
    let bad = Win {
        multipliers: Some(Multipliers {
            values: [2; 5],
            len: 6,
        }),
        ..valid
    };
    assert!(matches!(win_groups::group(&[bad]), Err(Error::Multipliers)));
}

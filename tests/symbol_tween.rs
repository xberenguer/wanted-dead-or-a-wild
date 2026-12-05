use wanted_round::{
    renderer_admission::Registration,
    symbol_tween::{self as st, Duration},
    text_tween::{Completion, Error, Object, State},
};
const IDS: [u8; 10] = [4, 5, 6, 119, 120, 121, 122, 123, 124, 125];
fn recipe(index: usize) -> st::Recipe {
    st::registration(Registration::from_index(IDS[index]).unwrap()).unwrap()
}
struct Reader {
    bytes: &'static [u8],
    at: usize,
}
impl Reader {
    fn byte(&mut self) -> u8 {
        let v = self.bytes[self.at];
        self.at += 1;
        v
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    fn f64(&mut self) -> f64 {
        let i = self.at;
        self.at += 8;
        f64::from_le_bytes(self.bytes[i..self.at].try_into().unwrap())
    }
    fn state(&mut self) -> State {
        State {
            scale: core::array::from_fn(|_| self.f64()),
            color: core::array::from_fn(|_| self.f64()),
        }
    }
}
#[test]
fn actual_symbol_recipes_properties_and_completion_order_match_original_nt() {
    let mut r = Reader {
        bytes: include_bytes!("fixtures/symbol_tween/traces.bin"),
        at: 8,
    };
    assert_eq!(&r.bytes[..8], b"STWN\x01\0\0\0");
    assert_eq!(r.byte(), 120);
    let (mut frames, mut completions) = (0, 0);
    for case in 0..120 {
        let index = r.byte() as usize;
        let scenario = r.byte();
        let n = r.byte();
        let deltas: Vec<_> = (0..n).map(|_| r.f64()).collect();
        let delay = r.f64();
        let mut object = Object::with_state(r.state()).unwrap();
        let authored = recipe(index);
        let batch = st::calculate(Some(authored.start), delay).unwrap();
        assert_eq!(batch.duration.to_bits(), r.f64().to_bits());
        let count = r.u16();
        assert_eq!(object.begin(batch.as_slice()), Ok(1));
        for frame in 0..count {
            if frame == 5 && scenario == 1 {
                object
                    .sync_state(State {
                        scale: [1.8, 0.3, 0.9, 1.],
                        color: [0.9, 0.1, 0.4, 0.7],
                    })
                    .unwrap();
            }
            if frame == 8 && scenario == 2 {
                assert_eq!(object.begin(recipe(7).start), Ok(2));
            }
            if frame == 8 && scenario == 3 {
                assert_eq!(object.begin(&[]), Ok(2));
            }
            if frame > 0 {
                object
                    .advance(deltas[(frame as usize - 1) % deltas.len()])
                    .unwrap();
            }
            let expected = r.state();
            let got = object.state();
            for (got, expected) in got
                .scale
                .into_iter()
                .chain(got.color)
                .zip(expected.scale.into_iter().chain(expected.color))
            {
                assert!(
                    (got - expected).abs() < 1e-12,
                    "case{case} recipe{index} scenario{scenario} frame{frame}: {got} != {expected}"
                );
            }
            for _ in 0..r.byte() {
                let group = r.byte() as u32;
                let success = r.byte() != 0;
                assert_eq!(
                    object.next_completion(),
                    Some(Completion { group, success }),
                    "case{case} frame{frame}"
                );
                completions += 1;
            }
            assert_eq!(
                object.next_completion(),
                None,
                "extra callback case{case} frame{frame}"
            );
            frames += 1;
        }
        assert!(!object.active());
    }
    assert_eq!((frames, completions), (21720, 180));
    assert_eq!(r.at, r.bytes.len());
}
#[test]
fn recipes_preserve_all_registration_copies_and_null_empty_undefined() {
    for symbol in 0..17 {
        for profile in 4..=6 {
            let actual =
                st::registration(Registration::from_index(symbol * 7 + profile).unwrap()).unwrap();
            let original = recipe((profile - 4) as usize);
            assert_eq!(format!("{actual:?}"), format!("{original:?}"));
            assert!(actual.end.unwrap().is_empty());
        }
    }
    assert_eq!(recipe(0).duration, Duration::Seconds(0.1));
    for i in 1..9 {
        assert_eq!(recipe(i).duration, Duration::Undefined);
        assert!(recipe(i).duration.number().is_nan());
    }
    assert_eq!(recipe(9).duration, Duration::Null);
    assert_eq!(recipe(9).duration.number(), 0.);
    for i in 3..10 {
        assert!(recipe(i).end.is_none());
    }
    assert!(st::registration(Registration::from_index(0).unwrap()).is_err());
}
#[test]
fn per_cell_clones_leave_authored_delays_untouched_and_max_keeps_js_semantics() {
    let r = recipe(0);
    let before = format!("{:?}", r.start);
    let b = st::calculate(Some(r.start), 0.23).unwrap();
    for (source, cloned) in r.start.iter().zip(b.as_slice()) {
        assert_eq!(cloned.delay, source.delay + 0.23);
    }
    assert_eq!(format!("{:?}", r.start), before);
    assert!(st::maximum(f64::NAN, 1.).is_nan());
    assert!(st::maximum(1., f64::NAN).is_nan());
    assert_eq!(st::maximum(-0., -0.).to_bits(), (-0f64).to_bits());
    assert_eq!(st::maximum(-0., 0.).to_bits(), 0f64.to_bits());
    assert_eq!(st::maximum(0., -0.).to_bits(), 0f64.to_bits());
    for d in [-1., f64::NAN, f64::INFINITY] {
        assert!(st::calculate(Some(r.start), d).is_err());
    }
    assert_eq!(st::calculate(None, 0.5).unwrap().duration, 0.);
    assert_eq!(st::calculate(Some(&[]), 0.5).unwrap().duration, 0.);
}
#[test]
fn invalid_external_target_state_is_atomic() {
    let mut o = Object::new();
    o.begin(recipe(0).start).unwrap();
    let before = o.state();
    let mut bad = before;
    bad.color[2] = f64::NAN;
    assert_eq!(o.sync_state(bad), Err(Error::Input));
    assert_eq!(o.state(), before);
    o.advance(0.05).unwrap();
    assert!(o.state().scale[0] > 1.);
    assert!(Object::with_state(bad).is_err());
}

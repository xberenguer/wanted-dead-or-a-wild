use core::mem::MaybeUninit;
use wanted_round::win_key::{Error, Fields, Key, Keys};

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn byte(&mut self) -> u8 {
        let x = self.0[0];
        self.0 = &self.0[1..];
        x
    }
    fn short(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    fn text_len(&mut self, n: usize) -> &'a str {
        let (s, rest) = self.0.split_at(n);
        self.0 = rest;
        core::str::from_utf8(s).unwrap()
    }
    fn text(&mut self) -> &'a str {
        let n = self.short() as usize;
        self.text_len(n)
    }
    fn array(&mut self) -> Option<Vec<u16>> {
        if self.byte() == 0 {
            return None;
        }
        let n = self.byte();
        Some((0..n).map(|_| self.short()).collect())
    }
}
#[test]
fn all_literal_original_key_spellings_match() {
    let bytes = include_bytes!("fixtures/win_keys/source-keys.bin");
    assert_eq!(&bytes[..8], b"WKEYSC01");
    let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let mut r = Reader(&bytes[12..]);
    for case in 0..count {
        let n = r.short();
        let symbol = if n == 65535 {
            None
        } else {
            Some(r.text_len(n as usize))
        };
        let mask = r.text();
        let count = r.text();
        let amount = r.text();
        let position = if r.byte() == 0 {
            None
        } else {
            Some([r.text(), r.text()])
        };
        let multipliers = r.array();
        let ids = r.array();
        let expected = r.text();
        let actual = Key::<512>::encode(Fields {
            symbol,
            mask,
            count,
            amount,
            position,
            multipliers: multipliers.as_deref(),
            payline_ids: ids.as_deref(),
        })
        .unwrap();
        assert_eq!(actual.as_str(), expected, "original case {case}");
    }
    assert_eq!(count, 808);
    assert!(r.0.is_empty());
}
fn key(multipliers: Option<&[u16]>, ids: Option<&[u16]>) -> Key<192> {
    Key::native(Some(3), 31, 5, 100, multipliers, None, ids).unwrap()
}
#[test]
fn intentional_collisions_and_distinct_order_are_preserved() {
    assert_eq!(key(None, None), key(Some(&[0]), Some(&[])));
    assert_ne!(key(None, None), key(Some(&[]), None));
    assert_eq!(key(None, Some(&[1, 23])), key(None, Some(&[31, 2])));
    assert_ne!(key(Some(&[2, 3]), None), key(Some(&[3, 2]), None));
    assert!(
        key(Some(&[2, 3]), Some(&[1, 23]))
            .as_str()
            .ends_with("3_2231_")
    );
}
#[test]
fn leases_prevent_aliasing_and_eviction_until_all_real_owners_release() {
    let mut storage = MaybeUninit::<Keys<1, 192>>::uninit();
    let keys = Keys::initialize(&mut storage).unwrap();
    let original = key(None, None);
    let collision = key(Some(&[0]), Some(&[]));
    let id = keys.intern(&original).unwrap();
    let same = keys.intern(&collision).unwrap();
    assert_eq!(id, same);
    assert_eq!(keys.leases(id), Ok(2));
    keys.retain(id).unwrap();
    assert_eq!(keys.leases(id), Ok(3));
    assert_eq!(keys.intern(&key(Some(&[]), None)), Err(Error::Capacity));
    assert_eq!(keys.key(id).unwrap(), &original);
    keys.release(id).unwrap();
    keys.release(id).unwrap();
    assert_eq!(keys.occupied(), 1);
    keys.release(id).unwrap();
    assert_eq!(keys.occupied(), 0);
    let newer = keys.intern(&original).unwrap();
    assert_ne!(newer, id);
    assert_eq!(keys.release(id), Err(Error::Stale));
    assert_eq!(keys.retain(id), Err(Error::Stale));
    assert_eq!(keys.leases(newer), Ok(1));
}
#[test]
fn bounded_encoding_rejects_without_truncation() {
    assert_eq!(
        Key::<8>::native(None, 0, 0, 0, None, None, None),
        Err(Error::Capacity)
    );
    assert_eq!(
        Key::<192>::native(None, 1 << 25, 0, 0, None, None, None),
        Err(Error::Input)
    );
    let k = Key::<192>::native(
        None,
        (1 << 25) - 1,
        75,
        u64::MAX,
        Some(&[65535; 5]),
        None,
        Some(&[65535; 15]),
    );
    assert!(k.is_ok());
    let mut zero = MaybeUninit::<Keys<0, 192>>::uninit();
    assert!(Keys::initialize(&mut zero).is_err());
}

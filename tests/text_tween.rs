use wanted_round::{
    text_tween::{self, Channel, Completion, Curve, Error, Object, Tween},
    win_sequence::TextVariant,
};
const GOLDEN: &[u8] = include_bytes!("fixtures/text_tween/traces.bin");
const VARIANTS: [TextVariant; 11] = [
    TextVariant::BaseManual,
    TextVariant::SuperLow,
    TextVariant::BaseAutoplayNormal,
    TextVariant::BaseAutoplayTurbo,
    TextVariant::TrainTurbo,
    TextVariant::TrainNormal,
    TextVariant::MultiplierNormal,
    TextVariant::MultiplierTurbo,
    TextVariant::IdleNormal,
    TextVariant::IdleTurbo,
    TextVariant::IdleSuper,
];
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        let v = self.bytes[self.at];
        self.at += 1;
        v
    }
    fn f64(&mut self) -> f64 {
        let at = self.at;
        self.at += 8;
        f64::from_le_bytes(self.bytes[at..at + 8].try_into().unwrap())
    }
}
#[test]
fn all_authored_text_vectors_and_future_order_match_literal_nt_replay() {
    assert_eq!(&GOLDEN[..8], b"WTWN\x01\0\0\0");
    let mut r = Reader {
        bytes: GOLDEN,
        at: 8,
    };
    let cases = r.byte();
    assert_eq!(cases, 66);
    let mut frames = 0;
    for case in 0..cases {
        let variant = VARIANTS[r.byte() as usize];
        let n = r.byte() as usize;
        let dt: Vec<_> = (0..n).map(|_| r.f64()).collect();
        let end = r.byte();
        let count = r.byte();
        let mut object = Object::new();
        assert_eq!(object.begin(text_tween::start_recipe(variant)), Ok(1));
        for frame in 0..count {
            if frame == end {
                assert_eq!(object.begin(text_tween::end_recipe(variant)), Ok(2));
            }
            if frame > 0 {
                object.advance(dt[(frame as usize - 1) % dt.len()]).unwrap();
            }
            let state = object.state();
            for got in state.scale.into_iter().chain(state.color) {
                let expected = r.f64();
                assert!(
                    (got - expected).abs() < 1e-12,
                    "case{case} {variant:?} frame{frame}: {got} != {expected}"
                );
            }
            let events = r.byte();
            for _ in 0..events {
                let group = r.byte() as u32;
                let success = r.byte() != 0;
                assert_eq!(
                    object.next_completion(),
                    Some(Completion { group, success }),
                    "case{case} frame{frame}"
                );
            }
            assert_eq!(
                object.next_completion(),
                None,
                "unexpected event case{case} frame{frame}"
            );
            frames += 1;
        }
        assert!(!object.active(), "source run completed all groups");
    }
    assert_eq!(frames, 6006);
    assert_eq!(r.at, GOLDEN.len());
}
#[test]
fn zero_tween_waits_for_a_later_object_update_and_invalid_requests_preserve_state() {
    let mut object = Object::new();
    let step = Tween {
        channel: Channel::Scale,
        to: [Some(0.), Some(0.), None, None],
        from: None,
        delay: 0.,
        duration: 0.,
        curve: Curve::Linear,
    };
    let before = object.state();
    for bad in [f64::NAN, f64::INFINITY, -0.1] {
        assert_eq!(object.advance(bad), Err(Error::Input));
        assert_eq!(object.state(), before);
        assert_eq!(
            object.begin(&[Tween {
                duration: bad,
                ..step
            }]),
            Err(Error::Input)
        );
        assert_eq!(object.state(), before);
    }
    assert_eq!(object.begin(&[step]), Ok(1));
    assert_eq!(object.state().scale, [0., 0., 1., 1.]);
    assert_eq!(object.next_completion(), None);
    assert!(object.active());
    object.advance(0.).unwrap();
    assert_eq!(
        object.next_completion(),
        Some(Completion {
            group: 1,
            success: true
        })
    );
    assert!(!object.active());
}

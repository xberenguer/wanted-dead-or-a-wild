use wanted_round::{
    countup,
    text_presentation::{
        fit::Bounds,
        layer::Layer,
        owners::OwnerEvent,
        resources::{matrix::Affine, Money},
        Event, Input, Multipliers,
    },
    win_sequence::TextVariant,
};
const VARIANTS: [TextVariant; 11] = {
    use TextVariant::*;
    [
        BaseManual,
        SuperLow,
        BaseAutoplayNormal,
        BaseAutoplayTurbo,
        TrainTurbo,
        TrainNormal,
        MultiplierNormal,
        MultiplierTurbo,
        IdleNormal,
        IdleTurbo,
        IdleSuper,
    ]
};
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        let v = self.0[0];
        self.0 = &self.0[1..];
        v
    }
    fn short(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    fn double(&mut self) -> f64 {
        let mut a = [0; 8];
        for v in &mut a {
            *v = self.byte()
        }
        f64::from_le_bytes(a)
    }
    fn vector<const N: usize>(&mut self) -> [f64; N] {
        core::array::from_fn(|_| self.double())
    }
    fn bounds(&mut self) -> Option<Bounds> {
        if self.byte() == 0 {
            None
        } else {
            Some(Bounds {
                min: self.vector(),
                max: self.vector(),
            })
        }
    }
    fn text(&mut self) -> String {
        let len = self.byte() as usize;
        let s = core::str::from_utf8(&self.0[..len]).unwrap().to_owned();
        self.0 = &self.0[len..];
        s
    }
}
fn close(a: f64, b: f64, scope: &str) {
    assert!((a - b).abs() < 1e-10, "{scope}: {a} != {b}")
}
fn boxes(a: Option<Bounds>, b: Option<Bounds>, scope: &str) {
    match (a, b) {
        (Some(a), Some(b)) => {
            for (x, y) in a
                .min
                .into_iter()
                .chain(a.max)
                .zip(b.min.into_iter().chain(b.max))
            {
                close(x, y, scope)
            }
        }
        (None, None) => {}
        _ => panic!("{scope}: {a:?} != {b:?}"),
    }
}

const MONEY: Money<'static> = Money {
    decimal_digits: 2,
    decimal_separator: Some("."),
    thousand_separator: None,
};
fn callback<const N: usize, const T: usize>(
    layer: &mut Layer<N, T>,
    event: OwnerEvent,
    events: &mut Vec<OwnerEvent>,
) {
    if let OwnerEvent::Actor {
        handle,
        event: Event::GateReady,
    } = event
    {
        layer.end(handle).unwrap()
    }
    events.push(event);
}
fn registration<const N: usize, const T: usize>(
    layer: &mut Layer<N, T>,
    variant: TextVariant,
    dt: f64,
    model: Affine,
    allowed: Bounds,
    events: &mut Vec<OwnerEvent>,
) {
    layer.begin_registration_update(variant, dt).unwrap();
    while let Some(e) = layer
        .next_registration_event(model, MONEY, |_| Some(allowed))
        .unwrap()
    {
        callback(layer, e, events)
    }
}
#[test]
fn retained_owner_resources_match_all_6957_original_frames_with_actual_registration_timers() {
    let data = include_bytes!("fixtures/text_resources/resource-source.bin");
    assert_eq!(&data[..8], b"WRSC\x01\0\0\0");
    let mut r = Reader(&data[8..]);
    assert_eq!(r.short(), 126);
    let mut frames = 0;
    for case in 0..126 {
        let variant = VARIANTS[r.byte() as usize];
        let mult = r.byte() != 0;
        let env = r.byte();
        let dn = r.byte();
        let count = r.short();
        let deltas: Vec<_> = (0..dn).map(|_| r.double()).collect();
        let model = Affine::trs(r.vector(), r.vector());
        let allowed = Bounds {
            min: r.vector(),
            max: r.vector(),
        };
        let mut arena = Box::<Layer<4, 8>>::new_uninit();
        let layer = Layer::initialize(&mut arena).unwrap();
        let h = layer
            .start(
                variant,
                7,
                Input {
                    amount: if mult { 10. } else { 2. },
                    base_amount: mult.then_some(2.),
                    multipliers: mult.then_some(Multipliers {
                        values: [2., 3., 0., 0., 0.],
                        len: 2,
                    }),
                },
                [0., 0., 0.2],
            )
            .unwrap();
        assert!(layer.view(h).is_none());
        let mut events = Vec::new();
        let mut warmup = 0;
        loop {
            registration(
                layer,
                variant,
                deltas[warmup % deltas.len()],
                model,
                allowed,
                &mut events,
            );
            if layer.next_created_after(0).is_some() {
                break;
            }
            warmup += 1;
            assert!(warmup < 100);
        }
        assert_eq!(
            warmup % deltas.len(),
            0,
            "source normalizes the first birth to a complete delta cycle"
        );
        for frame in 0..count {
            let scope = format!("case{case} {variant:?} mult{mult} env{env} frame{frame}");
            let removed = r.byte() != 0;
            let av = r.byte() != 0;
            let mv = r.byte() != 0;
            let fit = r.vector::<3>();
            let expected_bounds = r.bounds();
            let expected_measured = r.bounds();
            let strings = [r.text(), r.text()];
            for _ in 0..2 {
                let _world = r.bounds();
                if r.byte() != 0 {
                    let _ = r.vector::<6>();
                }
            }
            let numbers = r.vector::<7>();
            let dt = deltas[frame as usize % deltas.len()];
            if frame > 0 {
                registration(layer, variant, dt, model, allowed, &mut events)
            }
            layer.begin_owner_update(h, dt).unwrap();
            while let Some(e) = layer
                .next_owner_event(model, MONEY, |_| Some(allowed))
                .unwrap()
            {
                callback(layer, e, &mut events)
            }
            if removed {
                assert!(layer.view(h).is_none(), "{scope}");
                assert_eq!(layer.occupied(), 0)
            } else {
                let v = layer.view(h).unwrap();
                assert_eq!((v.key, v.variant), (7, variant));
                let s = v.snapshot;
                assert_eq!(
                    (
                        s.countup.amount_pose.visible,
                        s.countup.multiplier_pose.visible
                    ),
                    (av, mv),
                    "{scope}"
                );
                for (a, b) in [
                    s.countup.amount,
                    s.countup.multiplier,
                    s.outer.scale[0],
                    s.outer.color[0],
                    s.outer.color[1],
                    s.outer.color[2],
                    s.outer.color[3],
                ]
                .into_iter()
                .zip(numbers)
                {
                    close(a, b, &scope)
                }
                let f = v.resources.fitting();
                for (a, b) in [f.scale, f.x, f.y].into_iter().zip(fit) {
                    close(a, b, &scope)
                }
                boxes(
                    v.resources.bounds(s, model).unwrap(),
                    expected_bounds,
                    &scope,
                );
                boxes(v.resources.measured(), expected_measured, &scope);
                for i in 0..2 {
                    assert_eq!(v.resources.numbers()[i].text(), strings[i], "{scope}")
                }
            }
            frames += 1;
        }
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(
                    e,
                    OwnerEvent::Actor {
                        event: Event::Countup(countup::Event::Show { .. }),
                        ..
                    }
                ))
                .count(),
            1
        );
        assert!(events.iter().any(|e| matches!(
            e,
            OwnerEvent::Actor {
                event: Event::Removed,
                ..
            }
        )));
        assert!(layer.usable());
    }
    assert_eq!(frames, 6957);
    assert!(r.0.is_empty());
}
#[test]
fn shared_layer_preserves_delayed_birth_order_duplicate_tails_and_stale_handle_isolation() {
    let mut arena = Box::<Layer<4, 8>>::new_uninit();
    let l = Layer::initialize(&mut arena).unwrap();
    let input = Input {
        amount: 2.,
        base_amount: None,
        multipliers: None,
    };
    let allowed = Bounds {
        min: [-2., -2., -10.],
        max: [2., 2., 10.],
    };
    let slow = l
        .start(TextVariant::TrainNormal, 1, input, [0., 0., 0.2])
        .unwrap();
    let old = l
        .start(TextVariant::BaseManual, 9, input, [0., 0., 0.2])
        .unwrap();
    let new = l
        .start(TextVariant::BaseManual, 9, input, [0., 0., 0.2])
        .unwrap();
    assert_ne!(old, new);
    assert_eq!(l.lookup(TextVariant::BaseManual, 9), Some(new));
    let mut events = Vec::new();
    let mut created = Vec::new();
    for _ in 0..130 {
        for variant in [TextVariant::BaseManual, TextVariant::TrainNormal] {
            registration(l, variant, 0.04, Affine::IDENTITY, allowed, &mut events)
        }
        let mut birth = 0;
        while let Some((h, b)) = l.next_created_after(birth) {
            birth = b;
            if !created.contains(&h) {
                created.push(h)
            }
            l.begin_owner_update(h, 0.04).unwrap();
            while let Some(e) = l
                .next_owner_event(Affine::IDENTITY, MONEY, |_| Some(allowed))
                .unwrap()
            {
                callback(l, e, &mut events)
            }
        }
    }
    // The Base registration precedes Train on frame two, when both its skipped
    // zero-delay callback and Train's 50ms delay are ready.
    assert_eq!(created, [old, new, slow]);
    assert_eq!(l.occupied(), 0);
    assert!(l.usable());
    let reused = l
        .start(TextVariant::BaseManual, 10, input, [0., 0., 0.2])
        .unwrap();
    assert_ne!(reused, old);
    assert!(l.end(old).is_err());
    assert_eq!(l.lookup(TextVariant::BaseManual, 10), Some(reused));
}
#[test]
fn geometry_fault_latches_before_a_future_can_be_retried_as_complete() {
    let mut arena = Box::<Layer<2, 4>>::new_uninit();
    let l = Layer::initialize(&mut arena).unwrap();
    let input = Input {
        amount: 2.,
        base_amount: None,
        multipliers: None,
    };
    let h = l
        .start(TextVariant::BaseManual, 1, input, [0., 0., 0.2])
        .unwrap();
    l.begin_registration_update(TextVariant::BaseManual, 0.016)
        .unwrap();
    while l
        .next_registration_event(Affine::IDENTITY, MONEY, |_| None)
        .unwrap()
        .is_some()
    {}
    l.begin_owner_update(h, 0.016).unwrap();
    assert!(l
        .next_owner_event(Affine::trs([f64::NAN, 0., 0.], [1.; 3]), MONEY, |_| None)
        .is_err());
    assert!(!l.usable());
    assert!(l
        .next_owner_event(Affine::IDENTITY, MONEY, |_| None)
        .is_err());
    assert!(l
        .start(TextVariant::BaseManual, 2, input, [0., 0., 0.2])
        .is_err());
}

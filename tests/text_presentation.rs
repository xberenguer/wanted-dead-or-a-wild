use wanted_round::{
    countup::{Bounds, Event as C},
    text_presentation::{Actor, Event, Input, Multipliers},
    win_sequence::TextVariant,
};
fn variant(n: u8) -> TextVariant {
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
    ][usize::from(n)]
}
fn f64_at(data: &[u8], at: &mut usize) -> f64 {
    let n = f64::from_le_bytes(data[*at..*at + 8].try_into().unwrap());
    *at += 8;
    n
}
#[test]
fn independent_original_entity_and_controller_widget_poses_and_signals() {
    let data = include_bytes!("fixtures/text_presentation/widget-source-traces.bin");
    assert_eq!(&data[..8], b"WWID\x01\0\0\0");
    let cases = u16::from_le_bytes(data[8..10].try_into().unwrap());
    let mut at = 10;
    for case in 0..cases {
        let vi = data[at];
        let mult = data[at + 1] != 0;
        let dn = usize::from(data[at + 2]);
        let frames = u16::from_le_bytes(data[at + 4..at + 6].try_into().unwrap());
        at += 6;
        let deltas = (0..dn).map(|_| f64_at(data, &mut at)).collect::<Vec<_>>();
        let ne = u16::from_le_bytes(data[at..at + 2].try_into().unwrap());
        at += 2;
        let mut expected_events = Vec::new();
        for _ in 0..ne {
            let frame = u16::from_le_bytes(data[at..at + 2].try_into().unwrap());
            let kind = data[at + 2];
            let index = data[at + 3] as i8;
            at += 4;
            let duration = f64_at(data, &mut at);
            let value = f64_at(data, &mut at);
            let multiplier = f64_at(data, &mut at);
            expected_events.push((frame, kind, index, duration, value, multiplier));
        }
        let mut a = Actor::new(
            variant(vi),
            Input {
                amount: if mult { 10. } else { 2. },
                base_amount: mult.then_some(2.),
                multipliers: mult.then_some(Multipliers {
                    values: [2., 3., 0., 0., 0.],
                    len: 2,
                }),
            },
        )
        .unwrap();
        let mut elapsed = 0.;
        let mut override_fired = false;
        let mut actual_events = Vec::new();
        for frame in 1..=frames {
            let flags = [
                data[at] != 0,
                data[at + 1] != 0,
                data[at + 2] != 0,
                data[at + 3] != 0,
            ];
            at += 4;
            let expected = core::array::from_fn::<_, 12, _>(|_| f64_at(data, &mut at));
            let dt = deltas[(usize::from(frame) - 1) % dn];
            if frame > 1 {
                elapsed += dt;
                if a.binding()
                    .completion_override
                    .is_some_and(|x| elapsed >= x)
                    && !override_fired
                {
                    a.completion_override_fired().unwrap();
                    override_fired = true;
                }
            }
            // Registration-owned override callback is delivered before the child subtree.
            while let Some(e) = a.next_update().unwrap() {
                if e == Event::GateReady {
                    a.request_end().unwrap();
                }
            }
            a.begin_update(dt).unwrap();
            while let Some(e) = a
                .next_update()
                .unwrap_or_else(|e| panic!("case{case} v{vi} f{frame}: {e:?}"))
            {
                match e {
                    Event::Measure(_) => a
                        .resolve_measurement(Bounds {
                            amount_width: 0.14,
                            multiplier_width: 0.14,
                            signed_parent_scale_x: 1.,
                        })
                        .unwrap(),
                    Event::GateReady => a.request_end().unwrap(),
                    Event::Countup(e) => {
                        let row = match e {
                            C::Show {
                                duration,
                                value,
                                multiplied,
                            } => (
                                frame,
                                0,
                                -1,
                                duration,
                                value,
                                f64::from(u8::from(multiplied)),
                            ),
                            C::MultiplierStart {
                                index,
                                multiplier,
                                value,
                            } => (frame, 1, index, 0., value, multiplier),
                            C::Apply {
                                index,
                                multiplier,
                                value,
                            } => (frame, 2, index, 0., value, multiplier),
                            C::Remove {
                                index,
                                multiplier,
                                value,
                            } => (frame, 3, index, 0., value, multiplier),
                            C::Result {
                                index,
                                multiplier,
                                value,
                            } => (frame, 4, index, 0., value, multiplier),
                            C::Complete => {
                                panic!("internal future must not publish countup Complete")
                            }
                        };
                        actual_events.push(row);
                    }
                    _ => {}
                }
            }
            let s = a.snapshot();
            assert_eq!(s.removed, flags[3], "case{case} v{vi} f{frame}: disposal");
            if flags[3] {
                continue;
            }
            let c = s.countup;
            assert_eq!(
                s.glyphs_ready && c.amount_pose.visible,
                flags[0],
                "case{case} v{vi} f{frame}: glyph visibility"
            );
            assert_eq!(
                c.amount_pose.visible, flags[1],
                "case{case} v{vi} f{frame}: original Number object visibility"
            );
            assert_eq!(
                c.multiplier_pose.visible, flags[2],
                "case{case} v{vi} f{frame}: multiplier visibility"
            );
            let actual = [
                c.amount,
                c.multiplier,
                c.amount_pose.x,
                c.multiplier_pose.x,
                c.amount_pose.scale,
                c.multiplier_pose.scale,
                c.container_x,
                s.outer.scale[0],
                s.outer.color[0],
                s.outer.color[1],
                s.outer.color[2],
                s.outer.color[3],
            ];
            for k in 0..12 {
                assert!(
                    (actual[k] - expected[k]).abs() < 5e-12,
                    "case{case} v{vi} f{frame} ch{k}: {} != {}",
                    actual[k],
                    expected[k]
                );
            }
        }
        assert_eq!(
            actual_events, expected_events,
            "case{case} v{vi}: controller signals"
        );
    }
    assert_eq!(at, data.len());
    assert_eq!(cases, 42);
}

#[test]
fn early_end_waits_for_real_measurement_show_and_tail_completion() {
    let mut a = Actor::new(
        TextVariant::BaseManual,
        Input {
            amount: 2.,
            base_amount: None,
            multipliers: None,
        },
    )
    .unwrap();
    a.request_end().unwrap();
    let mut frames = 0;
    let mut shown = false;
    let mut end_started = false;
    let mut removed = false;
    for n in 1..=120 {
        a.begin_update(0.016).unwrap();
        while let Some(e) = a.next_update().unwrap() {
            match e {
                Event::Measure(_) => a
                    .resolve_measurement(Bounds {
                        amount_width: 0.14,
                        multiplier_width: 0.14,
                        signed_parent_scale_x: 1.,
                    })
                    .unwrap(),
                Event::GateReady => panic!("end nulled the source start-gate trigger"),
                Event::Shown => {
                    assert!(a.snapshot().glyphs_ready);
                    shown = true;
                }
                Event::EndStarted => {
                    assert!(shown);
                    end_started = true;
                }
                Event::Removed => {
                    assert!(end_started);
                    removed = true;
                }
                _ => {}
            }
        }
        frames = n;
        if removed {
            break;
        }
    }
    assert!(shown && end_started && removed);
    assert!(frames > 30);
    // A later registration-owned timer still targets the old instance. Source's
    // null trigger makes that late callback a no-op; it cannot revive the owner.
    a.completion_override_fired().unwrap();
    assert!(a.next_update().unwrap().is_none());
    assert!(a.snapshot().removed);
}
#[test]
fn geometry_callback_pauses_the_same_traversal_and_rejects_invalid_bounds() {
    use wanted_round::text_presentation::Error;
    let mut a = Actor::new(
        TextVariant::BaseAutoplayNormal,
        Input {
            amount: 2.,
            base_amount: None,
            multipliers: None,
        },
    )
    .unwrap();
    let mut measured = false;
    for _ in 0..3 {
        a.begin_update(0.016).unwrap();
        loop {
            match a.next_update().unwrap() {
                Some(Event::Measure(m)) => {
                    assert_eq!(m.step.value, 2.);
                    let old = a.snapshot();
                    assert_eq!(a.next_update(), Err(Error::MissingMeasurement));
                    assert!(a.usable());
                    assert_eq!(a.snapshot().outer, old.outer);
                    assert_eq!(
                        a.resolve_measurement(Bounds {
                            amount_width: f64::NAN,
                            multiplier_width: 0.14,
                            signed_parent_scale_x: 1.
                        }),
                        Err(Error::Input)
                    );
                    a.resolve_measurement(Bounds {
                        amount_width: 0.14,
                        multiplier_width: 0.14,
                        signed_parent_scale_x: 1.,
                    })
                    .unwrap();
                    measured = true;
                }
                Some(_) => {}
                None => break,
            }
        }
    }
    assert!(measured);
    assert!(a.snapshot().glyphs_ready);
}

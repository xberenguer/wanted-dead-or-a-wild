//! Storage-equivalence checks against the frozen29 simulator, not a new
//! original-game oracle. Captured JavaScript corpora independently cover the
//! source update/cancel/future behavior in text_tween and target_lifecycle tests.
use old as text_tween;
use wanted_round::{countup, text_tween as current, win_sequence};
#[allow(dead_code)]
#[path = "fixtures/text_storage/frozen-v0.2.29.rs"]
mod old;
#[allow(dead_code)]
#[path = "fixtures/text_storage/actor-v0.2.29.rs"]
mod old_actor;
struct Leaf;
impl current::Target for Leaf {
    type Error = core::convert::Infallible;
    fn scale(&mut self, _: &mut [f64; 4], _: bool) -> Result<(), Self::Error> {
        Ok(())
    }
    fn color(&mut self, _: &mut [f64; 4], _: bool) -> Result<(), Self::Error> {
        Ok(())
    }
}
impl old::Target for Leaf {
    type Error = core::convert::Infallible;
    fn scale(&mut self, _: &mut [f64; 4], _: bool) -> Result<(), Self::Error> {
        Ok(())
    }
    fn color(&mut self, _: &mut [f64; 4], _: bool) -> Result<(), Self::Error> {
        Ok(())
    }
}
struct Pair {
    now: current::Object,
    old: old::Object,
    observations: usize,
}
impl Pair {
    fn new() -> Self {
        Self {
            now: current::Object::new(),
            old: old::Object::new(),
            observations: 0,
        }
    }
    fn compare(&mut self) {
        let a = self.now.state();
        let b = self.old.state();
        for (x, y) in a
            .scale
            .into_iter()
            .chain(a.color)
            .zip(b.scale.into_iter().chain(b.color))
        {
            assert_eq!(x.to_bits(), y.to_bits(), "observation{}", self.observations)
        }
        assert_eq!(self.now.active(), self.old.active());
        loop {
            let a = self.now.next_completion().map(|c| (c.group, c.success));
            let b = self.old.next_completion().map(|c| (c.group, c.success));
            assert_eq!(a, b, "observation{}", self.observations);
            if a.is_none() {
                break;
            }
        }
        self.observations += 1;
    }
    fn begin(&mut self, r: &[current::Tween], unarmed: bool) {
        let prior: Vec<_> = r
            .iter()
            .map(|t| old::Tween {
                channel: match t.channel {
                    current::Channel::Scale => old::Channel::Scale,
                    current::Channel::Color => old::Channel::Color,
                },
                to: t.to,
                from: t.from,
                delay: t.delay,
                duration: t.duration,
                curve: match t.curve {
                    current::Curve::Linear => old::Curve::Linear,
                    current::Curve::OutQuad => old::Curve::OutQuad,
                    current::Curve::InQuad => old::Curve::InQuad,
                    current::Curve::OutExpo => old::Curve::OutExpo,
                    current::Curve::PulseInOutQuad => old::Curve::PulseInOutQuad,
                },
            })
            .collect();
        let (a, b) = if unarmed {
            (
                self.now.begin_unarmed_bound(r, &mut Leaf),
                self.old.begin_unarmed_bound(&prior, &mut Leaf),
            )
        } else {
            (
                self.now
                    .begin(r)
                    .map_err(current::BoundError::<core::convert::Infallible>::Tween),
                self.old
                    .begin(&prior)
                    .map_err(old::BoundError::<core::convert::Infallible>::Tween),
            )
        };
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        self.compare();
        if unarmed {
            if let (Ok(a), Ok(b)) = (a, b) {
                assert_eq!(
                    format!("{:?}", self.now.advance(0.)),
                    format!("{:?}", self.old.advance(0.))
                );
                self.compare();
                assert_eq!(
                    format!("{:?}", self.now.arm_begin(a)),
                    format!("{:?}", self.old.arm_begin(b))
                );
                self.compare();
            }
        }
    }
}
struct Words(u64);
impl Words {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() >> 32) as usize % n
    }
    fn value(&mut self) -> f64 {
        [-0., 0., -1., 0.125, 0.7, 1., 2.5, -2.][self.pick(8)]
    }
}
#[test]
fn packed_axis_presence_and_captured_from_values_are_bit_identical_under_interleaved_public_operations()
 {
    let mut total = 0;
    for case in 0..256 {
        let mut w = Words(0x746578745f706163u64.wrapping_add(case));
        let mut p = Pair::new();
        for _ in 0..128 {
            match w.pick(10) {
                0..=4 => {
                    let count = w.pick(6);
                    let mut r = vec![];
                    for _ in 0..count {
                        let mask = w.pick(16);
                        let to = std::array::from_fn(|i| {
                            if mask & (1 << i) != 0 {
                                Some(w.value())
                            } else {
                                None
                            }
                        });
                        let from = if w.pick(2) == 0 {
                            None
                        } else {
                            Some(std::array::from_fn(|i| {
                                if mask & (1 << i) != 0 || w.pick(2) == 0 {
                                    Some(w.value())
                                } else {
                                    None
                                }
                            }))
                        };
                        r.push(current::Tween {
                            channel: if w.pick(2) == 0 {
                                current::Channel::Scale
                            } else {
                                current::Channel::Color
                            },
                            to,
                            from,
                            delay: [0., 0.001, 0.08, 0.3][w.pick(4)],
                            duration: [0., 0.01, 0.2, 1.][w.pick(4)],
                            curve: [
                                current::Curve::Linear,
                                current::Curve::OutQuad,
                                current::Curve::InQuad,
                                current::Curve::OutExpo,
                                current::Curve::PulseInOutQuad,
                            ][w.pick(5)],
                        });
                    }
                    p.begin(&r, w.pick(3) == 0);
                }
                5 | 6 => {
                    let dt = [0., 0.001, 0.016, 0.048, 0.3, 2.][w.pick(6)];
                    assert_eq!(
                        format!("{:?}", p.now.advance(dt)),
                        format!("{:?}", p.old.advance(dt))
                    );
                }
                7 => {
                    let finish = w.pick(2) == 0;
                    assert_eq!(
                        format!("{:?}", p.now.cancel(finish)),
                        format!("{:?}", p.old.cancel(finish))
                    );
                }
                op => {
                    let scale = std::array::from_fn(|_| w.value());
                    let color = std::array::from_fn(|_| w.value());
                    let a = current::State { scale, color };
                    let b = old::State { scale, color };
                    if op == 8 {
                        assert_eq!(
                            format!("{:?}", p.now.sync_state(a)),
                            format!("{:?}", p.old.sync_state(b))
                        )
                    } else {
                        assert_eq!(
                            format!("{:?}", p.now.reset(a)),
                            format!("{:?}", p.old.reset(b))
                        )
                    }
                }
            }
            p.compare();
        }
        p.now.advance(10.).unwrap();
        p.old.advance(10.).unwrap();
        p.compare();
        total += p.observations;
    }
    assert!(total >= 32768);
}

#[test]
fn compact_callback_records_keep_frozen_measurement_metadata_and_capture_order_for_every_text_profile()
 {
    use wanted_round::text_presentation as a;
    use win_sequence::TextVariant::*;
    let variants = [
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
    ];
    let mut observations = 0;
    let mut measurements = 0;
    for v in variants {
        for kind in 0..4 {
            let values = [2., 3., 4., 5., f64::from_bits(0x7ff8000000000321)];
            let multipliers = match kind {
                0 => None,
                1 => Some(a::Multipliers { values, len: 0 }),
                _ => Some(a::Multipliers { values, len: 4 }),
            };
            let input = a::Input {
                amount: 123.5,
                base_amount: Some(5.25),
                multipliers,
            };
            let prior = old_actor::Input {
                amount: input.amount,
                base_amount: input.base_amount,
                multipliers: input.multipliers.map(|m| old_actor::Multipliers {
                    values: m.values,
                    len: m.len,
                }),
            };
            let mut now = a::Actor::new(v, input).unwrap();
            let mut old = old_actor::Actor::new(v, prior).unwrap();
            for frame in 0..1600 {
                if kind == 3 && frame == 1 {
                    assert_eq!(
                        format!("{:?}", now.request_end()),
                        format!("{:?}", old.request_end())
                    );
                }
                let dt = [0.016, 0.048, 0.013, 0.002][frame % 4];
                assert_eq!(
                    format!("{:?}", now.begin_update(dt)),
                    format!("{:?}", old.begin_update(dt))
                );
                loop {
                    let x = now.next_update();
                    let y = old.next_update();
                    assert_eq!(
                        format!("{x:?}"),
                        format!("{y:?}"),
                        "{v:?} case{kind} frame{frame}"
                    );
                    observations += 1;
                    assert_eq!(
                        format!("{:?}", now.snapshot()),
                        format!("{:?}", old.snapshot())
                    );
                    let measuring = matches!(x, Ok(Some(a::Event::Measure(_))));
                    match (x, y) {
                        (
                            Ok(Some(a::Event::ClonesCreated(x))),
                            Ok(Some(old_actor::Event::ClonesCreated(y))),
                        )
                        | (
                            Ok(Some(a::Event::Measure(x))),
                            Ok(Some(old_actor::Event::Measure(y))),
                        ) => {
                            for (a, b) in x.step.multipliers.into_iter().zip(y.step.multipliers) {
                                assert_eq!(a.to_bits(), b.to_bits());
                            }
                            if x.program == a::Program::Multiplied {
                                assert_eq!(x.step.multipliers[4].to_bits(), values[4].to_bits());
                            }
                            if measuring {
                                let b = countup::Bounds {
                                    amount_width: 1.25,
                                    multiplier_width: 0.75,
                                    signed_parent_scale_x: -2.,
                                };
                                assert_eq!(
                                    format!("{:?}", now.resolve_measurement(b)),
                                    format!("{:?}", old.resolve_measurement(b))
                                );
                                measurements += 1;
                            }
                        }
                        (Ok(Some(a::Event::Shown)), _) => {
                            now.request_end().unwrap();
                            old.request_end().unwrap();
                        }
                        (Ok(None), _) => break,
                        (Ok(Some(_)), _) => {}
                        (Err(e), _) => panic!("{e:?}"),
                    }
                }
                if now.snapshot().removed {
                    break;
                }
                assert!(frame < 1599, "{v:?}/{kind} failed to finish");
            }
        }
    }
    assert!(observations > 1000);
    assert!(measurements >= 44);
    eprintln!("frozen actor cases44 observations{observations} measurements{measurements}");
}

#[test]
fn both_channels_still_admit_four_mixed_active_and_scheduled_tweens_without_eviction() {
    let mut p = Pair::new();
    for channel in [current::Channel::Scale, current::Channel::Color] {
        let r: Vec<_> = (0..4)
            .map(|axis| current::Tween {
                channel,
                to: std::array::from_fn(|i| (axis == i).then_some(0.25 * (axis + 1) as f64)),
                from: None,
                delay: axis as f64 * 0.01,
                duration: 0.1 + axis as f64 * 0.03,
                curve: current::Curve::OutQuad,
            })
            .collect();
        p.begin(&r, false);
        let before = p.now.state();
        p.begin(&r[..1], false);
        assert_eq!(p.now.state(), before); // each full channel still refuses atomically
    }
    for dt in [0., 0.004, 0.006, 0.001, 0.02, 0.05, 0.04, 0.3, 0.3] {
        p.now.advance(dt).unwrap();
        p.old.advance(dt).unwrap();
        p.compare();
    }
    assert!(!p.now.active());
}

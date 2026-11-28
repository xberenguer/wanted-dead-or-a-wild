use wanted_round::{
    text_presentation::{
        fit::Bounds,
        resources::{matrix::Affine, Money, Projection, Resources},
        Actor, Event, Input, Multipliers,
    },
    win_sequence::TextVariant,
};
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
fn drain(a: &mut Actor, v: &mut Resources, model: Affine, allowed: Bounds, scope: &str) {
    while let Some(e) = a.next_update().unwrap() {
        v.apply(a, e, model, MONEY, |_| Some(allowed))
            .unwrap_or_else(|err| panic!("{scope} {e:?}: {err:?}"));
        if e == Event::GateReady {
            a.request_end().unwrap()
        }
    }
}
#[test]
fn original_font_hierarchy_measurement_and_live_fit_match_without_placeholder_widths() {
    let data = include_bytes!("fixtures/text_resources/resource-source.bin");
    assert_eq!(&data[..8], b"WRSC\x01\0\0\0");
    let mut r = Reader(&data[8..]);
    let cases = r.short();
    assert_eq!(cases, 126);
    let mut total = 0;
    for case in 0..cases {
        let variant = VARIANTS[r.byte() as usize];
        let mult = r.byte() != 0;
        let env = r.byte();
        let dn = r.byte();
        let frames = r.short();
        let deltas: Vec<_> = (0..dn).map(|_| r.double()).collect();
        let model = Affine::trs(r.vector(), r.vector());
        let allowed = Bounds {
            min: r.vector(),
            max: r.vector(),
        };
        let mut a = Actor::new(
            variant,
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
        let mut v = Resources::new(a.binding(), [0., 0., 0.2]).unwrap();
        let mut time = 0.;
        let mut fired = false;
        for frame in 1..=frames {
            let scope = format!("case{case} {variant:?} mult{mult} env{env} frame{frame}");
            let dt = deltas[(frame as usize - 1) % deltas.len()];
            let removed = r.byte() != 0;
            let av = r.byte() != 0;
            let mv = r.byte() != 0;
            let fitting: [f64; 3] = r.vector();
            let bounds = r.bounds();
            let measured = r.bounds();
            let strings = [r.text(), r.text()];
            let mut expected_world = [None; 2];
            let mut transforms = [None; 2];
            for i in 0..2 {
                expected_world[i] = r.bounds();
                if r.byte() != 0 {
                    transforms[i] = Some((r.vector::<3>(), r.vector::<3>()))
                }
            }
            let numbers: [f64; 7] = r.vector();
            if frame > 1 {
                time += dt;
                if !fired && a.binding().completion_override.is_some_and(|d| time >= d) {
                    a.completion_override_fired().unwrap();
                    fired = true
                }
            }
            drain(&mut a, &mut v, model, allowed, &scope);
            a.begin_update(dt).unwrap();
            drain(&mut a, &mut v, model, allowed, &scope);
            let s = a.snapshot();
            assert_eq!(s.removed, removed, "{scope}");
            for (a, b) in [v.fitting().scale, v.fitting().x, v.fitting().y]
                .into_iter()
                .zip(fitting)
            {
                close(a, b, &scope)
            }
            boxes(
                v.bounds(s, model).unwrap(),
                bounds,
                &format!("{scope} full bounds"),
            );
            boxes(v.measured(), measured, &format!("{scope} measured"));
            for (i, n) in v.numbers().iter().enumerate() {
                assert_eq!(n.text(), strings[i], "{scope} text{i}");
            }
            close(s.countup.amount, numbers[0], &scope);
            close(s.countup.multiplier, numbers[1], &scope);
            close(s.outer.scale[0], numbers[2], &scope);
            for (a, b) in s.outer.color.into_iter().zip(numbers[3..].iter().copied()) {
                close(a, b, &scope)
            }
            let projection = Projection {
                screen: [[110., 0., 0., 233.], [0., -111., 0., 240.5]],
                depth: [0., 0., -1., 10.],
                visible: true,
            };
            let draws = v.draws(s, model, projection).unwrap();
            for i in 0..2 {
                let visible = [av, mv][i] && !removed && !strings[i].is_empty() && numbers[6] != 0.;
                let draw = draws.iter().flatten().find(|d| {
                    usize::from(d.part == wanted_round::countup::NumberPart::Multiplier) == i
                });
                if visible {
                    let (p, scale) = transforms[i].unwrap();
                    if scale[0] == 0. || scale[1] == 0. {
                        assert!(draw.is_none());
                        continue;
                    }
                    let d = draw.unwrap();
                    assert!(
                        (d.params.center_x as f64 - (233. + 110. * p[0])).abs() < 1e-4,
                        "{scope}"
                    );
                    assert!(
                        (d.params.center_y as f64 - (240.5 - 111. * p[1])).abs() < 1e-4,
                        "{scope}"
                    );
                    assert!(
                        (d.params.scale_x as f64 - 110. * scale[0]).abs() < 1e-4,
                        "{scope}"
                    );
                    assert!(
                        (d.params.scale_y as f64 - 111. * scale[1]).abs() < 1e-4,
                        "{scope}"
                    );
                    boxes(
                        d.number.world_bounds(Affine::trs(p, scale).rows).unwrap(),
                        expected_world[i],
                        &scope,
                    );
                } else {
                    assert!(draw.is_none(), "{scope} draw{i}")
                }
            }
            total += 1;
        }
    }
    assert_eq!(total, 6957);
    assert!(r.0.is_empty());
}

#[test]
fn actual_resource_draws_match_every_pixel_of_independent_original_png_composites() {
    use wanted_round::{
        body_player::SliceReader,
        countup_assets::{Player, SCRATCH_BYTES},
    };
    let b = include_bytes!("fixtures/text_resources/pixels-source.bin");
    assert_eq!(&b[..4], b"WRPX");
    let expected = include_bytes!("fixtures/text_resources/pixel-frames.bin");
    assert_eq!(&expected[..4], b"WTPX");
    let mut r = Reader(&b[4..]);
    let cases = r.short();
    assert_eq!(cases, 17);
    let mut pixels = Reader(&expected[4..]);
    assert_eq!(pixels.short(), cases);
    let mut player =
        Player::new(SliceReader(include_bytes!("../assets/countup/fonts.bin"))).unwrap();
    let mut scratch = [0; SCRATCH_BYTES];
    for case in 0..cases {
        let variant = VARIANTS[r.byte() as usize];
        let mult = r.byte() != 0;
        let env = r.byte();
        let frame = r.short();
        let _crc = r.short() as u32 | ((r.short() as u32) << 16);
        let model = Affine::trs(r.vector(), r.vector());
        let allowed = Bounds {
            min: r.vector(),
            max: r.vector(),
        };
        let mut a = Actor::new(
            variant,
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
        let mut v = Resources::new(a.binding(), [0., 0., 0.2]).unwrap();
        let mut time = 0.;
        let mut fired = false;
        for f in 1..=frame {
            if f > 1 {
                time += 0.016;
                if !fired && a.binding().completion_override.is_some_and(|d| time >= d) {
                    a.completion_override_fired().unwrap();
                    fired = true
                }
            }
            drain(&mut a, &mut v, model, allowed, "pixel setup");
            a.begin_update(0.016).unwrap();
            drain(&mut a, &mut v, model, allowed, "pixel setup");
        }
        let projection = Projection {
            screen: [[110., 0., 0., 233.], [0., -111., 0., 240.5]],
            depth: [0., 0., -1., 10.],
            visible: true,
        };
        let mut got = vec![0x39e7; 466 * 466];
        let mut polls = 0;
        let stats = v
            .draw(
                a.snapshot(),
                model,
                projection,
                &mut player,
                &mut got,
                466,
                466,
                &mut scratch,
                || polls += 1,
            )
            .unwrap();
        let size = pixels.short() as usize | ((pixels.short() as usize) << 16);
        assert_eq!(size % 4, 0);
        let mut reference = Vec::with_capacity(466 * 466);
        for _ in 0..size / 4 {
            let n = pixels.short() as usize;
            let value = pixels.short();
            assert!(n > 0 && reference.len() + n <= 466 * 466);
            reference.extend(core::iter::repeat_n(value, n))
        }
        assert_eq!(reference.len(), 466 * 466);
        if let Some(index) = got.iter().zip(&reference).position(|(a, b)| a != b) {
            panic!(
                "case{case} {variant:?} env{env} frame{frame}: pixel{},{} {} != {}",
                index % 466,
                index / 466,
                got[index],
                reference[index]
            )
        }
        let mut second = vec![0x39e7; 466 * 466];
        let again = v
            .draw(
                a.snapshot(),
                model,
                projection,
                &mut player,
                &mut second,
                466,
                466,
                &mut scratch,
                || {},
            )
            .unwrap();
        assert_eq!(
            got, second,
            "drawing advances no resource or animation state"
        );
        assert_eq!(
            (stats.decoded_rows, stats.read_bytes, stats.blended_pixels),
            (again.decoded_rows, again.read_bytes, again.blended_pixels)
        );
        assert!(polls > 0 && stats.blended_pixels > 0);
    }
    assert!(r.0.is_empty() && pixels.0.is_empty());
}

#[test]
fn projection_rejects_unrenderable_geometry_and_suppresses_hidden_resources() {
    use wanted_round::text_presentation::resources::Error;
    let mut a = Actor::new(
        TextVariant::BaseManual,
        Input {
            amount: 2.,
            base_amount: None,
            multipliers: None,
        },
    )
    .unwrap();
    let mut resources = Resources::new(a.binding(), [0., 0., 0.2]).unwrap();
    let allowed = Bounds {
        min: [-2., -2., -10.],
        max: [2., 2., 10.],
    };
    for _ in 0..12 {
        drain(
            &mut a,
            &mut resources,
            Affine::IDENTITY,
            allowed,
            "projection setup",
        );
        a.begin_update(0.016).unwrap();
        drain(
            &mut a,
            &mut resources,
            Affine::IDENTITY,
            allowed,
            "projection setup",
        );
    }
    let snapshot = a.snapshot();
    let projection = Projection {
        screen: [[110., 0., 0., 233.], [0., -111., 0., 240.5]],
        depth: [0., 0., -1., 10.],
        visible: true,
    };
    assert!(resources
        .draws(snapshot, Affine::IDENTITY, projection)
        .unwrap()
        .iter()
        .any(Option::is_some));
    for (model, p, error) in [
        (
            Affine::trs([f64::NAN, 0., 0.], [1.; 3]),
            projection,
            Error::Geometry,
        ),
        (
            Affine::trs([1e100, 0., 0.], [1.; 3]),
            projection,
            Error::Geometry,
        ),
        (
            Affine::IDENTITY,
            Projection {
                screen: [[110., 1., 0., 233.], projection.screen[1]],
                ..projection
            },
            Error::UnsupportedProjection,
        ),
        (
            Affine::IDENTITY,
            Projection {
                depth: [0., 0., f64::INFINITY, 10.],
                ..projection
            },
            Error::Geometry,
        ),
    ] {
        assert_eq!(resources.draws(snapshot, model, p).unwrap_err(), error);
    }
    for hidden in [Projection {
        visible: false,
        ..projection
    }] {
        assert!(resources
            .draws(snapshot, Affine::IDENTITY, hidden)
            .unwrap()
            .iter()
            .all(Option::is_none));
    }
    let mut removed = snapshot;
    removed.removed = true;
    assert!(resources
        .bounds(removed, Affine::IDENTITY)
        .unwrap()
        .is_none());
    assert!(resources
        .draws(removed, Affine::IDENTITY, projection)
        .unwrap()
        .iter()
        .all(Option::is_none));
    // These are read-only requests: failed/hidden requests preserve the next draw.
    assert!(resources
        .draws(snapshot, Affine::IDENTITY, projection)
        .unwrap()
        .iter()
        .any(Option::is_some));
    assert!(
        cfg!(debug_assertions),
        "optimized host checks must retain assertions"
    );
}

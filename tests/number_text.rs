use wanted_round::{
    countup::{self, NumberAction, NumberEvent, NumberPart},
    countup_assets::{Font, formatting::Config},
    text_presentation::{Actor, Event, Input, Multipliers, numbers::NumberText},
    win_sequence::{Digits, TextVariant},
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
}
fn config(part: NumberPart) -> Config<'static> {
    Config {
        show_decimals: part == NumberPart::Amount,
        prefix: if part == NumberPart::Multiplier {
            Some("x")
        } else {
            None
        },
        ..Config::default()
    }
}
fn drain(a: &mut Actor, numbers: &mut [NumberText; 2], font: Font) {
    while let Some(e) = a.next_update().unwrap() {
        match e {
            Event::Number(e) => {
                numbers[usize::from(e.part == NumberPart::Multiplier)]
                    .apply(e, font, config(e.part))
                    .unwrap();
            }
            Event::Measure(_) => a
                .resolve_measurement(countup::Bounds {
                    amount_width: 0.14,
                    multiplier_width: 0.14,
                    signed_parent_scale_x: 1.,
                })
                .unwrap(),
            Event::GateReady => a.request_end().unwrap(),
            _ => {}
        }
    }
}
#[test]
fn retained_glyphs_match_literal_original_number_and_tilecharacters_in_all_widget_frames() {
    let data = include_bytes!("fixtures/number_text/number-source.bin");
    assert_eq!(&data[..8], b"NGLY\x01\0\0\0");
    let mut r = Reader(&data[8..]);
    let cases = r.short();
    assert_eq!(cases, 42);
    let mut total = 0;
    for case in 0..cases {
        let variant = VARIANTS[r.byte() as usize];
        let mult = r.byte() != 0;
        let dn = r.byte() as usize;
        let frames = r.short();
        let deltas: Vec<_> = (0..dn).map(|_| r.double()).collect();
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
        let font = match a.binding().digits {
            Digits::Digits => Font::Digits,
            Digits::Winline => Font::Winline,
        };
        let mut numbers = [NumberText::new(), NumberText::new()];
        let mut elapsed = 0.;
        let mut fired = false;
        for frame in 1..=frames {
            let dt = deltas[(frame as usize - 1) % dn];
            if frame > 1 {
                elapsed += dt;
                if !fired
                    && a.binding()
                        .completion_override
                        .is_some_and(|d| elapsed >= d)
                {
                    a.completion_override_fired().unwrap();
                    fired = true
                }
            }
            drain(&mut a, &mut numbers, font);
            a.begin_update(dt).unwrap();
            drain(&mut a, &mut numbers, font);
            for n in &numbers {
                let len = r.byte() as usize;
                let text = core::str::from_utf8(&r.0[..len]).unwrap();
                r.0 = &r.0[len..];
                assert_eq!(n.text(), text, "case{case} {variant:?} frame{frame}");
                if len == 0 {
                    assert!(n.layout().is_none());
                    continue;
                }
                let expected = core::array::from_fn::<_, 5, _>(|_| r.double());
                let l = n.layout().unwrap();
                let actual = [
                    n.retained_width(),
                    l.bound_left,
                    l.bound_right,
                    l.height,
                    l.width,
                ];
                for (i, (a, b)) in actual.into_iter().zip(expected).enumerate() {
                    assert!(
                        (a - b).abs() < 1e-12,
                        "case{case} frame{frame} field{i}: {a} != {b}"
                    )
                }
            }
            total += 1;
        }
    }
    assert_eq!(total, 2319);
    assert!(r.0.is_empty());
}

fn ordered_work(a: &mut Actor, e: Event) -> Option<(u8, f64)> {
    match e {
        Event::Number(NumberEvent {
            action: NumberAction::Set,
            part,
            value,
            ..
        }) => Some((u8::from(part == NumberPart::Multiplier), value)),
        Event::Countup(countup::Event::Show { value, .. }) => Some((2, value)),
        Event::Countup(countup::Event::MultiplierStart { value, .. }) => Some((3, value)),
        Event::Countup(countup::Event::Apply { value, .. }) => Some((4, value)),
        Event::Countup(countup::Event::Remove { value, .. }) => Some((5, value)),
        Event::Countup(countup::Event::Result { value, .. }) => Some((6, value)),
        Event::Measure(_) => {
            a.resolve_measurement(countup::Bounds {
                amount_width: 0.14,
                multiplier_width: 0.14,
                signed_parent_scale_x: 1.,
            })
            .unwrap();
            None
        }
        Event::GateReady => {
            a.request_end().unwrap();
            None
        }
        _ => None,
    }
}

#[test]
fn complete_callback_order_matches_original_publications_and_live_sets() {
    let data = include_bytes!("fixtures/number_text/number-order-source.bin");
    assert_eq!(&data[..4], b"WNO1");
    let mut r = Reader(&data[4..]);
    let count = r.short();
    assert_eq!(count, 42);
    let mut total = 0;
    for case in 0..count {
        let variant = VARIANTS[r.byte() as usize];
        let mult = r.byte() != 0;
        let dn = r.byte();
        let events = r.short();
        let deltas: Vec<_> = (0..dn).map(|_| r.double()).collect();
        let expected: Vec<_> = (0..events)
            .map(|_| (r.short(), r.byte(), r.double()))
            .collect();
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
        let mut elapsed = 0.;
        let mut fired = false;
        let mut actual = Vec::new();
        for frame in 1..=240u16 {
            let dt = deltas[(frame as usize - 1) % deltas.len()];
            if frame > 1 {
                elapsed += dt;
                if !fired
                    && a.binding()
                        .completion_override
                        .is_some_and(|d| elapsed >= d)
                {
                    a.completion_override_fired().unwrap();
                    fired = true;
                }
            }
            while let Some(e) = a.next_update().unwrap() {
                if let Some((kind, value)) = ordered_work(&mut a, e) {
                    actual.push((frame, kind, value));
                }
            }
            a.begin_update(dt).unwrap();
            while let Some(e) = a.next_update().unwrap() {
                let work = ordered_work(&mut a, e);
                if let Some((kind, value)) = work {
                    actual.push((frame, kind, value));
                }
            }
            if a.snapshot().removed {
                break;
            }
        }
        assert!(a.snapshot().removed);
        assert_eq!(actual, expected, "case{case} {variant:?} mult{mult}");
        total += events;
    }
    assert_eq!(total, 180);
    assert!(r.0.is_empty());
}
fn event(
    action: NumberAction,
    before: f64,
    value: f64,
    start: f64,
    end: f64,
    reset: bool,
) -> NumberEvent {
    NumberEvent {
        part: NumberPart::Amount,
        action,
        before,
        value,
        start,
        end,
        center_reset: reset,
        suffix: None,
    }
}

#[test]
fn actor_publications_stay_before_their_following_forced_number_set() {
    let mut a = Actor::new(
        TextVariant::MultiplierNormal,
        Input {
            amount: 10.,
            base_amount: Some(2.),
            multipliers: Some(Multipliers {
                values: [2., 3., 0., 0., 0.],
                len: 2,
            }),
        },
    )
    .unwrap();
    let mut elapsed = 0.;
    let mut fired = false;
    let mut waiting = false;
    let mut checked = false;
    for frame in 0..160 {
        if frame > 0 {
            elapsed += 0.016;
            if !fired
                && a.binding()
                    .completion_override
                    .is_some_and(|d| elapsed >= d)
            {
                a.completion_override_fired().unwrap();
                fired = true;
            }
        }
        a.begin_update(0.016).unwrap();
        while let Some(e) = a.next_update().unwrap() {
            if waiting {
                assert!(
                    matches!(
                        e,
                        Event::Number(NumberEvent {
                            action: NumberAction::Set,
                            part: NumberPart::Amount,
                            value: 2.,
                            ..
                        })
                    ),
                    "source Apply must precede the immediately following forced Set: {e:?}"
                );
                waiting = false;
                checked = true;
            }
            match e {
                Event::Countup(countup::Event::Apply { .. }) => waiting = true,
                Event::Measure(_) => a
                    .resolve_measurement(countup::Bounds {
                        amount_width: 0.14,
                        multiplier_width: 0.14,
                        signed_parent_scale_x: 1.,
                    })
                    .unwrap(),
                Event::GateReady => a.request_end().unwrap(),
                _ => {}
            }
        }
        if a.snapshot().removed {
            break;
        }
    }
    assert!(checked && !waiting);
}
#[test]
fn forced_set_retains_no_guessing_and_draw_queries_never_advance_or_recenter() {
    let mut n = NumberText::new();
    let c = config(NumberPart::Amount);
    let identity = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
    assert!(n.world_bounds(identity).unwrap().is_none());
    n.apply(
        event(NumberAction::Set, 0., 12345.5, 0., 12345.5, false),
        Font::Digits,
        c,
    )
    .unwrap();
    let old = n.retained_width();
    assert!(old > 1.);
    n.apply(
        event(NumberAction::Set, 12345.5, 1., 12345.5, 1., false),
        Font::Digits,
        c,
    )
    .unwrap();
    assert_eq!(n.retained_width(), old);
    let l = n.layout().unwrap();
    let rows = [[0., -2., 0., 3.], [-1., 0., 0., 4.], [0.5, 0., 1., -8.]];
    let b = n.world_bounds(rows).unwrap().unwrap();
    assert_eq!(
        b.min,
        [3. - l.height, 4. - l.bound_right, -8. + 0.5 * l.bound_left]
    );
    assert_eq!(
        b.max,
        [3. + l.height, 4. - l.bound_left, -8. + 0.5 * l.bound_right]
    );
    for _ in 0..3 {
        assert_eq!(n.world_bounds(rows).unwrap().unwrap(), b);
        assert_eq!(n.retained_width(), old)
    }
    assert!(
        !n.apply(
            event(NumberAction::Update, 1., 1., 12345.5, 1., true),
            Font::Digits,
            c
        )
        .unwrap()
    );
    assert_eq!(n.retained_width(), old);
    assert!(
        n.apply(
            event(NumberAction::Set, 1., 1., 1., 1., true),
            Font::Digits,
            c
        )
        .unwrap()
    );
    assert_eq!(n.retained_width(), 0.);
    assert!(n.layout().unwrap().bound_left > l.bound_left);
    let text = n.text().to_owned();
    assert!(
        n.apply(
            event(NumberAction::Set, 1., f64::NAN, 1., 1., true),
            Font::Digits,
            c
        )
        .is_err()
    );
    assert_eq!(n.text(), text);
    assert_eq!(n.retained_width(), 0.);
    let mut bad = identity;
    bad[0][0] = f64::INFINITY;
    assert!(n.world_bounds(bad).is_err());
    n.apply(
        event(NumberAction::Reset, 0., 0., 0., 0., false),
        Font::Digits,
        c,
    )
    .unwrap();
    assert_eq!(n.text(), "");
    assert!(n.layout().is_none());
}

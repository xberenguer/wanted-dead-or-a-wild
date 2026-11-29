use wanted_round::{
    app::{App, Screen},
    game::{Mode, Phase},
    reel_objects::{Provenance, Registration, Retained},
    reel_vs::native::{Award, Session},
    text_presentation::Input,
    win_events::currency_amount,
    win_run::{Run, Win, summarize},
    win_sequence::{Command, Context, Execution, Mode as PresentationMode, Selection},
};
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        let b = self.0[0];
        self.0 = &self.0[1..];
        b
    }
    fn int<const N: usize>(&mut self) -> [u8; N] {
        core::array::from_fn(|_| self.byte())
    }
    fn word(&mut self) -> u32 {
        u32::from_le_bytes(self.int())
    }
    fn amount(&mut self) -> u64 {
        u64::from_le_bytes(self.int())
    }
    fn float(&mut self) -> f64 {
        f64::from_le_bytes(self.int())
    }
}
#[test]
fn source_summaries_preserve_full_grid_zero_base_and_per_win_f64_addition() {
    let bytes = include_bytes!("fixtures/win_run/summary-source.bin");
    assert_eq!(&bytes[..8], b"WRSUM001");
    let mut r = Reader(&bytes[8..]);
    let cases = u16::from_le_bytes(r.int());
    assert_eq!(cases, 243);
    let mut distinguishes_total_division = false;
    for case in 0..cases {
        let n = r.byte();
        let stake = r.word();
        let mut wins = Vec::new();
        for _ in 0..n {
            let mask = r.word();
            let count = r.byte();
            let cents = r.amount();
            let factor = r.float();
            wins.push(Win {
                symbol: Some(3),
                mask,
                count,
                cents,
                factor,
                text: Input {
                    amount: currency_amount(cents).unwrap(),
                    base_amount: Some(0.01),
                    multipliers: None,
                },
            })
        }
        let mask = r.word();
        let count = r.byte();
        let cents = r.amount();
        let factor = r.float();
        let amount = r.float();
        let got = summarize(&wins).unwrap();
        assert_eq!(
            (got.mask, got.count, got.cents),
            (mask, count, cents),
            "case{case}"
        );
        assert_eq!(got.symbol, None);
        assert_eq!(got.text.base_amount, Some(0.));
        assert_eq!(got.text.multipliers, None);
        assert_eq!(got.factor.to_bits(), factor.to_bits(), "case{case}");
        assert_eq!(got.text.amount.to_bits(), amount.to_bits(), "case{case}");
        distinguishes_total_division |=
            factor.to_bits() != (amount / currency_amount(stake as u64).unwrap()).to_bits();
    }
    assert!(distinguishes_total_division);
    assert!(r.0.is_empty());
}
fn captured(seed: u64, mode: Mode) -> (App, Award) {
    let mut app = App::fresh_boot(seed, None);assert!(app.open_credits(0));
    for _ in 0..5 {
        app.large_button(false, 0)
    }
    for _ in 0..6 {
        app.small_button(false, 0)
    }
    app.large_button(false, 0);
    assert_eq!(app.screen, Screen::Game);
    assert_eq!(app.game.credits, 500000);
    let mut arena = Box::<Retained<768, 17>>::new_uninit();
    let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    });
    let model = Retained::initialize(
        &mut arena,
        &regs,
        Provenance::NativePolicy { sha256: [7; 32] },
    )
    .unwrap();
    let mut session = Session::<768, 16>::seed(model, &app.game, 0).unwrap();
    if mode == Mode::Train {
        assert!(app.game.buy(mode, 100));
        session.observe(model, &app.game).unwrap();
        app.large_button(false, 101)
    } else {
        app.large_button(false, 100)
    }
    session.observe(model, &app.game).unwrap();
    for tick in 1..=1000 {
        let now = 101 + tick * 33;
        app.tick(now);
        session.observe(model, &app.game).unwrap();
        session.update(model, &app.game, now, tick as u64).unwrap();
        if app.game.phase == Phase::Award {
            let award = *session.award.as_ref().unwrap();
            assert_eq!(award.bindings, model.freeze_visible());
            assert_eq!(award.token, session.token());
            assert_eq!(award.mode, mode);
            assert!(session.usable());
            return (app, award);
        }
    }
    panic!("no actual {mode:?} award for seed{seed}")
}
fn context(mode: Mode, turbo: bool, super_turbo: bool) -> Context {
    Context {
        mode: if mode == Mode::Train {
            PresentationMode::Train
        } else {
            PresentationMode::Base
        },
        turbo,
        super_turbo,
        any_win_multipliers: false,
    }
}
#[test]
fn actual_paid_and_purchased_train_awards_bind_all_source_requests_without_financial_mutation() {
    let mut rounds = 0;
    let mut vs_rounds = 0;
    for mode in [Mode::Base, Mode::Train] {
        for seed in 1..=32 {
            let (app, award) = captured(seed, mode);
            let before = app.clone();
            let wins = award.wins.unwrap();
            let groups = wins.grouped().unwrap();
            vs_rounds += usize::from(groups.any_win_multipliers());
            for (turbo, super_turbo) in [(false, false), (true, false), (false, true), (true, true)]
            {
                let mut run =
                    Run::ordinary(1000 + seed as u32, award, context(mode, turbo, super_turbo))
                        .unwrap();
                assert_eq!(run.award(), &award);
                assert_eq!(run.summary().cents, app.game.last_win);
                assert_eq!(run.summary().text.multipliers, None);
                let expected = if mode == Mode::Train {
                    if turbo || super_turbo {
                        Execution::Summarized
                    } else {
                        Execution::Serial
                    }
                } else if super_turbo || !groups.any_win_multipliers() {
                    Execution::Summarized
                } else {
                    Execution::Serial
                };
                assert_eq!(run.execution(), expected);
                let mut completed = false;
                for _ in 0..200 {
                    let Some(step) = run.next_step().unwrap() else {
                        panic!("unresolved future without request")
                    };
                    match step.command {
                        Command::Show {
                            token, selection, ..
                        } => {
                            let win = step.win.unwrap();
                            match selection {
                                Selection::Win(i) => {
                                    let g = award.wins.unwrap().grouped_win(i as usize).unwrap();
                                    assert_eq!(
                                        (win.mask, win.count, win.cents, win.symbol),
                                        (g.mask, g.count, g.amount as u64, Some(g.symbol))
                                    );
                                    assert_eq!(
                                        win.text,
                                        award.wins.unwrap().text_input(i as usize).unwrap()
                                    )
                                }
                                Selection::Summary => assert_eq!(win, run.summary()),
                            }
                            // Controlled backend futures test the adapter's binding, not animation
                            // timing or Game phase integration. No token auto-completes in Run.
                            run.resolve(token).unwrap();
                        }
                        Command::After { token, .. } => {
                            assert!(step.win.is_none());
                            run.resolve(token).unwrap()
                        }
                        Command::HalfColor { .. } => assert!(step.win.is_none()),
                        Command::Complete => {
                            assert!(step.win.is_none());
                            completed = true;
                            break;
                        }
                        other => panic!("unexpected {other:?}"),
                    }
                }
                assert!(completed && run.finished());
                assert!(run.next_step().unwrap().is_none());
                assert_eq!(app.game, before.game);
                assert_eq!((app.screen, app.auto), (before.screen, before.auto));
            }
            rounds += 1;
        }
    }
    assert_eq!(rounds, 64);
    assert!(vs_rounds > 0);
}
#[test]
fn waiting_tokens_and_cancellation_cannot_resolve_another_captured_round() {
    let (app, award) = captured(2, Mode::Base);
    let before = app.clone();
    let mut first = Run::ordinary(9, award, context(Mode::Base, false, false)).unwrap();
    let mut second = Run::ordinary(10, award, context(Mode::Base, false, false)).unwrap();
    let first_token = loop {
        match first.next_step().unwrap().unwrap().command {
            Command::After { token, .. } | Command::Show { token, .. } => break token,
            _ => {}
        }
    };
    let second_token = loop {
        match second.next_step().unwrap().unwrap().command {
            Command::After { token, .. } | Command::Show { token, .. } => break token,
            _ => {}
        }
    };
    assert!(first.next_step().unwrap().is_none());
    assert!(!first.finished());
    assert!(second.resolve(first_token).is_err());
    assert!(second.next_step().unwrap().is_none());
    second.resolve(second_token).unwrap();
    first.reveal_started(false, false);
    assert!(matches!(
        first.next_step().unwrap().unwrap().command,
        Command::Cancelled { .. }
    ));
    assert!(first.cancelled());
    assert!(first.resolve(first_token).is_err());
    assert_eq!(app.game, before.game);
    assert_eq!((app.screen, app.auto), (before.screen, before.auto));
    let mut bad = award;
    bad.total += 1;
    assert!(Run::ordinary(11, bad, context(Mode::Base, false, false)).is_err());
    assert!(Run::ordinary(12, award, context(Mode::Train, false, false)).is_err());
}

#[test]
fn genuine_paid_summary_drives_real_retained_text_until_its_start_gate_and_natural_disposal() {
    use wanted_round::{
        text_presentation::{
            Event,
            fit::Bounds,
            keyed::KeyedLayer,
            owners::OwnerEvent,
            placement,
            resources::{Money, matrix::Affine},
        },
        win_sequence::{Phase as WinPhase, SummaryBehavior, TextFilters},
    };
    let (app, award) = (1..=64)
        .find_map(|seed| {
            let (app, award) = captured(seed, Mode::Base);
            (app.game.last_win > 0
                && app.game.last_win < 10 * u64::from(app.game.bet())
                && app.game.pending == Mode::Base
                && award.vs_columns == 0)
                .then_some((app, award))
        })
        .expect("actual small paid win");
    let before = app.game.clone();
    let ctx = context(Mode::Base, false, false);
    let mut run = Run::ordinary(42, award, ctx).unwrap();
    let (token, win, summary) = loop {
        let step = run.next_step().unwrap().unwrap();
        match step.command {
            Command::Show {
                token,
                phase: WinPhase::Wins,
                selection: Selection::Summary,
                summary,
                ..
            } => break (token, step.win.unwrap(), summary),
            Command::Show { token, .. } | Command::After { token, .. } => {
                run.resolve(token).unwrap()
            }
            Command::HalfColor { .. } => {}
            other => panic!("missing summary: {other:?}"),
        }
    };
    assert_eq!(summary, SummaryBehavior::Summary);
    let filters = TextFilters {
        context: ctx,
        autoplay: false,
        large_win: false,
        reduced_total_factor: win.factor,
        multiplier_presentation: false,
        full_duel: false,
        idle: false,
    };
    let selected: Vec<_> = filters.select(summary).into_iter().flatten().collect();
    assert_eq!(selected.len(), 1);
    let binding = selected[0];
    let position = placement::from_mask(win.mask, [0.55, 0.5], binding.offset).unwrap();
    let mut arena = Box::<KeyedLayer<4, 8, 8, 192>>::new_uninit();
    let layer = KeyedLayer::initialize(&mut arena).unwrap();
    // Explicit local event metadata: no source server position or payline IDs
    // are invented. Identity comes from the actual semantic win, not run 42.
    let key = win.presentation_key::<192>(None, Some(&[])).unwrap();
    let handle = layer
        .start(binding.variant, &key, win.text, position.position)
        .unwrap();
    let money = Money {
        decimal_digits: 2,
        decimal_separator: Some("."),
        thousand_separator: None,
    };
    let camera = Bounds {
        min: [-2., -2., -10.],
        max: [2., 2., 10.],
    };
    let mut gate = false;
    let mut removed = false;
    let mut held_tail = false;
    for _ in 0..180 {
        layer
            .begin_registration_update(binding.variant, 0.016)
            .unwrap();
        while let Some(e) = layer
            .next_registration_event(Affine::IDENTITY, money, |_| Some(camera))
            .unwrap()
        {
            if let OwnerEvent::Actor {
                event: Event::GateReady,
                ..
            } = e
            {
                assert!(!gate);
                gate = true;
                // This test's other renderer/timer futures are controlled.
                // The text gate itself comes only from the real shared source
                // registration queue, not Game's existing Award age.
                layer.end_key(binding.variant, &key).unwrap();
                run.resolve(token).unwrap();
            }
        }
        if layer.view(handle).is_some() {
            layer.begin_owner_update(handle, 0.016).unwrap();
            while let Some(e) = layer
                .next_owner_event(Affine::IDENTITY, money, |_| Some(camera))
                .unwrap()
            {
                match e {
                    OwnerEvent::Actor {
                        event: Event::GateReady,
                        ..
                    } => {
                        assert!(!gate);
                        gate = true;
                        layer.end_key(binding.variant, &key).unwrap();
                        run.resolve(token).unwrap()
                    }
                    OwnerEvent::Actor {
                        event: Event::Removed,
                        ..
                    } => removed = true,
                    _ => {}
                }
            }
        }
        if gate {
            held_tail |= layer.view(handle).is_some();
            while let Some(step) = run.next_step().unwrap() {
                match step.command {
                    Command::After { token, .. } | Command::Show { token, .. } => {
                        run.resolve(token).unwrap()
                    }
                    Command::Complete => {}
                    other => panic!("{other:?}"),
                }
            }
        } else {
            assert!(run.next_step().unwrap().is_none());
            assert!(!run.finished())
        }
        assert_eq!(app.game, before);
        if removed {
            break;
        }
    }
    assert!(gate && held_tail && removed && run.finished());
    assert_eq!(layer.occupied(), 0);
    assert_eq!(layer.key_count(), 0);
    assert!(layer.usable());
}

#[test]
fn native_semantic_keys_use_cents_and_reject_unrepresentable_multiplier_metadata() {
    use wanted_round::{
        text_presentation::Multipliers,
        win_key::{Fields, Key},
    };
    let mut win = Win {
        symbol: Some(3),
        mask: 31,
        count: 5,
        cents: 100,
        factor: 2.,
        text: Input {
            amount: 1.,
            base_amount: Some(0.5),
            multipliers: Some(Multipliers {
                values: [2., 3., 0., 0., 0.],
                len: 2,
            }),
        },
    };
    let key = win.presentation_key::<192>(None, Some(&[])).unwrap();
    let expected = Key::encode(Fields {
        symbol: Some("3"),
        mask: "1111100000000000000000000",
        count: "5",
        position: None,
        amount: "100",
        multipliers: Some(&[2, 3]),
        payline_ids: Some(&[]),
    })
    .unwrap();
    assert_eq!(key, expected);
    win.factor = 999.;
    win.text.base_amount = None;
    assert_eq!(win.presentation_key::<192>(None, Some(&[])).unwrap(), key);
    assert_ne!(
        win.presentation_key::<192>(Some(["1.25", "0"]), Some(&[]))
            .unwrap(),
        key
    );
    for value in [f64::NAN, f64::INFINITY, -1., 1.5, 65536.] {
        win.text.multipliers.as_mut().unwrap().values[0] = value;
        assert!(win.presentation_key::<192>(None, Some(&[])).is_err());
    }
    win.text.multipliers.as_mut().unwrap().len = 6;
    assert!(win.presentation_key::<192>(None, Some(&[])).is_err());
}

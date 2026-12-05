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
    let mut app = App::fresh_boot(seed, None);
    assert!(app.open_credits(0));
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
    let (step, win, summary) = loop {
        let step = run.next_step().unwrap().unwrap();
        match step.command {
            Command::Show {
                phase: WinPhase::Wins,
                selection: Selection::Summary,
                summary,
                ..
            } => break (step, step.win.unwrap(), summary),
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
    // Use the actual complete source phase list, not a one-text placeholder.
    // The other sequence phases in this single-Summary owner test stay controlled.
    use wanted_round::{
        renderer_admission::{
            Admission, Catalog, Cell, Context as RendererContext, Grids, Kind, Reveal, State,
        },
        show_win::{Event as ParentEvent, Future},
        win_dispatch::{Event as DispatchEvent, Renderer},
    };
    let mut renderer = Renderer::new(
        200,
        Catalog {
            wild: 1,
            scatter: 15 << 11,
        },
    )
    .unwrap();
    assert!(renderer.phase_len(wanted_round::renderer_admission::Phase::Wins) > 32);
    let mut show = renderer.begin::<80>(101, step, None, false).unwrap();
    assert_eq!(show.win(), win);
    assert!(show.resolve(&mut run).is_err());
    // The capture excludes VS. Actual bindings and original landed kinds match.
    let visible = core::array::from_fn(|i| {
        Some(Cell {
            symbol: app.game.grid[i / 5][i % 5],
            object: award.bindings.cells[i].unwrap().key(),
        })
    });
    let grids = Grids {
        visible: &visible,
        stickied: None,
        sticky_present: 0,
        result_present: None,
    };
    let renderer_context = RendererContext {
        turbo: false,
        autoplay: false,
        super_turbo: false,
        state: State::Other,
        reveal: Reveal::Other,
        large_win: false,
        total_factor: win.cents as f64 / f64::from(app.game.bet()),
        tier_offset: 0.,
    };
    let mut text = None;
    let mut starts = 0;
    let mut registered = None;
    while let Some(event) = renderer.next(&mut show).unwrap() {
        match event {
            DispatchEvent::Start {
                registration,
                callback,
                win: input,
                ..
            } => {
                starts += 1;
                assert_eq!(input, win);
                let future = match renderer.admit(&show, renderer_context, &grids).unwrap() {
                    Admission::Skip => Future::Null,
                    Admission::Start { .. } => {
                        assert_eq!(registration.spec().kind, Kind::Text(binding.variant));
                        assert!(text.is_none());
                        let handle = layer
                            .start(binding.variant, &key, input.text, position.position)
                            .unwrap();
                        text = Some((handle, callback));
                        registered = Some(registration);
                        Future::Pending
                    }
                };
                show.start_return(callback, future).unwrap();
            }
            DispatchEvent::Parent(ParentEvent::PresentWin { summary }) => assert!(summary),
            DispatchEvent::Parent(ParentEvent::HideSymbols) => {}
            DispatchEvent::Parent(ParentEvent::Returned) => show.begin_observe().unwrap(),
            other => panic!("unexpected constructing Summary event {other:?}"),
        }
    }
    assert_eq!(
        starts,
        renderer.phase_len(wanted_round::renderer_admission::Phase::Wins)
    );
    let (handle, callback) = text.unwrap();
    let mut parent_gate = |layer: &mut KeyedLayer<4, 8, 8, 192>, run: &mut Run| {
        show.start_ready(callback).unwrap();
        let mut order = Vec::new();
        while let Some(event) = renderer.next(&mut show).unwrap() {
            match event {
                DispatchEvent::End {
                    registration,
                    callback,
                } => {
                    assert_eq!(Some(registration), registered);
                    assert_eq!(layer.end_key(binding.variant, &key).unwrap(), Some(handle));
                    show.end_return(callback, Future::Pending).unwrap();
                    order.push("end");
                }
                DispatchEvent::Parent(ParentEvent::Signal) => {
                    assert!(show.resolve(run).is_err());
                    order.push("signal");
                }
                DispatchEvent::Parent(ParentEvent::Complete) => {
                    show.resolve(run).unwrap();
                    assert!(show.resolve(run).is_err());
                    order.push("complete");
                }
                DispatchEvent::Parent(ParentEvent::ShowSymbols) => order.push("show"),
                other => panic!("unexpected parent event {other:?}"),
            }
        }
        assert_eq!(order, ["end", "signal", "complete", "show"]);
    };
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
                parent_gate(layer, &mut run);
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
                        parent_gate(layer, &mut run)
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

#[test]
fn actual_idle_line_and_text_futures_join_the_parent_and_keep_both_natural_tails() {
    use wanted_round::{
        line_presentation::{Actor as Line, Event as LineEvent},
        show_win::{
            Actor as Registration, Callback, Event as ParentEvent, Future, Invocation,
            Phase as ParentPhase, Summary,
        },
        text_presentation::{
            Event as TextEvent,
            fit::Bounds,
            keyed::KeyedLayer,
            owners::{Handle, OwnerEvent},
            placement,
            resources::{Money, matrix::Affine},
        },
        win_key::Key,
        win_presentation::LineVariant,
        win_sequence::TextVariant,
    };
    type Layer = KeyedLayer<4, 8, 8, 192>;
    struct Rig<'a> {
        parent: Invocation<2>,
        line: Option<Line>,
        layer: &'a mut Layer,
        win: Win,
        key: Key<192>,
        text: Option<Handle>,
        starts: [Option<Callback>; 2],
        ends: [Option<Callback>; 2],
        line_removed: bool,
        text_removed: bool,
        held: bool,
        events: Vec<&'static str>,
    }
    impl Rig<'_> {
        fn parent_events(&mut self) {
            while let Some(e) = self.parent.next_event() {
                match e {
                    ParentEvent::Start {
                        actor, callback, ..
                    } => {
                        if actor == Registration(7) {
                            let rows = wanted_round::game::LINES.map(|row| row.map(|v| v as u8));
                            let line = Line::new(
                                LineVariant::ManualIdle,
                                self.win.mask,
                                self.win.count,
                                rows,
                            )
                            .unwrap();
                            assert!(line.paths() != 0);
                            self.line = Some(line);
                        } else {
                            assert_eq!(actor, Registration(8));
                            let p = placement::from_mask(
                                self.win.mask,
                                [0.55, 0.5],
                                TextVariant::IdleNormal.binding().offset,
                            )
                            .unwrap();
                            self.text = Some(
                                self.layer
                                    .start(
                                        TextVariant::IdleNormal,
                                        &self.key,
                                        self.win.text,
                                        p.position,
                                    )
                                    .unwrap(),
                            );
                        }
                        self.parent.start_return(callback, Future::Pending).unwrap();
                        self.starts[callback.index()] = Some(callback);
                    }
                    ParentEvent::End { actor, callback } => {
                        if actor == Registration(7) {
                            self.events.push("end-line");
                            let line = self.line.as_mut().unwrap();
                            line.request_end().unwrap();
                            assert_eq!(line.next_command_event().unwrap(), None);
                            assert!(!line.state().removed);
                        } else {
                            self.events.push("end-text");
                            assert_eq!(
                                self.layer
                                    .end_key(TextVariant::IdleNormal, &self.key)
                                    .unwrap(),
                                self.text
                            );
                        }
                        self.ends[callback.index()] = Some(callback);
                        self.parent.end_return(callback, Future::Pending).unwrap();
                    }
                    ParentEvent::Returned => self.parent.begin_observe().unwrap(),
                    ParentEvent::HideSymbols => self.events.push("hide"),
                    ParentEvent::ShowSymbols => self.events.push("show"),
                    ParentEvent::Signal => {
                        assert!(self.line_removed && self.text_removed);
                        self.events.push("signal");
                    }
                    ParentEvent::Complete => self.events.push("complete"),
                    other => panic!("unexpected idle event {other:?}"),
                }
            }
        }
        fn line_events(&mut self) {
            while let Some(e) = self.line.as_mut().unwrap().next_event().unwrap() {
                match e {
                    LineEvent::GateReady => {
                        self.events.push("line-ready");
                        self.parent.start_ready(self.starts[0].unwrap()).unwrap();
                    }
                    LineEvent::Removed => {
                        self.line_removed = true;
                        self.events.push("line-removed");
                        self.parent.end_ready(self.ends[0].unwrap()).unwrap();
                    }
                }
                self.parent_events();
            }
        }
        fn text_event(&mut self, e: OwnerEvent) {
            match e {
                OwnerEvent::Actor {
                    event: TextEvent::GateReady,
                    handle,
                } => {
                    assert_eq!(Some(handle), self.text);
                    self.events.push("text-ready");
                    self.parent.start_ready(self.starts[1].unwrap()).unwrap();
                }
                OwnerEvent::Actor {
                    event: TextEvent::Removed,
                    handle,
                } => {
                    assert_eq!(Some(handle), self.text);
                    self.text_removed = true;
                    self.events.push("text-removed");
                    self.parent.end_ready(self.ends[1].unwrap()).unwrap();
                }
                _ => {}
            }
            self.parent_events();
        }
    }
    // Genuine ordinary win data comes from a paid native reveal, not a forced
    // grid. This covers the parent and its two actual owners, not the still
    // unfinished whole live scene/registration-selection/Game Award bridge.
    let (app, award) = (1..=64)
        .find_map(|seed| {
            let (a, r) = captured(seed, Mode::Base);
            (a.game.last_win > 0 && a.game.pending == Mode::Base && r.vs_columns == 0)
                .then_some((a, r))
        })
        .unwrap();
    let before = app.clone();
    let mut run = Run::ordinary(93, award, context(Mode::Base, false, false)).unwrap();
    let win = loop {
        let step = run.next_step().unwrap().unwrap();
        match step.command {
            Command::Show {
                phase: wanted_round::win_sequence::Phase::Wins,
                selection: Selection::Win(_),
                ..
            } => break step.win.unwrap(),
            Command::Show { token, .. } | Command::After { token, .. } => {
                run.resolve(token).unwrap()
            }
            Command::HalfColor { .. } => {}
            other => panic!("missing actual individual win {other:?}"),
        }
    };
    let key = win.presentation_key::<192>(None, Some(&[])).unwrap();
    let mut arena = Box::<Layer>::new_uninit();
    let layer = Layer::initialize(&mut arena).unwrap();
    let mut rig = Rig {
        parent: Invocation::new(
            94,
            ParentPhase::Idle,
            Summary::None,
            false,
            false,
            &[Registration(7), Registration(8)],
        )
        .unwrap(),
        line: None,
        layer,
        win,
        key,
        text: None,
        starts: [None; 2],
        ends: [None; 2],
        line_removed: false,
        text_removed: false,
        held: false,
        events: Vec::new(),
    };
    rig.parent_events();
    assert!(!rig.parent.signalled());
    let money = Money {
        decimal_digits: 2,
        decimal_separator: Some("."),
        thousand_separator: None,
    };
    let camera = Bounds {
        min: [-2., -2., -10.],
        max: [2., 2., 10.],
    };
    // Declared owner traversal for this bridge test. Original whole-scene
    // traversal/engine-delta smoothing and physical render timing are separate.
    for _ in 0..400 {
        for path in 0..15 {
            for segment in 0..4 {
                let line = rig.line.as_mut().unwrap();
                if line.state().removed || line.paths() & (1 << path) == 0 {
                    continue;
                }
                line.begin_material_update(path, segment, 0.016).unwrap();
                rig.line_events();
            }
        }
        rig.layer
            .begin_registration_update(TextVariant::IdleNormal, 0.016)
            .unwrap();
        while let Some(e) = rig
            .layer
            .next_registration_event(Affine::IDENTITY, money, |_| Some(camera))
            .unwrap()
        {
            rig.text_event(e);
        }
        if let Some(handle) = rig.text.filter(|&h| rig.layer.view(h).is_some()) {
            rig.layer.begin_owner_update(handle, 0.016).unwrap();
            while let Some(e) = rig
                .layer
                .next_owner_event(Affine::IDENTITY, money, |_| Some(camera))
                .unwrap()
            {
                rig.text_event(e);
            }
        }
        if rig.ends.iter().all(Option::is_some) && !(rig.line_removed && rig.text_removed) {
            rig.held = true;
            assert!(!rig.parent.completed());
        }
        assert_eq!(app.game, before.game);
        assert_eq!((app.screen, app.auto), (before.screen, before.auto));
        if rig.parent.completed() {
            break;
        }
    }
    assert!(rig.parent.completed() && rig.line_removed && rig.text_removed && rig.held);
    assert_eq!(rig.layer.occupied(), 0);
    assert_eq!(rig.layer.key_count(), 0);
    let pos = |name| rig.events.iter().position(|&e| e == name).unwrap();
    assert!(pos("end-line") < pos("end-text"));
    assert!(pos("end-text") < pos("show"));
    assert!(pos("show") < pos("complete"));
    assert!(pos("line-removed") < pos("complete") && pos("text-removed") < pos("complete"));
}

#[test]
fn bound_shows_preserve_frozen_win_data_and_only_resolve_the_actual_subscribed_sequence() {
    use wanted_round::show_win::Event as E;
    let (app, award) = (1..=32)
        .find_map(|seed| {
            let (a, r) = captured(seed, Mode::Base);
            (a.game.last_win > 0 && r.vs_columns == 0).then_some((a, r))
        })
        .unwrap();
    let ctx = context(Mode::Base, false, false);
    let mut run = Run::ordinary(801, award, ctx).unwrap();
    let mut other = Run::ordinary(802, award, ctx).unwrap();
    let mut timer = None;
    let step = loop {
        let step = run.next_step().unwrap().unwrap();
        match step.command {
            Command::Show { .. } => break step,
            Command::After { token, .. } => {
                timer = Some(step);
                run.resolve(token).unwrap();
            }
            Command::HalfColor { .. } => {}
            other => panic!("missing Show {other:?}"),
        }
    };
    assert!(timer.unwrap().show::<1>(0, false, &[]).is_err());
    assert!(
        wanted_round::win_run::Step { win: None, ..step }
            .show::<1>(0, false, &[])
            .is_err()
    );
    let original = step.win.unwrap();
    // Explicit argument-adaptation diagnostic, not an invented native GridInit
    // event: the ordinary sequencer currently emits that phase as an After.
    let Command::Show {
        token,
        selection,
        summary,
        ..
    } = step.command
    else {
        panic!()
    };
    let grid_step = wanted_round::win_run::Step {
        command: Command::Show {
            token,
            phase: wanted_round::win_sequence::Phase::GridInit,
            selection,
            summary,
            wait_for_end_effects: false,
            emit_line_win: false,
        },
        win: Some(original),
    };
    let grid = grid_step.show::<1>(803, false, &[]).unwrap();
    let mut expected = original;
    expected.mask = (1 << 25) - 1;
    expected.symbol = None;
    assert_eq!(grid.win(), original);
    assert_eq!(grid.start_win(), expected);
    let mut show = step.show::<1>(804, false, &[]).unwrap();
    assert_eq!(show.win(), original);
    assert_eq!(show.start_win(), original);
    assert!(show.resolve(&mut run).is_err());
    assert_eq!(show.parent.next_event(), Some(E::Signal));
    assert!(show.resolve(&mut run).is_err());
    assert_eq!(show.parent.next_event(), Some(E::Returned));
    assert!(show.resolve(&mut run).is_err());
    show.parent.begin_observe().unwrap();
    assert!(show.resolve(&mut run).is_err());
    assert_eq!(show.parent.next_event(), Some(E::Complete));
    assert!(show.resolve(&mut other).is_err());
    show.resolve(&mut run).unwrap();
    assert!(show.resolve(&mut run).is_err());
    assert!(show.parent.next_event().is_none());
    assert_eq!(run.award(), &award);
    assert_eq!(app.game.last_win, award.total);
}

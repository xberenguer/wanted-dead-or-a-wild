use wanted_round::{
    renderer_admission::{Admission, Catalog, Cell, Context, Grids, Kind, Phase, Reveal, State},
    show_win::{Callback, Event as P, Future},
    text_presentation::Input,
    win_dispatch::{Event, Renderer, Show},
    win_run::{Step, Win},
    win_sequence::{
        Command, Context as SequenceContext, Mode, Phase as SequencePhase, Selection, Sequence,
        SummaryBehavior, Token,
    },
};
#[derive(Clone, Copy)]
struct Case {
    phase: u8,
    summary: u8,
    flags: u8,
    mode: u8,
    stick: bool,
}
fn phase(n: u8) -> SequencePhase {
    [
        SequencePhase::GridInit,
        SequencePhase::Init,
        SequencePhase::Wins,
        SequencePhase::Exit,
        SequencePhase::GridExit,
        SequencePhase::IdleGridInit,
        SequencePhase::IdleInit,
        SequencePhase::Idle,
    ][(n - 2) as usize]
}
fn token() -> Token {
    let mut s = Sequence::ordinary(
        1,
        SequenceContext {
            mode: Mode::Base,
            turbo: false,
            super_turbo: false,
            any_win_multipliers: false,
        },
        1,
    )
    .unwrap();
    loop {
        match s.next_command().unwrap() {
            Command::Show { token, .. } => return token,
            Command::After { token, .. } => s.resolve(token).unwrap(),
            Command::HalfColor { .. } => {}
            other => panic!("{other:?}"),
        }
    }
}
fn step(c: Case) -> Step {
    Step {
        command: Command::Show {
            token: token(),
            phase: phase(c.phase),
            selection: Selection::Win(0),
            summary: [
                SummaryBehavior::None,
                SummaryBehavior::Individual,
                SummaryBehavior::Summary,
            ][c.summary as usize],
            wait_for_end_effects: c.phase == 9,
            emit_line_win: c.phase == 4,
        },
        win: Some(Win {
            symbol: Some(1),
            mask: 7,
            count: 3,
            cents: 123,
            factor: 2.,
            text: Input {
                amount: 1.23,
                base_amount: None,
                multipliers: None,
            },
        }),
    }
}
fn context(c: Case, live_flags: u8) -> Context {
    Context {
        turbo: live_flags & 1 != 0,
        autoplay: live_flags & 2 != 0,
        super_turbo: live_flags & 4 != 0,
        state: if c.phase == 9 {
            State::Idle
        } else {
            [State::Other, State::Idle, State::TrainResult][(c.phase + c.flags) as usize % 3]
        },
        reveal: [
            Reveal::Other,
            Reveal::Multiplier,
            Reveal::FullDuel,
            Reveal::BonusFeatureWon,
        ][(c.flags + c.summary) as usize % 4],
        large_win: c.flags & 4 != 0,
        total_factor: 2.,
        tier_offset: if c.flags & 1 != 0 { 0. } else { 0.5 },
    }
}
struct Call {
    id: u8,
    start: Callback,
    start_future: Future,
    end: Option<(Callback, Future)>,
}
struct Driver {
    renderer: Renderer,
    next_id: u64,
    log: Vec<String>,
}
impl Driver {
    fn note(&mut self, tag: &str, text: impl AsRef<str>) {
        self.log.push(format!("{tag}:{}", text.as_ref()));
    }
    fn results(show: &Show<80>) -> String {
        (0..80)
            .map_while(|i| show.result_registration(i))
            .map(|r| r.index().to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
    fn pump(
        &mut self,
        show: &mut Show<80>,
        c: Case,
        tag: &str,
        child: bool,
        calls: &mut Vec<Call>,
        flags: &mut u8,
        nested: &mut bool,
        changed: &mut bool,
    ) {
        while let Some(e) = self.renderer.next(show).unwrap() {
            match e {
                Event::Start {
                    registration,
                    callback,
                    win,
                    position,
                    symbol_publications,
                } => {
                    assert_eq!(callback.index(), calls.len());
                    assert_eq!(position, None);
                    let id = registration.index();
                    self.note(
                        tag,
                        format!(
                            "start|{id}|{}|{}|{}",
                            win.mask,
                            win.symbol.map_or_else(|| "-".into(), |s| s.to_string()),
                            u8::from(symbol_publications)
                        ),
                    );
                    if c.mode == 4 && !child && !*nested {
                        *nested = true;
                        self.invoke(
                            Case {
                                mode: 2,
                                stick: false,
                                ..c
                            },
                            "child",
                            true,
                        );
                    }
                    let is_cell = matches!(
                        registration.spec().kind,
                        Kind::Animation { .. } | Kind::Tween { .. } | Kind::GlobalTween(_)
                    );
                    let visible = core::array::from_fn(|i| {
                        Some(Cell {
                            symbol: 1,
                            object: 500 + i as u16,
                        })
                    });
                    let grids = Grids {
                        visible: &visible,
                        stickied: None,
                        sticky_present: 0,
                        result_present: None,
                    };
                    let admission = if is_cell && c.summary != 2 {
                        // Kc instance construction precedes selection/filtering.
                        self.note(tag, format!("create|{id}"));
                        if c.mode == 6 && !*changed {
                            *changed = true;
                            *flags ^= 1;
                            self.note(tag, format!("flags|{flags}"));
                        }
                        let a = self
                            .renderer
                            .admit(show, context(c, *flags), &grids)
                            .unwrap();
                        if matches!(
                            registration.spec().kind,
                            Kind::Animation { .. } | Kind::Tween { .. }
                        ) {
                            let selected = self
                                .renderer
                                .select_animation(show, context(c, *flags), &grids, || 0.)
                                .unwrap();
                            let mask = selected
                                .as_slice()
                                .iter()
                                .fold(0u32, |m, s| m | (1 << s.position));
                            assert_eq!(a, Admission::Start { cells: mask });
                        }
                        a
                    } else {
                        let a = self
                            .renderer
                            .admit(show, context(c, *flags), &grids)
                            .unwrap();
                        if matches!(a, Admission::Start { .. }) {
                            self.note(tag, format!("create|{id}"));
                        }
                        a
                    };
                    let result = match admission {
                        Admission::Skip => -1i64,
                        Admission::Start { cells } => i64::from(cells),
                    };
                    self.note(tag, format!("result|{id}|{result}"));
                    let future = if result < 0 {
                        Future::Null
                    } else if c.mode == 2 || (c.mode == 1 && id % 2 == 0) {
                        Future::Ready
                    } else {
                        Future::Pending
                    };
                    show.start_return(callback, future).unwrap();
                    calls.push(Call {
                        id,
                        start: callback,
                        start_future: future,
                        end: None,
                    });
                }
                Event::End {
                    registration,
                    callback,
                } => {
                    let call = &mut calls[callback.index()];
                    assert_eq!(registration.index(), call.id);
                    assert!(call.end.is_none());
                    self.note(tag, format!("end|{}", call.id));
                    let future = if c.mode == 3 || call.id % 3 == 0 {
                        Future::Null
                    } else if c.mode == 2 || call.id % 3 == 2 {
                        Future::Ready
                    } else {
                        Future::Pending
                    };
                    show.end_return(callback, future).unwrap();
                    call.end = Some((callback, future));
                }
                Event::Parent(e) => match e {
                    P::Stick => {
                        self.note(tag, "stick");
                        if c.mode == 5 && !child && !*nested {
                            *nested = true;
                            self.invoke(
                                Case {
                                    mode: 2,
                                    stick: false,
                                    ..c
                                },
                                "child",
                                true,
                            );
                        }
                    }
                    P::PresentWin { summary } => {
                        self.note(tag, format!("present|{}", u8::from(summary)))
                    }
                    P::HideSymbols => self.note(tag, format!("hide|{}", show.win().mask)),
                    P::ShowLine => self.note(tag, "line"),
                    P::Signal => self.note(tag, format!("signal|{}", Self::results(show))),
                    P::ShowSymbols => self.note(tag, format!("show|{}", show.win().mask)),
                    P::Returned => {
                        self.note(tag, "returned");
                        show.begin_observe().unwrap();
                    }
                    P::Complete => {
                        self.note(tag, format!("complete|{}", Self::results(show)));
                        if c.mode == 7 && !child {
                            self.invoke(
                                Case {
                                    mode: 2,
                                    stick: false,
                                    ..c
                                },
                                "child",
                                true,
                            );
                        }
                    }
                    other => panic!("untranslated dispatch event {other:?}"),
                },
            }
        }
    }
    fn invoke(&mut self, c: Case, tag: &str, child: bool) -> usize {
        self.next_id += 1;
        let mut show = self
            .renderer
            .begin::<80>(self.next_id, step(c), None, c.stick)
            .unwrap();
        let mut calls = Vec::new();
        let mut flags = c.flags;
        let mut nested = false;
        let mut changed = false;
        self.pump(
            &mut show,
            c,
            tag,
            child,
            &mut calls,
            &mut flags,
            &mut nested,
            &mut changed,
        );
        if !child {
            for i in (0..calls.len()).rev() {
                if calls[i].start_future != Future::Null {
                    show.start_ready(calls[i].start).unwrap();
                }
                self.pump(
                    &mut show,
                    c,
                    tag,
                    child,
                    &mut calls,
                    &mut flags,
                    &mut nested,
                    &mut changed,
                );
                self.note(tag, format!("action-s|{i}"));
            }
            for i in (0..calls.len()).rev() {
                if let Some((callback, future)) = calls[i].end.filter(|&(_, f)| f != Future::Null) {
                    let _ = future;
                    show.end_ready(callback).unwrap();
                }
                self.pump(
                    &mut show,
                    c,
                    tag,
                    child,
                    &mut calls,
                    &mut flags,
                    &mut nested,
                    &mut changed,
                );
                self.note(tag, format!("action-e|{i}"));
            }
        }
        assert!(show.completed());
        assert!(self.renderer.next(&mut show).unwrap().is_none());
        calls.len()
    }
}

#[test]
fn complete_original_phase_lists_filters_and_parent_future_joins_match_literal_source() {
    let source = include_str!("fixtures/win_dispatch/expected.txt");
    let mut driver = None;
    let mut current = None;
    let mut expected = Vec::new();
    let mut cases = 0;
    let mut events = 0;
    let mut max_calls = 0;
    let finish = |driver: &mut Option<Driver>,
                  current: &mut Option<Case>,
                  expected: &mut Vec<String>,
                  cases: &mut usize,
                  events: &mut usize,
                  max_calls: &mut usize| {
        if let Some(c) = current.take() {
            let d = driver.as_mut().unwrap();
            d.log.clear();
            let calls = d.invoke(c, "parent", false);
            assert_eq!(
                d.log, *expected,
                "phase{} summary{} flags{} mode{}",
                c.phase, c.summary, c.flags, c.mode
            );
            *cases += 1;
            *events += expected.len();
            *max_calls = (*max_calls).max(calls);
            expected.clear();
        }
    };
    for line in source.lines().filter(|l| !l.starts_with('#')) {
        if let Some(group) = line.strip_prefix("group|") {
            finish(
                &mut driver,
                &mut current,
                &mut expected,
                &mut cases,
                &mut events,
                &mut max_calls,
            );
            let (wild, scatter) = group.split_once(',').unwrap();
            driver = Some(Driver {
                renderer: Renderer::new(
                    12,
                    Catalog {
                        wild: wild.parse().unwrap(),
                        scatter: scatter.parse().unwrap(),
                    },
                )
                .unwrap(),
                next_id: 0,
                log: Vec::new(),
            });
        } else if let Some(header) = line.strip_prefix("case|") {
            finish(
                &mut driver,
                &mut current,
                &mut expected,
                &mut cases,
                &mut events,
                &mut max_calls,
            );
            let n: Vec<u8> = header.split(',').map(|v| v.parse().unwrap()).collect();
            current = Some(Case {
                phase: n[0],
                summary: n[1],
                flags: n[2],
                mode: n[3],
                stick: n[4] != 0,
            });
        } else {
            expected.push(line.to_string());
        }
    }
    finish(
        &mut driver,
        &mut current,
        &mut expected,
        &mut cases,
        &mut events,
        &mut max_calls,
    );
    assert_eq!((cases, events, max_calls), (3200, 183688, 66));
}

#[test]
fn preflight_and_renderer_ownership_fail_before_mutating_shared_sort_or_start_state() {
    let catalog = Catalog {
        wild: 1,
        scatter: 15 << 11,
    };
    let c = Case {
        phase: 7,
        summary: 0,
        flags: 0,
        mode: 2,
        stick: false,
    };
    let mut baseline = Driver {
        renderer: Renderer::new(41, catalog).unwrap(),
        next_id: 0,
        log: Vec::new(),
    };
    baseline.invoke(c, "parent", false);
    let mut driver = Driver {
        renderer: Renderer::new(41, catalog).unwrap(),
        next_id: 0,
        log: Vec::new(),
    };
    assert_eq!(driver.renderer.phase_len(Phase::Wins), 63);
    assert!(
        driver
            .renderer
            .begin::<32>(101, step(Case { phase: 4, ..c }), None, false)
            .is_err()
    );
    let mut malformed = step(c);
    malformed.win.as_mut().unwrap().mask = 1 << 25;
    assert!(
        driver
            .renderer
            .begin::<80>(102, malformed, None, false)
            .is_err()
    );
    assert!(
        driver
            .renderer
            .begin::<80>(
                103,
                Step {
                    command: Command::Complete,
                    win: step(c).win
                },
                None,
                false
            )
            .is_err()
    );
    let mut show = driver
        .renderer
        .begin::<80>(104, step(c), None, false)
        .unwrap();
    let mut foreign = Renderer::new(42, catalog).unwrap();
    assert!(foreign.next(&mut show).is_err());
    let grids = Grids {
        visible: &[None; 25],
        stickied: None,
        sticky_present: 0,
        result_present: None,
    };
    assert!(driver.renderer.admit(&show, context(c, 0), &grids).is_err());
    // begin does not sort yet; even an abandoned unopened Show cannot mutate it.
    driver.invoke(c, "parent", false);
    assert_eq!(driver.log, baseline.log);
    // Once a real Start is entered, only its actual generation may return it.
    let Some(Event::Start {
        callback: first, ..
    }) = driver.renderer.next(&mut show).unwrap()
    else {
        panic!()
    };
    let mut other = driver
        .renderer
        .begin::<80>(105, step(c), None, false)
        .unwrap();
    let Some(Event::Start {
        callback: wrong, ..
    }) = driver.renderer.next(&mut other).unwrap()
    else {
        panic!()
    };
    assert!(show.start_return(wrong, Future::Ready).is_err());
    assert!(show.start_ready(wrong).is_err());
    assert!(show.end_return(first, Future::Ready).is_err());
    show.start_return(first, Future::Ready).unwrap();
    assert!(show.start_return(first, Future::Ready).is_err());
    assert!(driver.renderer.admit(&show, context(c, 0), &grids).is_err());
}

#[test]
fn all_128_typed_callbacks_preserve_their_top_bits_and_original_result_order() {
    use wanted_round::{
        renderer_admission::Registration,
        show_win::{Invocation, Phase as ParentPhase, Summary},
    };
    let actors: Vec<_> = (0..128)
        .map(|i| Registration::from_index(i).unwrap())
        .collect();
    let mut p = Invocation::<128, Registration>::new(
        901,
        ParentPhase::Wins,
        Summary::None,
        false,
        false,
        &actors,
    )
    .unwrap();
    assert_eq!(p.next_event(), Some(P::PresentWin { summary: false }));
    let mut callbacks = Vec::new();
    for &actor in &actors {
        let Some(P::Start {
            actor: got,
            callback,
            ..
        }) = p.next_event()
        else {
            panic!()
        };
        assert_eq!(got, actor);
        p.start_return(callback, Future::Pending).unwrap();
        callbacks.push(callback);
    }
    assert_eq!(p.next_event(), Some(P::HideSymbols));
    assert_eq!(p.next_event(), Some(P::ShowLine));
    assert_eq!(p.next_event(), Some(P::Returned));
    p.begin_observe().unwrap();
    for &c in callbacks.iter().rev() {
        p.start_ready(c).unwrap();
    }
    for &actor in &actors {
        let Some(P::End {
            actor: got,
            callback,
        }) = p.next_event()
        else {
            panic!()
        };
        assert_eq!(got, actor);
        p.end_return(callback, Future::Ready).unwrap();
    }
    assert_eq!(p.next_event(), Some(P::Signal));
    assert_eq!(p.next_event(), Some(P::Complete));
    assert_eq!(p.next_event(), Some(P::ShowSymbols));
    assert!(p.next_event().is_none());
    for (i, &actor) in actors.iter().enumerate() {
        assert_eq!(p.result_actor(i), Some(actor));
    }
    assert_eq!(p.result_actor(128), None);
}

use wanted_round::{renderer_admission::*, win_sequence::SummaryBehavior};
fn number(s: &str) -> f64 {
    s.parse().unwrap()
}
fn grid(s: &str) -> Option<[Option<Cell>; 25]> {
    if s == "-" {
        return None;
    }
    let cells: Vec<_> = s
        .split(',')
        .map(|s| {
            if s == "-" {
                None
            } else {
                let (s, o) = s.split_once(':').unwrap();
                Some(Cell {
                    symbol: s.parse().unwrap(),
                    object: o.parse().unwrap(),
                })
            }
        })
        .collect();
    Some(cells.try_into().unwrap())
}
fn phase(p: u8) -> Phase {
    match p {
        0 => Phase::Attention,
        1 => Phase::Drop,
        2 => Phase::GridInit,
        3 => Phase::Init,
        4 => Phase::Wins,
        5 => Phase::Exit,
        6 => Phase::GridExit,
        7 => Phase::IdleGridInit,
        8 => Phase::IdleInit,
        9 => Phase::Idle,
        10 => Phase::IdleExit,
        11 => Phase::IdleGridExit,
        12 => Phase::Special(Special::Other),
        13 => Phase::Lock,
        14 => Phase::Special(Special::FullColor),
        15 => Phase::Special(Special::HalfColor),
        _ => panic!(),
    }
}
#[test]
fn literal_original_dispatch_and_start_filter_corpus() {
    let mut dispatcher = None;
    let mut cases = 0;
    for (line_no, line) in include_str!("fixtures/renderer_admission/goldens.tsv")
        .lines()
        .enumerate()
    {
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<_> = line.split('\t').collect();
        if f[0] == "group" {
            dispatcher = Some(
                Dispatcher::new(Catalog {
                    wild: f[1].parse().unwrap(),
                    scatter: f[2].parse().unwrap(),
                })
                .unwrap(),
            );
            continue;
        }
        let flags: u8 = f[2].parse().unwrap();
        let ctx = Context {
            turbo: flags & 1 != 0,
            autoplay: flags & 2 != 0,
            super_turbo: flags & 4 != 0,
            state: match f[3] {
                "0" => State::Other,
                "1" => State::Idle,
                "2" => State::TrainResult,
                _ => panic!(),
            },
            reveal: match f[4] {
                "0" => Reveal::Other,
                "1" => Reveal::Multiplier,
                "2" => Reveal::FullDuel,
                "3" => Reveal::BonusFeatureWon,
                _ => panic!(),
            },
            large_win: f[5] == "1",
            total_factor: number(f[6]),
            tier_offset: number(f[7]),
        };
        let win = Win {
            symbol: if f[8] == "-" {
                None
            } else {
                Some(f[8].parse().unwrap())
            },
            cents: f[9].parse().unwrap(),
            count: f[10].parse().unwrap(),
            mask: f[11].parse().unwrap(),
            position: if f[12] == "-" {
                None
            } else {
                let (x, y) = f[12].split_once(',').unwrap();
                Some([x.parse().unwrap(), y.parse().unwrap()])
            },
        };
        let visible = grid(f[15]).unwrap();
        let stickied = grid(f[16]);
        let grids = Grids {
            visible: &visible,
            stickied: stickied.as_ref(),
            sticky_present: f[13].parse().unwrap(),
            result_present: if f[14] == "-" {
                None
            } else {
                Some(f[14].parse().unwrap())
            },
        };
        let d = dispatcher.as_mut().unwrap();
        let mut c = d
            .begin(
                phase(f[0].parse().unwrap()),
                match f[1] {
                    "0" => SummaryBehavior::None,
                    "1" => SummaryBehavior::Individual,
                    "2" => SummaryBehavior::Summary,
                    _ => panic!(),
                },
                win,
            )
            .unwrap();
        let mut actual = Vec::new();
        while let Some(r) = d.next(&mut c) {
            actual.push(format!(
                "{}:{}",
                r.index(),
                match d.admit(r, &c, ctx, &grids) {
                    Admission::Skip => -1,
                    Admission::Start { cells } => cells as i32,
                }
            ))
        }
        assert_eq!(
            if actual.is_empty() {
                "-".into()
            } else {
                actual.join(",")
            },
            f[17],
            "source case line {}",
            line_no + 1
        );
        cases += 1;
    }
    assert_eq!(cases, 2384);
}
fn context() -> Context {
    Context {
        turbo: false,
        autoplay: false,
        super_turbo: false,
        state: State::Other,
        reveal: Reveal::Other,
        large_win: false,
        total_factor: 1.,
        tier_offset: 0.,
    }
}
fn win() -> Win {
    Win {
        symbol: Some(1),
        mask: 31,
        count: 3,
        cents: 100,
        position: None,
    }
}
fn catalog() -> Catalog {
    Catalog {
        wild: 1,
        scatter: 15 << 11,
    }
}
#[test]
fn live_filters_and_nested_dispatch_observe_shared_source_lists() {
    let mut d = Dispatcher::new(catalog()).unwrap();
    let mut outer = d
        .begin(Phase::IdleGridInit, SummaryBehavior::None, win())
        .unwrap();
    assert_eq!((outer.win.symbol, outer.win.mask), (None, (1 << 25) - 1));
    assert_eq!(d.next(&mut outer).unwrap().index(), 142);
    let mut inner = d
        .begin(Phase::IdleGridInit, SummaryBehavior::None, win())
        .unwrap();
    assert_eq!(d.next(&mut inner).unwrap().index(), 141);
    assert_eq!(d.next(&mut outer).unwrap().index(), 142); // original live-array mutation
    let c = d.begin(Phase::Wins, SummaryBehavior::None, win()).unwrap();
    let grid = [Some(Cell {
        symbol: 1,
        object: 19,
    }); 25];
    let g = Grids {
        visible: &grid,
        stickied: None,
        sticky_present: 0,
        result_present: None,
    };
    let r = Registration::from_index(126).unwrap();
    assert_eq!(d.admit(r, &c, context(), &g), Admission::Start { cells: 0 });
    assert_eq!(
        d.admit(
            r,
            &c,
            Context {
                autoplay: true,
                ..context()
            },
            &g
        ),
        Admission::Skip
    );
    let pulse = Registration::from_index(11).unwrap();
    assert_eq!(
        d.admit(pulse, &c, context(), &g),
        Admission::Start { cells: 0 }
    );
    assert_eq!(
        d.admit(
            pulse,
            &c,
            Context {
                turbo: true,
                ..context()
            },
            &g
        ),
        Admission::Start { cells: 1 }
    );
    let g = Grids {
        sticky_present: 1,
        ..g
    };
    assert_eq!(
        d.admit(
            pulse,
            &c,
            Context {
                turbo: true,
                ..context()
            },
            &g
        ),
        Admission::Start { cells: 2 }
    ); // dedup after eligibility
    assert!(matches!(
        Dispatcher::new(Catalog {
            wild: 1 << 20,
            scatter: 0
        }),
        Err(Error::Catalog)
    ));
    assert!(matches!(
        d.begin(
            Phase::Wins,
            SummaryBehavior::None,
            Win {
                mask: 1 << 25,
                ..win()
            }
        ),
        Err(Error::Mask)
    ));
    assert_eq!(Registration::from_index(147), Err(Error::Registration));
}
#[test]
fn actual_paid_awards_resolve_real_pooled_bindings_before_effect_selection() {
    use wanted_round::{
        app::App,
        game::{Mode, Phase as GamePhase},
        reel_objects::{Provenance, Registration as ObjectRegistration, Retained},
        reel_vs::native::Session,
        win_run::Run,
        win_sequence::{Command, Context as RunContext, Mode as RunMode},
    };
    let mut actual_awards = 0;
    let mut selected_cells = 0;
    for mode in [Mode::Base, Mode::Train] {
        for seed in 1..=8 {
            let mut app = App::fresh_boot(seed, None);assert!(app.open_credits(0));
            for _ in 0..5 {
                app.large_button(false, 0)
            }
            for _ in 0..6 {
                app.small_button(false, 0)
            }
            app.large_button(false, 0);
            let mut arena = Box::<Retained<768, 17>>::new_uninit();
            let regs = core::array::from_fn::<_, 17, _>(|kind| ObjectRegistration {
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
                if app.game.phase == GamePhase::Award {
                    break;
                }
            }
            assert_eq!(app.game.phase, GamePhase::Award);
            let award = *session.award.as_ref().unwrap();
            let before = app.game.clone();
            let cells = bound_cells(model, &award.bindings).unwrap();
            for (i, c) in cells.iter().enumerate() {
                let h = award.bindings.cells[i].unwrap();
                assert_eq!(c.unwrap().object, h.key());
                assert_eq!(c.unwrap().symbol, model.state(h).unwrap().kind)
            }
            let g = Grids {
                visible: &cells,
                stickied: None,
                sticky_present: 0,
                result_present: None,
            };
            let run = Run::ordinary(
                seed as u32,
                award,
                RunContext {
                    mode: if mode == Mode::Base {
                        RunMode::Base
                    } else {
                        RunMode::Train
                    },
                    turbo: false,
                    super_turbo: false,
                    any_win_multipliers: false,
                },
            )
            .unwrap();
            let mut d = Dispatcher::new(catalog()).unwrap();
            let native = Win::native(&run.summary(), None);
            assert_eq!(native.cents, award.total);
            let mut cursor = d
                .begin(Phase::Wins, SummaryBehavior::Summary, native)
                .unwrap();
            while let Some(r) = d.next(&mut cursor) {
                let a = d.admit(r, &cursor, context(), &g);
                if !matches!(r.spec().kind, Kind::Text(_)) {
                    assert_eq!(a, Admission::Skip)
                }
            }
            let mut run = run;
            for _ in 0..200 {
                let Some(step) = run.next_step().unwrap() else {
                    panic!("Unresolved controlled backend")
                };
                match step.command {
                    Command::Show {
                        token,
                        phase,
                        summary,
                        ..
                    } => {
                        let mut c = d
                            .begin(
                                Phase::ordinary(phase).unwrap(),
                                summary,
                                Win::native(&step.win.unwrap(), None),
                            )
                            .unwrap();
                        while let Some(r) = d.next(&mut c) {
                            if let Admission::Start { cells } = d.admit(r, &c, context(), &g) {
                                selected_cells += cells.count_ones()
                            }
                        }
                        run.resolve(token).unwrap()
                    }
                    Command::After { token, .. } => run.resolve(token).unwrap(),
                    Command::Complete => break,
                    Command::HalfColor { .. } => {}
                    other => panic!("{other:?}"),
                }
            }
            assert_eq!(app.game, before);
            actual_awards += 1;
        }
    }
    assert_eq!(actual_awards, 16);
    assert!(selected_cells > 0);
}

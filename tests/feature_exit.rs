mod support;
use wanted_round::{
    app::{
        AUTO_INFINITE, AUTO_ROUND_DELAY_MS, App, Screen, autoplay_result_dialog_ms,
        autoplay_result_ms,
    },
    asset_view::{self, Status},
    feature_result::{SCENE_FADE_MS, Transition},
    game::{Mode, Phase},
    outcome_random::Words,
    render::{Canvas, HUD_RECT, NoReelEffects, PIXELS, W},
};

#[test]
fn original_callback_and_opacity_observations_match_the_runtime_transition() {
    let source = include_str!("fixtures/feature_exit/expected.tsv");
    let mut samples = 0;
    for row in source.lines().skip(1) {
        let f: Vec<_> = row.split('\t').collect();
        let time: u32 = f[0].parse().unwrap();
        if f[1] == "resolved" {
            assert_eq!(time, SCENE_FADE_MS);
        }
        if f[1] == "opacity" {
            let state = if time < 500 {
                Transition::Exiting { since: 0 }
            } else {
                Transition::Restoring { since: 500 }
            };
            let expected: f64 = f[2].parse().unwrap();
            assert!((f64::from(state.opacity_50k(time)) / 50_000. - expected).abs() < 1e-12);
            samples += 1;
        }
    }
    assert_eq!(samples, 9);
}

#[test]
fn manual_continuation_consumes_repeated_presses_then_swaps_without_a_wager() {
    for mode in [Mode::Train, Mode::Duel, Mode::Showdown] {
        for origin in [0, u32::MAX - 400] {
            let mut app = App::new(6);
            app.game.mode = mode;
            app.game.phase = Phase::Summary;
            app.game.since = origin;
            app.game.round_win = 5080;
            app.game.bonus_win = 5000;
            let before = (
                app.game.credits,
                app.game.spins,
                app.game.rng,
                app.game.grid,
            );
            app.large_button(false, origin.wrapping_add(100));
            assert_eq!(app.result_transition, Transition::Idle);
            let accepted = origin.wrapping_add(300);
            app.large_button(false, accepted);
            assert_eq!(
                app.result_transition,
                Transition::Exiting { since: accepted }
            );
            for age in [1, 100, 499] {
                app.large_button(false, accepted.wrapping_add(age));
                app.tick(accepted.wrapping_add(age));
                assert_eq!(app.game.phase, Phase::Summary);
                assert_eq!(
                    (
                        app.game.credits,
                        app.game.spins,
                        app.game.rng,
                        app.game.grid
                    ),
                    before
                );
            }
            let swap = accepted.wrapping_add(500);
            app.tick(swap);
            assert_eq!(
                (app.game.mode, app.game.phase, app.game.last_win),
                (Mode::Base, Phase::Ready, 5080)
            );
            assert_eq!(app.result_transition, Transition::Restoring { since: swap });
            app.tick(swap.wrapping_add(500));
            assert_eq!(app.result_transition, Transition::Idle);
            assert_eq!(
                (
                    app.game.credits,
                    app.game.spins,
                    app.game.rng,
                    app.game.grid
                ),
                before
            );
        }
    }
}

#[test]
fn autoplay_returns_at_the_original_swap_and_may_spin_during_the_independent_restore() {
    for total in [0, 1, 5080] {
        let mut app = App::new(31);
        app.game.mode = Mode::Duel;
        app.game.phase = Phase::Summary;
        app.game.round_win = total;
        app.start_autoplay(AUTO_INFINITE);
        let start = autoplay_result_dialog_ms(total);
        let swap = autoplay_result_ms(total);
        app.tick(start);
        assert_eq!(app.result_transition, Transition::Exiting { since: start });
        app.tick(swap - 1);
        assert_eq!(app.game.phase, Phase::Summary);
        app.tick(swap);
        assert_eq!((app.game.mode, app.game.phase), (Mode::Base, Phase::Ready));
        app.tick(swap + AUTO_ROUND_DELAY_MS);
        assert_eq!(
            (app.game.phase, app.game.spins, app.auto),
            (Phase::Spin, 1, AUTO_INFINITE)
        );
        assert_eq!(app.result_transition, Transition::Restoring { since: swap });
        app.tick(swap + 500);
        assert_eq!(app.result_transition, Transition::Idle);
    }
}

#[test]
fn stopping_an_already_accepted_exit_stops_autoplay_without_trapping_the_scene() {
    let mut app = App::new(31);
    app.game.mode = Mode::Train;
    app.game.phase = Phase::Summary;
    app.start_autoplay(AUTO_INFINITE);
    let start = autoplay_result_dialog_ms(0);
    app.tick(start);
    app.large_button(true, start + 10);
    assert_eq!(app.auto, 0);
    app.tick(start + 500);
    app.tick(start + 1000);
    app.tick(start + 5000);
    assert_eq!(
        (app.game.mode, app.game.phase, app.game.spins, app.auto),
        (Mode::Base, Phase::Ready, 0, 0)
    );
}

struct NoDraws {
    fault: bool,
    draws: u32,
}
impl Words for NoDraws {
    type Error = ();
    fn check_ready(&self) -> Result<(), ()> {
        if self.fault { Err(()) } else { Ok(()) }
    }
    fn next_word(&mut self) -> Result<u32, ()> {
        self.draws += 1;
        Err(())
    }
}
#[test]
fn scene_timers_use_no_outcome_words_and_keep_faults_transactional() {
    let mut app = App::new(71);
    app.game.mode = Mode::Duel;
    app.game.phase = Phase::Summary;
    let persisted = wanted_round::save::encode(&app);
    app.result_transition = Transition::Exiting { since: 300 };
    assert_eq!(wanted_round::save::encode(&app), persisted);
    let mut words = NoDraws {
        fault: true,
        draws: 0,
    };
    assert!(app.tick_with_words(800, &mut words).is_err());
    assert_eq!(
        (app.game.mode, app.game.phase, app.result_transition),
        (
            Mode::Duel,
            Phase::Summary,
            Transition::Exiting { since: 300 }
        )
    );
    words.fault = false;
    app.tick_with_words(800, &mut words).unwrap();
    app.tick_with_words(1300, &mut words).unwrap();
    assert_eq!(words.draws, 0);
}

#[test]
fn full_and_compact_composition_fade_the_scene_but_keep_the_adapted_money_hud() {
    let data = support::resident();
    let mut full: Box<[u16; PIXELS]> = support::frame();
    let mut compact = support::frame();
    for mode in [Mode::Train, Mode::Duel, Mode::Showdown, Mode::Base] {
        let mut app = App::new(71);
        app.game.mode = mode;
        app.game.phase = if mode == Mode::Base {
            Phase::Ready
        } else {
            Phase::Summary
        };
        app.game.round_win = 5080;
        app.result_transition = if mode == Mode::Base {
            Transition::Restoring { since: 1000 }
        } else {
            Transition::Exiting { since: 1000 }
        };
        for age in [0, 125, 250, 499, 500] {
            let now = 1000 + age;
            Canvas {
                pixels: &mut full,
                data: &data,
                sprites: None,
            }
            .draw(&app, now);
            let status = Status::new();
            Canvas {
                pixels: &mut compact,
                data: support::compact(asset_view::scene_background(&app), &status),
                sprites: None,
            }
            .draw(&app, now);
            assert!(status.good());
            assert_eq!(
                full.iter().zip(compact.iter()).position(|(a, b)| a != b),
                None,
                "{mode:?} {age}"
            );
        }
        // Emulate the native external-overlay boundary, then finalize once.
        Canvas {
            pixels: &mut compact,
            data: &data,
            sprites: None,
        }
        .draw_raw_with_effects(&app, 1250, &mut NoReelEffects);
        let hud_before = compact[(HUD_RECT.1 as usize) * W + HUD_RECT.0 as usize];
        compact[233 * W + 233] = 0xffff;
        Canvas {
            pixels: &mut compact,
            data: &data,
            sprites: None,
        }
        .finish_scene_transition(&app, 1250, || {});
        let factor = app.result_transition.opacity_50k(1250);
        let expected = (((31 * factor / 50_000) << 11)
            | ((63 * factor / 50_000) << 5)
            | (31 * factor / 50_000)) as u16;
        assert_eq!(compact[233 * W + 233], expected);
        assert_eq!(
            compact[(HUD_RECT.1 as usize) * W + HUD_RECT.0 as usize],
            hud_before
        );
    }
    let mut menu = App::new(1);
    menu.screen = Screen::MainMenu;
    menu.result_transition = Transition::Exiting { since: 0 };
    Canvas {
        pixels: &mut compact,
        data: &data,
        sprites: None,
    }
    .draw(&menu, 500);
    menu.result_transition = Transition::Idle;
    Canvas {
        pixels: &mut full,
        data: &data,
        sprites: None,
    }
    .draw(&menu, 500);
    assert_eq!(
        full.iter().zip(compact.iter()).position(|(a, b)| a != b),
        None
    );
}

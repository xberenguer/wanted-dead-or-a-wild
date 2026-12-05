use wanted_round::{
    app::{
        AUTO_CHOICES, AUTO_DIALOG_WAIT_MS, AUTO_INFINITE, AUTO_ROUND_DELAY_MS, App, Screen,
        autoplay_presentation_ms,
    },
    game::{BLANK, Mode, Phase, TRAIN},
    save,
};

#[test]
fn hold_and_default_menu_start_infinite_and_clear_legacy_limits() {
    assert_eq!(AUTO_CHOICES, [AUTO_INFINITE, 10, 25, 50, 100, 250]);
    for from_menu in [false, true] {
        let mut app = App::new(72);
        assert_eq!(app.auto_choice, 0);
        assert_eq!((app.loss_choice, app.win_choice), (0, 0));
        app.loss_choice = 1; // Old50× default or an earlier finite session.
        app.win_choice = 4;
        app.game.round_win = 1_000_000;
        app.game.history_at = 20;
        if from_menu {
            app.screen = Screen::Menu;
            app.selected = 5;
        }
        app.large_button(!from_menu, 0);
        assert_eq!(app.auto, AUTO_INFINITE);
        assert_eq!((app.loss_choice, app.win_choice), (0, 0));
        app.tick(AUTO_ROUND_DELAY_MS);
        assert_eq!(app.game.phase, Phase::Spin);
        assert_eq!(app.auto, AUTO_INFINITE);
    }
}

#[test]
fn infinite_run_passes_every_finite_count_and_old_default_loss_boundary() {
    let mut app = App::new(99);
    app.large_button(true, 0);
    let credits = app.game.credits;
    let bet = app.game.bet() as u64;
    let mut now = 0;
    for round in 1..=300 {
        now += AUTO_ROUND_DELAY_MS;
        app.tick(now);
        assert_eq!(app.game.phase, Phase::Spin);
        app.game.grid = [[BLANK; 5]; 5]; // Deterministic losing result, no feature.
        now += app.game.spin_duration_ms();
        app.tick(now);
        assert_eq!(app.game.phase, Phase::Award);
        now += 650;
        app.tick(now);
        assert_eq!(app.game.phase, Phase::Ready);
        assert_eq!(app.auto, AUTO_INFINITE);
        assert_eq!(app.game.spins, round);
        assert_eq!(app.game.credits, credits - round as u64 * bet);
        while app.game.take_cue().is_some() {}
    }
    app.large_button(true, now);
    assert_eq!(app.auto, 0);
    app.tick(now + 10_000);
    assert_eq!(app.game.spins, 300);
}

#[test]
fn insufficient_balance_stops_infinite_without_extra_debit() {
    let mut app = App::new(62);
    app.game.credits = app.game.bet() as u64;
    app.large_button(true, 0);
    app.tick(AUTO_ROUND_DELAY_MS);
    let mut now = AUTO_ROUND_DELAY_MS + app.game.spin_duration_ms();
    app.game.grid = [[BLANK; 5]; 5];
    app.tick(now);
    now += 650;
    app.tick(now);
    app.tick(now + AUTO_ROUND_DELAY_MS);
    assert_eq!(app.auto, 0);
    assert!(!app.auto_finishing_round);
    assert_eq!(app.game.credits, 0);
    assert_eq!(app.game.spins, 1);
    assert_eq!(app.game.phase, Phase::Ready);
    assert_eq!(app.message, "LOW BALANCE");
}

#[test]
fn autoplay_keeps_presentation_gates_without_the_25_second_idle_click_wait() {
    assert_eq!(AUTO_DIALOG_WAIT_MS, 0);
    for (mode, wait) in [
        (Mode::Train, 6_250),
        (Mode::Duel, 1_500),
        (Mode::Collect, 1_500),
        (Mode::Showdown, 3_300),
    ] {
        assert_eq!(autoplay_presentation_ms(mode, Phase::Intro), Some(wait));
        for turbo in [false, true] {
            let mut app = App::new(92);
            app.game.mode = mode;
            app.game.phase = Phase::Intro;
            app.game.remaining = 3;
            app.game.turbo = turbo;
            app.start_autoplay(AUTO_INFINITE);
            app.tick(wait - 1);
            assert_eq!(app.game.phase, Phase::Intro);
            app.tick(wait);
            assert_eq!(app.game.phase, Phase::Ready);
            assert_eq!(app.auto, AUTO_INFINITE);
            assert_eq!(app.game.remaining, 3);
        }
    }
    let mut app = App::new(30);
    app.game.mode = Mode::Train;
    app.game.phase = Phase::Summary;
    app.game.round_win = 100;
    app.start_autoplay(AUTO_INFINITE);
    let wait = autoplay_presentation_ms(Mode::Train, Phase::Summary).unwrap();
    assert_eq!(wait, 3_250);
    app.tick(wait - 1);
    assert_eq!(app.game.phase, Phase::Summary);
    app.tick(wait);
    assert_eq!((app.game.mode, app.game.phase), (Mode::Base, Phase::Ready));
    app.tick(wait + AUTO_ROUND_DELAY_MS);
    assert_eq!(app.game.phase, Phase::Spin);
}

#[test]
fn every_complete_bonus_returns_to_infinite_base_play_without_a_button_press() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut app = App::new(49);
        assert!(app.game.buy(mode, 0));
        let credits = app.game.credits;
        app.start_autoplay(AUTO_INFINITE);
        let mut returned = false;
        for now in (0..200_000).step_by(50) {
            if app.game.phase == Phase::Spin {
                // No pickup resets or wins: each reference feature reaches
                // its natural final spin, including collection→showdown.
                app.game.grid = [[BLANK; 5]; 5];
            }
            app.tick(now);
            while app.game.take_cue().is_some() {}
            if app.game.mode == Mode::Base {
                assert_eq!(app.game.phase, Phase::Ready);
                assert_eq!(app.game.credits, credits);
                assert_eq!(app.auto, AUTO_INFINITE);
                app.tick(now + AUTO_ROUND_DELAY_MS);
                assert_eq!(app.game.phase, Phase::Spin);
                assert_eq!(app.game.spins, 1);
                returned = true;
                break;
            }
        }
        assert!(returned, "autoplay stalled inside {mode:?}");
    }
}

#[test]
fn the_last_finite_round_still_completes_its_triggered_bonus_then_stops() {
    let mut app = App::new(49);
    app.start_autoplay(1);
    let mut now = AUTO_ROUND_DELAY_MS;
    app.tick(now);
    assert_eq!(app.auto, 0);
    assert!(app.auto_finishing_round);
    app.game.grid = [[BLANK; 5]; 5];
    app.game.grid[0][..3].fill(TRAIN);
    now += app.game.spin_duration_ms();
    app.tick(now);
    now += 650;
    app.tick(now);
    assert_eq!((app.game.mode, app.game.phase), (Mode::Train, Phase::Intro));
    now += autoplay_presentation_ms(Mode::Train, Phase::Intro).unwrap();
    app.tick(now);
    assert_eq!(app.game.phase, Phase::Ready);
    // Advance to the final feature-spin boundary, avoiding a duplicate
    // simulation of all ten spins already covered by the complete-bonus test.
    app.game.remaining = 1;
    now += 501;
    app.tick(now);
    app.game.grid = [[BLANK; 5]; 5];
    now += app.game.spin_duration_ms();
    app.tick(now);
    now += 650;
    app.tick(now);
    assert_eq!(app.game.phase, Phase::Summary);
    now += autoplay_presentation_ms(Mode::Train, Phase::Summary).unwrap();
    app.tick(now);
    app.tick(now + AUTO_ROUND_DELAY_MS);
    assert_eq!((app.game.mode, app.game.phase), (Mode::Base, Phase::Ready));
    assert_eq!(app.game.spins, 1);
    assert_eq!(app.auto, 0);
    assert!(!app.auto_finishing_round);
}

#[test]
fn manual_stop_and_volume_menu_remain_available_during_a_feature_pause() {
    for use_menu in [false, true] {
        let mut app = App::new(87);
        app.volume = 2;
        app.game.buy(Mode::Train, 0);
        app.large_button(true, 0);
        if use_menu {
            app.small_button(true, 100);
            assert_eq!(app.screen, Screen::MainMenu);
            assert_eq!(app.selected, 0);
            for _ in 0..3 { app.small_button(false, 100); }
            app.large_button(false, 100);
            app.large_button(false, 101);
            assert_eq!(app.screen, Screen::Volume);
            assert_eq!(app.volume, 2);
            app.small_button(false, 102);
            assert_eq!(app.volume, 1);
            app.small_button(true, 103);
            app.small_button(true, 104);
            app.small_button(true, 104);
            assert_eq!(app.screen, Screen::Game);
        } else {
            app.large_button(true, 100);
        }
        assert_eq!(app.auto, 0);
        app.tick(100_000);
        assert_eq!(app.game.phase, Phase::Intro);
        assert_eq!(app.game.spins, 0);
    }
}

#[test]
fn ready_uses_source_150ms_and_bet_edits_keep_the_ui_500ms_gate() {
    let mut app = App::new(31);
    app.start_autoplay(AUTO_INFINITE);
    app.tick(149);
    assert_eq!(app.game.phase, Phase::Ready);
    app.tick(150);
    assert_eq!(app.game.phase, Phase::Spin);
    let mut app = App::new(32);
    app.screen = Screen::Menu;
    app.selected = 1;
    app.large_button(false, 100);
    app.selected = 5;
    app.large_button(false, 100);
    app.tick(599);
    assert_eq!(app.game.phase, Phase::Ready);
    app.tick(600);
    assert_eq!(app.game.phase, Phase::Spin);
}

#[test]
fn save_choices_are_compatible_and_never_restart_active_autoplay_on_boot() {
    let mut app = App::new(13);
    app.volume = 2;
    app.auto_choice = 4;
    app.start_autoplay(AUTO_INFINITE);
    app.loss_choice = 2;
    app.win_choice = 3;
    let mut record = save::encode(&app);
    let restored = save::decode(&record, 90_000).unwrap();
    assert_eq!(restored.auto, 0);
    assert!(!restored.auto_finishing_round);
    assert_eq!(
        (
            restored.auto_choice,
            restored.loss_choice,
            restored.win_choice
        ),
        (4, 2, 3)
    );
    assert_eq!(restored.game.credits, app.game.credits);
    assert_eq!(restored.volume, 2);
    // Old512-byte WANTSV01 has no AUTOPL01; its grid, money, sound and motion
    // remain intact and the new menu defaults to Infinite with limits off.
    record[408..419].fill(0);
    let crc = save::crc(&record[..save::SIZE - 4]);
    record[save::SIZE - 4..].copy_from_slice(&crc.to_le_bytes());
    let mut legacy = save::decode(&record, 90_000).unwrap();
    assert_eq!(
        (
            legacy.auto,
            legacy.auto_choice,
            legacy.loss_choice,
            legacy.win_choice
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(legacy.volume, 2);
    assert_eq!(legacy.game.credits, app.game.credits);
    legacy.loss_choice = 1;
    legacy.win_choice = 4;
    legacy.large_button(true, 90_000);
    assert_eq!(legacy.auto, AUTO_INFINITE);
    assert_eq!((legacy.loss_choice, legacy.win_choice), (0, 0));
}

fn drain_cues(app: &mut App) {
    while app.game.take_cue().is_some() {}
}

#[test]
fn natural_base_triggers_finish_all_ten_free_spins_then_continue_forever() {
    // Frozen seeds use the balanced local model and actual landed grids.
    // Neither scatter triggers nor bonus results are injected in this test.
    for (mode, seed) in [(Mode::Train, 1267), (Mode::Duel, 5587)] {
        let mut app = App::new(seed);
        let opening_credits = app.game.credits;
        let bet = app.game.bet() as u64;
        app.large_button(true, 0);
        let (mut free_spins, mut intro_at, mut summary_at) = (0, None, None);
        let mut returned = None;
        for now in (0..1_000_000u32).step_by(50) {
            let before = (app.game.mode, app.game.phase);
            app.tick(now);
            drain_cues(&mut app);
            assert_eq!(app.auto, AUTO_INFINITE);
            if app.game.spins > 0 {
                assert_eq!(app.game.spins, 1, "extra paid spin before bonus exit");
                assert_eq!(app.game.credits, opening_credits - bet + app.game.round_win);
            }
            if app.game.mode == mode {
                if app.game.phase == Phase::Intro {
                    let entered = *intro_at.get_or_insert(app.game.since);
                    assert!(
                        now.wrapping_sub(entered)
                            < autoplay_presentation_ms(mode, Phase::Intro).unwrap()
                    );
                }
                if app.game.phase == Phase::Spin && before != (mode, Phase::Spin) {
                    free_spins += 1;
                }
                if app.game.phase == Phase::Summary {
                    let entered = *summary_at.get_or_insert(app.game.since);
                    assert!(now.wrapping_sub(entered) < 3_250);
                }
            }
            if before == (mode, Phase::Intro) && app.game.phase == Phase::Ready {
                let age = now.wrapping_sub(intro_at.unwrap());
                assert!(age >= autoplay_presentation_ms(mode, Phase::Intro).unwrap());
                assert!(age < autoplay_presentation_ms(mode, Phase::Intro).unwrap() + 50);
            }
            if summary_at.is_some() && app.game.mode == Mode::Base {
                assert_eq!(app.game.phase, Phase::Ready);
                assert!(now.wrapping_sub(summary_at.unwrap()) < 3_300);
                returned = Some(now);
                break;
            }
        }
        let now = returned.expect("natural bonus failed to return to Base");
        assert!(intro_at.is_some());
        assert_eq!(free_spins, 10, "{mode:?} did not play its ten free spins");
        assert_eq!(app.game.history_at, 1);
        assert_eq!(app.game.history[0], app.game.round_win);
        let credits = app.game.credits;
        app.tick(now + AUTO_ROUND_DELAY_MS - 1);
        assert_eq!(app.game.spins, 1);
        app.tick(now + AUTO_ROUND_DELAY_MS);
        assert_eq!((app.game.mode, app.game.phase), (Mode::Base, Phase::Spin));
        assert_eq!(app.game.spins, 2);
        assert_eq!(app.game.credits, credits - bet);
        assert_eq!(app.auto, AUTO_INFINITE);
    }
}

#[test]
fn bought_free_spins_continue_without_funds_and_only_stop_at_next_paid_round() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut app = App::new(49);
        app.game.credits = app.game.bet() as u64 * mode.price() as u64;
        assert!(app.game.buy(mode, 0));
        assert_eq!(app.game.credits, 0);
        app.large_button(true, 0);
        let mut returned = None;
        for now in (0..200_000u32).step_by(50) {
            if app.game.phase == Phase::Spin {
                // A no-payout boundary isolates funding admission: owed free
                // spins must never require a second stake or buy debit.
                app.game.grid = [[BLANK; 5]; 5];
            }
            app.tick(now);
            drain_cues(&mut app);
            assert_eq!(app.game.credits, 0);
            assert_eq!(app.auto, AUTO_INFINITE);
            assert_eq!(app.game.spins, 0);
            if app.game.mode == Mode::Base {
                returned = Some(now);
                break;
            }
        }
        let now = returned.expect("unfunded bonus stalled before returning to Base");
        assert_eq!(app.game.phase, Phase::Ready);
        assert_eq!(app.game.history_at, 1);
        app.tick(now + AUTO_ROUND_DELAY_MS);
        assert_eq!((app.auto, app.auto_finishing_round), (0, false));
        assert_eq!(app.game.phase, Phase::Ready);
        assert_eq!(app.game.credits, 0);
        assert_eq!(app.game.spins, 0);
        assert_eq!(app.message, "LOW BALANCE");
    }
}

fn actual_app_at_phase(phase: Phase, feature: bool) -> (App, u32) {
    let mut app = App::new(if phase == Phase::Duel { 2 } else { 1 });
    if feature {
        assert!(app.game.buy(Mode::Train, 0));
    }
    app.start_autoplay(AUTO_INFINITE);
    for now in (0..500_000u32).step_by(50) {
        if app.game.phase == phase {
            return (app, now);
        }
        app.tick(now);
        drain_cues(&mut app);
    }
    panic!("failed to reach actual {phase:?} feature={feature}")
}

#[test]
fn manual_hold_or_menu_stop_remains_effective_in_every_actual_phase() {
    for (phase, feature) in [
        (Phase::Ready, false),
        (Phase::Intro, true),
        (Phase::Ready, true),
        (Phase::Spin, false),
        (Phase::Duel, false),
        (Phase::Award, false),
        (Phase::Summary, true),
    ] {
        for use_menu in [false, true] {
            let (mut app, now) = actual_app_at_phase(phase, feature);
            let spins = app.game.spins;
            if use_menu {
                app.small_button(false, now);
                assert_eq!(app.screen, Screen::MainMenu);
                app.small_button(true, now + 1);
                assert_eq!(app.screen, Screen::Game);
            } else {
                app.large_button(true, now);
            }
            assert_eq!((app.auto, app.auto_finishing_round), (0, false));
            for age in (50..100_000u32).step_by(50) {
                app.tick(now.wrapping_add(age));
                drain_cues(&mut app);
                assert_eq!((app.auto, app.auto_finishing_round), (0, false));
                assert_eq!(
                    app.game.spins, spins,
                    "manual stop placed another paid spin"
                );
            }
            if matches!(phase, Phase::Intro | Phase::Summary) {
                assert_eq!(
                    app.game.phase, phase,
                    "stopped continuation screen dismissed itself"
                );
            }
        }
    }
}

#[test]
fn saved_infinite_preference_can_resume_auto_through_the_saved_bonus() {
    let mut app = App::new(49);
    app.volume = 1;
    assert!(app.game.buy(Mode::Duel, 0));
    app.start_autoplay(AUTO_INFINITE);
    let bytes = save::encode(&app);
    let mut restored = save::decode(&bytes, 90_000).unwrap();
    assert_eq!(restored.auto_choice, 0);
    assert_eq!(restored.auto, 0); // A reboot still requires a deliberate restart.
    assert_eq!(restored.volume, 1);
    let credits = restored.game.credits;
    restored.large_button(true, 90_000);
    assert_eq!(restored.auto, AUTO_INFINITE);
    restored.tick(90_000 + 1_499);
    assert_eq!(restored.game.phase, Phase::Intro);
    restored.tick(90_000 + 1_500);
    assert_eq!(restored.game.phase, Phase::Ready);
    assert_eq!(restored.game.credits, credits);
    assert_eq!(restored.volume, 1);
}

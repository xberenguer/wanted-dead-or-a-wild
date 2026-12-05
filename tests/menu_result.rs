use wanted_round::{
    app::{App, Screen, MAIN_MENU, SETTINGS_ITEMS},
    feature_result,
    game::{Mode, Phase},
    render::{Canvas, PIXELS},
};
fn settings(a: &mut App) {
    for _ in 0..3 {
        a.small_button(false, 0)
    }
    a.large_button(false, 0);
    assert_eq!((a.screen, a.selected), (Screen::Menu, 11));
}
#[test]
fn every_new_menu_opening_starts_at_the_first_of_four_named_entries() {
    assert_eq!(
        MAIN_MENU,
        [
            "THE GREAT TRAIN ROBBERY",
            "DUEL AT DAWN",
            "DEAD MAN'S HAND",
            "SETTINGS"
        ]
    );
    for screen in [Screen::Game, Screen::Splash, Screen::Startup] {
        for hold in [false, true] {
            if screen != Screen::Game && !hold {
                continue;
            }
            let mut a = App::new(1);
            a.screen = screen;
            a.selected = 14;
            a.auto = 50;
            let saved = wanted_round::save::encode(&a);
            a.small_button(hold, 0);
            assert_eq!((a.screen, a.selected, a.auto), (Screen::MainMenu, 0, 0));
            for _ in 0..4 {
                a.small_button(false, 1)
            }
            assert_eq!(a.selected, 0);
            a.small_button(true, 2);
            assert_eq!(a.screen, Screen::Game);
            a.small_button(true, 3);
            assert_eq!((a.screen, a.selected), (Screen::MainMenu, 0));
            assert_eq!(wanted_round::save::encode(&a), saved);
        }
    }
}
#[test]
fn all_three_launcher_cards_select_the_correct_feature_without_charging() {
    for (i, m) in [Mode::Train, Mode::Duel, Mode::Collect]
        .into_iter()
        .enumerate()
    {
        let mut a = App::new(2);
        let balance = a.game.credits;
        a.small_button(true, 0);
        for _ in 0..i {
            a.small_button(false, 1)
        }
        a.large_button(false, 2);
        assert_eq!((a.screen, a.confirm), (Screen::Confirm, m));
        assert_eq!(a.game.credits, balance);
        assert!(!a.buy_armed);
        a.small_button(true, 3);
        assert_eq!((a.screen, a.selected), (Screen::MainMenu, i));
        a.small_button(true, 4);
        a.small_button(true, 5);
        assert_eq!(a.selected, 0);
    }
}
#[test]
fn settings_cycle_only_settings_volume_is_first_and_back_preserves_context() {
    let mut a = App::new(3);
    a.small_button(true, 0);
    settings(&mut a);
    let before = wanted_round::save::encode(&a);
    for &item in SETTINGS_ITEMS.iter() {
        assert_eq!(a.selected, item);
        assert!(!(2..=4).contains(&item));
        a.small_button(false, 0)
    }
    assert_eq!(a.selected, 11);
    a.large_button(false, 1);
    assert_eq!(a.screen, Screen::Volume);
    a.small_button(false, 2);
    assert_eq!(a.volume, 9);
    a.large_button(false, 3);
    assert_eq!(a.volume, 10);
    a.small_button(true, 4);
    assert_eq!((a.screen, a.selected), (Screen::Menu, 11));
    a.small_button(true, 5);
    assert_eq!((a.screen, a.selected), (Screen::MainMenu, 3));
    a.small_button(true, 6);
    assert_eq!(a.screen, Screen::Game);
    assert_eq!(wanted_round::save::encode(&a), before);
}
#[test]
fn complete_real_generated_features_report_their_actual_spin_starts() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut a = App::new(981);
        a.game.credits = 1_000_000;
        assert!(a.game.buy(mode, 0));
        a.large_button(true, 0);
        let mut observed = 0;
        let mut reached = false;
        for now in (25..1_000_000).step_by(25) {
            let before = (a.game.mode, a.game.phase);
            a.tick(now);
            if before.0 != Mode::Base && before.1 == Phase::Ready && a.game.phase == Phase::Spin {
                observed += 1
            }
            if a.game.phase == Phase::Summary {
                assert_eq!(a.feature_rounds, observed);
                assert!(observed > 0);
                reached = true;
                break;
            }
        }
        assert!(reached, "{mode:?}");
    }
}
#[test]
fn result_countup_reaches_the_exact_complete_round_total_without_overflow() {
    for total in [0, 1, 125_000_000, u64::MAX] {
        assert_eq!(feature_result::displayed_total(total, 0), 0);
        assert_eq!(feature_result::displayed_total(total, 250), 0);
        assert_eq!(feature_result::displayed_total(total, 1250), total / 2);
        assert_eq!(feature_result::displayed_total(total, 2250), total);
        assert_eq!(feature_result::displayed_total(total, u32::MAX), total);
    }
}
#[test]
fn partial_countup_restoration_matches_a_whole_frame_and_never_changes_the_ledger() {
    let data = include_bytes!("../assets/wanted-assets.bin");
    for mode in [Mode::Train, Mode::Duel, Mode::Showdown] {
        let mut a = App::new(7);
        a.game.mode = mode;
        a.game.phase = Phase::Summary;
        a.game.round_win = 123456789;
        a.game.bonus_win = 900;
        a.feature_rounds = 27;
        let saved = wanted_round::save::encode(&a);
        let mut full: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
        let mut partial = full.clone();
        Canvas {
            pixels: &mut partial,
            data,
            sprites: None,
        }
        .draw(&a, 0);
        let mut stable = false;
        for now in [100, 250, 500, 750, 1250, 2250, 3000] {
            Canvas {
                pixels: &mut full,
                data,
                sprites: None,
            }
            .draw(&a, now);
            Canvas {
                pixels: &mut partial,
                data,
                sprites: None,
            }
            .draw_feature_result(&a, now, feature_result::numbers_only(now, stable), || {});
            stable = now >= feature_result::ENTRY_COMPLETE_MS;
            assert_eq!(full, partial, "{mode:?} {now}");
            assert_eq!(wanted_round::save::encode(&a), saved);
        }
    }
}

use wanted_round::{
    app::{AUTO_INFINITE, App, MENU, Screen},
    credits,
    game::{Mode, Phase},
    render::{Canvas, PIXELS, W, rgb},
    save,
};
fn encoded_except_balance(app: &App) -> [u8; save::SIZE] {
    let mut record = save::encode(app); // WANTSV01: grid25 + five8-byte fields precede balance.
    record[8 + 25 + 5 * 8..8 + 25 + 6 * 8].fill(0);
    record[save::SIZE - 4..].fill(0);
    record
}
fn focus_insert(app: &mut App) {
    for _ in 0..11 {
        if app.credit_editor.focus() == credits::INSERT {
            return;
        }
        app.small_button(false, 0);
    }
    panic!("focus did not reach Insert")
}
#[test]
fn fresh_boot_resets_every_game_phase_while_retaining_only_preferences() {
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        for phase in [
            Phase::Ready,
            Phase::Spin,
            Phase::Duel,
            Phase::Award,
            Phase::Intro,
            Phase::Summary,
        ] {
            let mut saved = App::new(88);
            saved.game.mode = mode;
            saved.game.phase = phase;
            saved.game.pending = Mode::Train;
            saved.game.credits = 7654321;
            saved.game.last_win = 700;
            saved.game.round_win = 1300;
            saved.game.bonus_win = 600;
            saved.game.remaining = 8;
            saved.game.sticky = 0x1ffffff;
            saved.game.collected = 25;
            saved.game.multiplier = 51;
            saved.game.spins = 42;
            saved.game.history = [111; 12];
            saved.game.history_at = 42;
            saved.game.max_win = true;
            saved.game.bet_index = 14;
            saved.game.turbo = true;
            saved.sound = false;
            saved.music = false;
            saved.volume = 1;
            saved.brightness = 80;
            saved.auto_choice = 4;
            saved.loss_choice = 2;
            saved.win_choice = 3;
            saved.start_autoplay(AUTO_INFINITE); // explicit active state must not leak across boot.
            let fresh = App::fresh_boot(12345, Some(&saved));
            assert_eq!(fresh.screen, Screen::Splash);
            assert_eq!(
                (fresh.game.mode, fresh.game.phase),
                (Mode::Base, Phase::Ready)
            );
            assert_eq!(fresh.game.credits, 0);
            assert_eq!((fresh.auto, fresh.auto_finishing_round), (0, false));
            assert_eq!(
                (fresh.sound, fresh.music, fresh.volume, fresh.brightness),
                (false, false, 1, 80)
            );
            let mut expected = App::new(12345);
            expected.game.credits = 0;
            expected.game.bet_index = 14;
            expected.game.turbo = true;
            expected.sound = false;
            expected.music = false;
            expected.volume = 1;
            expected.brightness = 80;
            expected.auto_choice = saved.auto_choice;
            expected.loss_choice = saved.loss_choice;
            expected.win_choice = saved.win_choice;
            assert_eq!(
                save::encode(&fresh),
                save::encode(&expected),
                "unexpected old game data retained for {mode:?}/{phase:?}"
            );
            assert_eq!(saved.game.credits, 7654321);
        }
    }
    assert_eq!(
        App::new(1).game.credits,
        500000,
        "legacy fixtures retain their constructor behavior"
    );
    let fresh = App::fresh_boot(1, None);
    assert_eq!((fresh.volume, fresh.music), (10, true));
    assert_eq!(fresh.game.credits, 0);
}
#[test]
fn genuine_saved_preferences_survive_fresh_boot_but_an_owed_feature_does_not() {
    let mut app = App::new(89);
    app.sound = true;
    app.music = false;
    app.volume = 1;
    assert!(app.game.buy(Mode::Duel, 0));
    app.start_autoplay(AUTO_INFINITE);
    let record = save::encode(&app);
    let decoded = save::decode(&record, 9000).unwrap();
    assert_eq!(
        (decoded.game.mode, decoded.game.phase),
        (Mode::Duel, Phase::Intro)
    );
    let fresh = App::fresh_boot(90, Some(&decoded));
    assert_eq!(
        (fresh.game.mode, fresh.game.phase, fresh.game.credits),
        (Mode::Base, Phase::Ready, 0)
    );
    assert_eq!((fresh.volume, fresh.sound, fresh.music), (1, true, false));
    assert_eq!(fresh.game.spins, 0);
    assert_eq!(fresh.game.history_at, 0);
    assert_eq!(fresh.game.history, [0; 12]);
    assert_eq!(fresh.screen, Screen::Splash);
}
#[test]
fn credit_first_press_edits_and_cancellation_returns_to_the_unfunded_game() {
    let mut app = App::fresh_boot(1, None);
    app.screen = Screen::Game;
    assert!(app.open_credits(0));
    let before = save::encode(&app);
    app.large_button(false, 0);
    assert_eq!(app.screen, Screen::Credits);
    assert_eq!(
        (app.credit_editor.amount_minor(), app.credit_editor.focus()),
        (100000, 3)
    );
    assert_eq!(save::encode(&app), before);
    app.large_button(false, 10);
    assert_eq!(app.credit_editor.amount_minor(), 200000);
    assert_eq!(save::encode(&app), before);
    app.small_button(true, 800);
    assert_eq!(app.screen, Screen::Game);
    assert_eq!(app.credit_editor.amount_minor(), 0);
    assert_eq!(save::encode(&app), before);
    app.screen = Screen::Game;
    app.large_button(false, 900);
    assert_eq!(app.screen, Screen::Credits);
    assert_eq!(app.credit_editor.amount_minor(), 0);
    app.small_button(true, 1700);
    assert_eq!(app.screen, Screen::Game);
    assert_eq!(save::encode(&app), before);
}
#[test]
fn menu_can_add_to_funded_balance_and_keeps_all_other_saved_state_identical() {
    let mut app = App::new(2);
    app.volume = 1;
    app.music = false;
    app.start_autoplay(AUTO_INFINITE);
    app.small_button(false, 0);
    for _ in 0..3 { app.small_button(false, 0); }
    app.large_button(false, 0);
    app.selected = MENU.len() - 1;
    assert_eq!(MENU[app.selected], "INSERT CREDITS");
    let before = encoded_except_balance(&app);
    let credits = app.game.credits;
    app.large_button(false, 1);
    assert_eq!(app.screen, Screen::Credits);
    assert_eq!(app.auto, 0);
    app.large_button(false, 2);
    focus_insert(&mut app);
    app.large_button(false, 3);
    assert_eq!(app.screen, Screen::Game);
    assert_eq!(app.game.credits, credits + 100000);
    assert_eq!(app.game.spins, 0);
    assert_eq!(encoded_except_balance(&app), before);
    assert!(app.game.take_cue().is_none());
    app.tick(100000);
    assert_eq!(app.game.spins, 0);
    assert_eq!(app.game.credits, credits + 100000);
}
#[test]
fn zero_overflow_capacity_and_bonus_admission_fail_without_a_partial_deposit() {
    assert_eq!(credits::added_balance(0, 0), None);
    assert_eq!(
        credits::added_balance(0, credits::MAX_AMOUNT_MINOR + 1),
        None
    );
    assert_eq!(credits::added_balance(u64::MAX, 1), None);
    assert_eq!(
        credits::added_balance(credits::MAX_BALANCE_MINOR - 1, 1),
        Some(credits::MAX_BALANCE_MINOR)
    );
    assert_eq!(credits::added_balance(credits::MAX_BALANCE_MINOR, 1), None);
    let mut app = App::fresh_boot(3, None);
    assert!(app.open_credits(0));
    focus_insert(&mut app);
    app.large_button(false, 1);
    assert_eq!(app.credit_editor.notice(), credits::Notice::AboveZero);
    assert_eq!(app.screen, Screen::Credits);
    assert_eq!(app.game.credits, 0);
    app.large_button(true, 2);
    app.large_button(false, 3);
    assert_eq!(app.credit_editor.amount_minor(), 1);
    app.game.credits = credits::MAX_BALANCE_MINOR;
    let before = save::encode(&app);
    focus_insert(&mut app);
    app.large_button(false, 4);
    assert_eq!(
        app.credit_editor.notice(),
        credits::Notice::AdditionUnavailable
    );
    assert_eq!(save::encode(&app), before);
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut app = App::new(4);
        app.game.buy(mode, 0);
        let before = save::encode(&app);
        assert!(!app.open_credits(1));
        assert_eq!(app.screen, Screen::Game);
        assert_eq!(save::encode(&app), before);
    }
    let mut app = App::new(4);
    app.game.spin(0);
    let before = save::encode(&app);
    assert!(!app.open_credits(1));
    assert_eq!(save::encode(&app), before);
}
#[test]
fn save_format_stays_compatible_and_does_not_persist_draft_or_screen() {
    let mut app = App::new(5);
    let before = save::encode(&app);
    assert!(app.open_credits(0));
    for _ in 0..9 {
        app.large_button(false, 1);
    }
    assert_eq!(save::encode(&app), before);
    let decoded = save::decode(&save::encode(&app), 1000).unwrap();
    assert_eq!(decoded.screen, Screen::Game);
    assert_eq!(decoded.game.credits, 500000);
    assert_eq!(decoded.credit_editor.amount_minor(), 0);
    let again = App::fresh_boot(6, Some(&decoded));
    assert_eq!(again.game.credits, 0);
    assert_eq!(again.screen, Screen::Splash);
}
#[path = "../firmware/src/buttons.rs"]
mod buttons;
fn physical(app: &mut App, buttons: &mut buttons::Buttons, down: [bool; 2], now: u32) {
    for event in buttons.update(down, now).into_iter().flatten() {
        match event {
            buttons::Event::LeftTap => app.large_button(false, now),
            buttons::Event::LeftHold => app.large_button(true, now),
            buttons::Event::RightTap => app.small_button(false, now),
            buttons::Event::RightHold => app.small_button(true, now),
            buttons::Event::Reset => panic!("not a reset test"),
        }
    }
}
fn tap(app: &mut App, buttons: &mut buttons::Buttons, index: usize, at: u32) {
    let mut down = [false; 2];
    down[index] = true;
    for now in [at, at + 24] {
        physical(app, buttons, down, now);
    }
    for now in [at + 100, at + 124] {
        physical(app, buttons, [false; 2], now);
    }
}
#[test]
fn physical_startup_edit_insert_and_release_consume_one_event_each() {
    let mut app = App::fresh_boot(7, None);
    app.screen = Screen::Game;
    assert!(app.open_credits(0));
    let mut buttons = buttons::Buttons::new();
    tap(&mut app, &mut buttons, 0, 0);
    assert_eq!(app.screen, Screen::Credits);
    assert_eq!(app.credit_editor.amount_minor(), 100000);
    assert_eq!(app.game.credits, 0);
    assert_eq!(app.game.spins, 0);
    for n in 0..6 {
        tap(&mut app, &mut buttons, 1, 400 + n * 200);
    }
    assert_eq!(app.credit_editor.focus(), credits::INSERT);
    let rng = app.game.rng;
    tap(&mut app, &mut buttons, 0, 1800);
    assert_eq!(app.screen, Screen::Game);
    assert_eq!(app.game.credits, 100000);
    assert_eq!(app.game.rng, rng);
    assert_eq!(app.game.spins, 0);
    physical(&mut app, &mut buttons, [false; 2], 2000);
    app.tick(2000);
    assert_eq!(app.game.credits, 100000);
    assert_eq!(app.game.spins, 0);
    let bet = app.game.bet() as u64;
    tap(&mut app, &mut buttons, 0, 2200);
    assert_eq!(app.game.phase, Phase::Spin);
    assert_eq!(app.game.credits, 100000 - bet);
    assert_eq!(app.game.spins, 1);
}
#[test]
fn credit_screens_stay_inside_round_canvas_and_poll_without_mutating_state() {
    struct Polls(usize);
    impl wanted_round::render::ReelEffects for Polls {
        fn poll(&mut self) {
            self.0 += 1;
        }
    }
    let data = include_bytes!("../assets/wanted-assets.bin");
    for screen in [Screen::Startup, Screen::Credits] {
        let mut app = App::fresh_boot(8, None);
        app.screen = screen;
        if screen == Screen::Credits { app.large_button(false, 1); }
        let before = save::encode(&app);
        let mut output: Box<[u16; PIXELS]> =
            vec![0xffff; PIXELS].into_boxed_slice().try_into().unwrap();
        let mut polls = Polls(0);
        Canvas {
            pixels: &mut output,
            data,
            sprites: None,
        }
        .draw_with_effects(&app, 1000, &mut polls);
        assert!(polls.0 >= 3);
        assert_eq!(save::encode(&app), before);
        assert_eq!((output[0], output[W - 1], output[PIXELS - 1]), (0, 0, 0));
        let (button_y, button_green) = (330, rgb(248, 249, 250));
        assert_eq!(output[button_y * W + 110], button_green);
        assert!(output.iter().any(|&p| p == rgb(255, 255, 255)));
    }
}

#[test]
fn physical_holds_move_back_or_cancel_and_consume_their_release() {
    let mut app = App::fresh_boot(11, None);
    app.screen = Screen::Game;
    assert!(app.open_credits(0));
    app.large_button(false, 0);
    focus_insert(&mut app);
    let rng = app.game.rng;
    let mut buttons = buttons::Buttons::new();
    for now in [0, 24, 724] {
        physical(&mut app, &mut buttons, [true, false], now);
    }
    assert_eq!(app.credit_editor.focus(), 8);
    assert_eq!(app.credit_editor.amount_minor(), 100000);
    assert_eq!(app.game.credits, 0);
    for now in [1000, 1024] {
        physical(&mut app, &mut buttons, [false; 2], now);
    }
    assert_eq!(app.credit_editor.amount_minor(), 100000);
    assert_eq!(app.game.credits, 0);
    for now in [1100, 1124, 1824] {
        physical(&mut app, &mut buttons, [false, true], now);
    }
    assert_eq!(app.screen, Screen::Game);
    for now in [1900, 1924] {
        physical(&mut app, &mut buttons, [false; 2], now);
    }
    assert_eq!(
        app.screen,
        Screen::Game,
        "hold release must not open Menu"
    );
    assert_eq!(app.game.credits, 0);
    assert_eq!(app.game.rng, rng);
}

#[test]
fn fresh_startup_settings_preserve_the_users_quiet_volume_and_music_choice() {
    let mut saved = App::new(12);
    saved.volume = 1;
    saved.music = false;
    let mut app = App::fresh_boot(13, Some(&saved));
    app.small_button(false, 0);
    app.small_button(true, 0);
    assert_eq!((app.screen, app.selected), (Screen::MainMenu, 0));
    for _ in 0..3 { app.small_button(false, 0); }
    app.large_button(false, 0);
    app.large_button(false, 1);
    assert_eq!(
        (app.screen, app.volume, app.music),
        (Screen::Volume, 1, false)
    );
    app.small_button(true, 800);
    app.small_button(true, 801);
    app.small_button(true, 801);
    assert_eq!(app.screen, Screen::Game);
    app.large_button(false, 802);
    assert_eq!(app.screen, Screen::Credits);
    assert_eq!((app.game.credits, app.volume, app.music), (0, 1, false));
}

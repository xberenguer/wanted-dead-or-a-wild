use wanted_round::{
    app::{App, Screen},
    assets,
    game::Phase,
    render::{Canvas, PIXELS, W, rgb},
    save,
};

#[test]
fn selecting_volume_never_changes_saved_level_or_starts_playback() {
    for level in [0, 2, 3, 10, 100] {
        for hold in [false, true] {
            let mut app = App::new(12);
            app.volume = level;
            app.small_button(true, 0);
            assert_eq!(app.selected, 11);
            app.large_button(hold, 100);
            assert_eq!(app.screen, Screen::Volume);
            assert_eq!(app.volume, level);
            assert_eq!(app.auto, 0);
            assert_eq!(app.game.spins, 0);
            let restored = save::decode(&save::encode(&app), 1000).unwrap();
            assert_eq!(restored.volume, level);
            assert_eq!(restored.screen, Screen::Game);
        }
    }
}

#[test]
fn right_hold_only_returns_to_menu_and_left_hold_only_lowers() {
    let mut app = App::new(34);
    app.volume = 3;
    app.small_button(false, 0);
    app.large_button(false, 10);
    app.large_button(true, 710);
    assert_eq!(app.volume, 2);
    assert_eq!(app.screen, Screen::Volume);
    assert_eq!(app.auto, 0);
    app.small_button(false, 800);
    assert_eq!(app.volume, 3);
    app.small_button(true, 1500);
    assert_eq!(app.volume, 3, "back must not also raise the level");
    assert_eq!(app.screen, Screen::Menu);
    assert_eq!(app.selected, 11);
    assert_eq!(app.auto, 0);
    assert_eq!(app.game.phase, Phase::Ready);
    assert_eq!(app.game.spins, 0);
}

#[test]
fn volume_adjustments_pause_game_state_and_are_persisted_at_one_percent_resolution() {
    let mut app = App::new(33);
    app.game.spin(0);
    let before = app.game.clone();
    app.small_button(true, 10);
    app.large_button(false, 20);
    app.volume = 3;
    app.large_button(false, 30);
    assert_eq!(app.volume, 2);
    app.small_button(false, 40);
    assert_eq!(app.volume, 3);
    assert!(!app.tick(100_000));
    assert_eq!(app.game.phase, before.phase);
    assert_eq!(app.game.grid, before.grid);
    assert_eq!(app.game.rng, before.rng);
    assert_eq!(app.game.credits, before.credits);
    assert_eq!(app.game.since, before.since);
    assert_eq!(
        save::decode(&save::encode(&app), 200_000).unwrap().volume,
        3
    );
}

#[test]
fn volume_percentage_uses_the_full_native_32px_bold_face() {
    let data = include_bytes!("../assets/wanted-assets.bin");
    for level in [0, 3, 10, 100] {
        let mut app = App::new(75);
        app.screen = Screen::Volume;
        app.volume = level;
        let mut output: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
        Canvas {
            pixels: &mut output,
            data,
            sprites: None,
        }
        .draw(&app, 0);
        let mut expected: Box<[u16; PIXELS]> = vec![rgb(38, 38, 38); PIXELS]
            .into_boxed_slice()
            .try_into()
            .unwrap();
        let text = format!("{level}%");
        let x = (W as i32 - Canvas::text_width(&text, assets::SETTING_VALUE)) / 2;
        Canvas {
            pixels: &mut expected,
            data,
            sprites: None,
        }
        .text(&text, x, 185, assets::SETTING_VALUE, rgb(250, 250, 250));
        for y in 185..235 {
            for x in 130..336 {
                assert_eq!(output[y * W + x], expected[y * W + x]);
            }
        }
    }
}

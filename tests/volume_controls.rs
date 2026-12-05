use wanted_round::{
    app::{App, Screen},
    assets,
    game::Phase,
    render::{Canvas, PIXELS, W, rgb},
    save,
};

// Open the public four-entry launcher, then focus the first Settings row.
fn focus_volume(app: &mut App, now: u32) {
    app.small_button(true, now);
    assert_eq!(app.screen, Screen::MainMenu);
    assert_eq!(app.selected, 0);
    for _ in 0..3 { app.small_button(false, now); }
    app.large_button(false, now);
    assert_eq!(app.screen, Screen::Menu);
    assert_eq!(app.selected, 11);
}

#[test]
fn fresh_boot_defaults_to_ten_and_preserves_every_saved_percentage() {
    assert_eq!(App::fresh_boot(51, None).volume, 10);
    for level in 0..=100 {
        let mut saved = App::new(52);
        saved.volume = level;
        saved.sound = false;
        let boot = App::fresh_boot(53, Some(&saved));
        assert_eq!(boot.volume, level);
        assert!(!boot.sound);
        assert_eq!(boot.game.credits, 0);
    }
}

#[test]
fn selecting_volume_never_changes_saved_level_or_starts_playback() {
    for level in [0, 1, 2, 3, 10, 15, 75, 100] {
        for hold in [false, true] {
            let mut app = App::new(12);
            app.volume = level;
            focus_volume(&mut app, 0);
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
fn small_hold_only_returns_to_menu_and_large_hold_only_raises() {
    let mut app = App::new(34);
    app.volume = 3;
    focus_volume(&mut app, 0);
    app.large_button(false, 10);
    app.large_button(true, 710);
    assert_eq!(app.volume, 4);
    assert_eq!(app.screen, Screen::Volume);
    assert_eq!(app.auto, 0);
    app.small_button(false, 800);
    assert_eq!(app.volume, 3);
    app.small_button(true, 1500);
    assert_eq!(app.volume, 3, "back must not also lower the level");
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
    focus_volume(&mut app, 10);
    app.large_button(false, 20);
    app.volume = 3;
    app.small_button(false, 30);
    assert_eq!(app.volume, 2);
    app.large_button(false, 40);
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

// Pinned Phoenix 6de826e ui.cpp:1994 uses this next/previous-grid policy with
// 5% upper steps. The user explicitly requested 10%, so only that grid changes.
const VOLUME_LEVELS: [u8; 20] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100,
];

#[test]
fn canonical_volume_ladder_round_trips_in_nineteen_clicks_each_way() {
    let mut app = App::new(44);
    app.screen = Screen::Volume;
    app.volume = 0;
    for &expected in &VOLUME_LEVELS[1..] {
        app.large_button(false, 0);
        assert_eq!(app.volume, expected);
    }
    app.large_button(false, 0);
    assert_eq!(app.volume, 100);
    for &expected in VOLUME_LEVELS[..19].iter().rev() {
        app.small_button(false, 0);
        assert_eq!(app.volume, expected);
    }
    app.small_button(false, 0);
    assert_eq!(app.volume, 0);
}

#[test]
fn all_percentages_step_to_the_next_or_previous_grid_without_enabling_audio() {
    for current in 0..=100 {
        for louder in [false, true] {
            for (sound, music) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut app = App::new(45);
                app.screen = Screen::Volume;
                app.volume = current;
                app.sound = sound;
                app.music = music;
                let before = app.game.clone();
                // Independent set-based oracle handles noncanonical saved
                // levels, without reproducing the implementation's rounding.
                let expected = if louder {
                    VOLUME_LEVELS
                        .iter()
                        .copied()
                        .find(|&p| p > current)
                        .unwrap_or(100)
                } else {
                    VOLUME_LEVELS
                        .iter()
                        .rev()
                        .copied()
                        .find(|&p| p < current)
                        .unwrap_or(0)
                };
                if louder {
                    app.large_button(false, 0);
                } else {
                    app.small_button(false, 0);
                }
                assert_eq!(app.volume, expected, "level={current} louder={louder}");
                assert_eq!((app.sound, app.music), (sound, music));
                assert_eq!(app.screen, Screen::Volume);
                assert_eq!(app.auto, 0);
                assert_eq!(app.game.credits, before.credits);
                assert_eq!(app.game.rng, before.rng);
                assert_eq!(app.game.phase, before.phase);
                assert_eq!(app.game.spins, before.spins);
                assert!(app.game.take_cue().is_none());
            }
        }
    }
}

#[test]
fn every_saved_percentage_is_preserved_until_an_adjustment_and_round_trips() {
    for current in 0..=100 {
        let mut app = App::new(46);
        app.volume = current;
        app.sound = false;
        let mut restored = save::decode(&save::encode(&app), 1000).unwrap();
        focus_volume(&mut restored, 1001);
        restored.large_button(false, 1002);
        assert_eq!(restored.screen, Screen::Volume);
        assert_eq!(restored.volume, current);
        restored.small_button(true, 1702);
        assert_eq!(restored.screen, Screen::Menu);
        assert_eq!(restored.volume, current);
        assert!(!restored.sound);
        assert_eq!(
            save::decode(&save::encode(&restored), 2000).unwrap().volume,
            current
        );
    }
    for (current, lower, higher) in [
        (11, 10, 20),
        (15, 10, 20),
        (19, 10, 20),
        (21, 20, 30),
        (75, 70, 80),
        (99, 90, 100),
    ] {
        let mut app = App::new(47);
        app.screen = Screen::Volume;
        app.volume = current;
        app.small_button(false, 0);
        assert_eq!(app.volume, lower);
        app.volume = current;
        app.large_button(false, 0);
        assert_eq!(app.volume, higher);
    }
    assert_eq!(App::new(48).volume, 10, "keep the quiet factory default");
}

#[path = "../firmware/src/buttons.rs"]
mod physical_buttons;

fn physical_update(
    app: &mut App,
    buttons: &mut physical_buttons::Buttons,
    down: [bool; 2],
    now: u32,
) {
    use physical_buttons::Event;
    for event in buttons.update(down, now).into_iter().flatten() {
        match event {
            Event::LeftTap => app.large_button(false, now),
            Event::LeftHold => app.large_button(true, now),
            Event::RightTap => app.small_button(false, now),
            Event::RightHold => app.small_button(true, now),
            Event::Reset => panic!("short volume gestures must not request reset"),
        }
    }
}

#[test]
fn physical_holds_consume_release_without_a_second_volume_step() {
    for index in 0..2 {
        let mut app = App::new(49);
        app.screen = Screen::Volume;
        app.volume = 75;
        let mut buttons = physical_buttons::Buttons::new();
        let mut down = [false; 2];
        down[index] = true;
        for now in [0, 24, 723, 724, 1500] {
            physical_update(&mut app, &mut buttons, down, now);
        }
        let expected = if index == 0 { 80 } else { 75 };
        assert_eq!(app.volume, expected);
        assert_eq!(
            app.screen,
            if index == 0 {
                Screen::Volume
            } else {
                Screen::Menu
            }
        );
        physical_update(&mut app, &mut buttons, [false; 2], 1600);
        physical_update(&mut app, &mut buttons, [false; 2], 1624);
        assert_eq!(app.volume, expected);
        if index == 1 {
            assert_eq!(app.selected, 11, "hold release must not navigate again");
        }
        assert_eq!(app.game.spins, 0);
        assert_eq!(app.auto, 0);
    }
}

#[test]
fn a_short_physical_chord_never_changes_volume_or_leaks_a_release_tap() {
    let mut app = App::new(50);
    app.screen = Screen::Volume;
    app.volume = 75;
    let mut buttons = physical_buttons::Buttons::new();
    for (now, down) in [
        (0, [true; 2]),
        (24, [true; 2]),
        (1000, [true; 2]),
        (1001, [false, true]),
        (1025, [false, true]),
        (1100, [false; 2]),
        (1124, [false; 2]),
    ] {
        physical_update(&mut app, &mut buttons, down, now);
        assert_eq!(app.volume, 75);
        assert_eq!(app.screen, Screen::Volume);
    }
    for (now, down) in [
        (1200, [false, true]),
        (1224, [false, true]),
        (1300, [false; 2]),
        (1324, [false; 2]),
    ] {
        physical_update(&mut app, &mut buttons, down, now);
    }
    assert_eq!(
        app.volume, 70,
        "only the fresh independent small tap should lower volume"
    );
    assert_eq!(app.game.spins, 0);
}

#[test]
fn overview_holds_start_at_full_volume_on_every_boot() {
    for saved_level in 0..=100 {
        let mut saved = App::new(51);
        saved.volume = saved_level;
        saved.sound = false;
        let mut app = App::fresh_boot(53, Some(&saved));
        assert_eq!(app.volume, saved_level);
        let mut buttons = physical_buttons::Buttons::new();
        for (at, expected) in [(0, 100), (1000, 10), (2000, 100)] {
            for now in [at, at + 24, at + 724, at + 875] {
                physical_update(&mut app, &mut buttons, [false, true], now);
            }
            for now in [at + 900, at + 924] {
                physical_update(&mut app, &mut buttons, [false; 2], now);
            }
            assert_eq!((app.screen, app.volume), (Screen::Splash, expected));
            assert!(!app.sound);
            assert_eq!(app.game.take_cue(), None);
            assert_eq!((app.game.credits, app.game.spins), (0, 0));
        }
        let restored = save::decode(&save::encode(&app), 3000).unwrap();
        let mut rebooted = App::fresh_boot(59, Some(&restored));
        rebooted.small_button(true, 724);
        assert_eq!((rebooted.screen, rebooted.volume), (Screen::Splash, 100));
    }
}

#[test]
fn overview_hold_auditions_the_existing_button_tick_at_the_selected_volume() {
    use wanted_round::{audio::Mixer, game::Cue};

    let data = include_bytes!("../assets/wanted-assets.bin");
    let mut app = App::fresh_boot(61, None);
    let mut peaks = [0; 2];
    for (i, (at, expected)) in [(200, 100), (1000, 10)].into_iter().enumerate() {
        app.small_button(true, at);
        assert_eq!(app.volume, expected);
        assert_eq!(app.game.take_cue(), Some(Cue::Button));
        assert_eq!(app.game.take_cue(), None);
        let mut mixer = Mixer::new(data, assets::AUDIO);
        mixer.music_on = false;
        mixer.volume = app.volume;
        mixer.cue(Cue::Button);
        peaks[i] = (0..assets::AUDIO[17].1)
            .map(|_| mixer.next_sample().unsigned_abs())
            .max()
            .unwrap();
    }
    assert!(peaks[1] > 0);
    assert_eq!(peaks[1], peaks[0] / 10);
}

#[test]
fn overview_volume_feedback_is_temporary_and_does_not_follow_either_continue_button() {
    let data = include_bytes!("../assets/wanted-assets.bin");
    let mut pixels: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
    let mut canvas = Canvas {
        pixels: &mut pixels,
        data,
        sprites: None,
    };
    for continue_left in [false, true] {
        let mut app = App::fresh_boot(61, None);
        canvas.draw(&app, 199);
        let before = canvas.pixels.to_vec();
        app.small_button(true, 200);
        assert_eq!(app.message, "VOLUME 100%");
        canvas.draw(&app, 1399);
        assert_eq!(canvas.pixels[391 * W + 143], before[391 * W + 143]);
        assert!(canvas.pixels.iter().zip(&before).any(|(&pixel, &old)| {
            pixel != old && pixel == rgb(242, 233, 199)
        }));
        canvas.draw(&app, 1400);
        assert_eq!(canvas.pixels.as_slice(), before.as_slice());
        app.small_button(true, 1500);
        assert_eq!(app.message, "VOLUME 10%");
        if continue_left {
            app.large_button(false, 1600);
        } else {
            app.small_button(false, 1600);
        }
        assert_eq!((app.screen, app.volume, app.message_until), (Screen::Game, 10, 0));
        app.small_button(true, 1700);
        assert_eq!((app.screen, app.volume), (Screen::MainMenu, 10));
    }
}

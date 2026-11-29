use wanted_round::{
    app::{App, Screen},
    game::{Mode, Phase},
    render::{Canvas, PIXELS, W},
    startup,
};
fn image() -> Box<[u16; PIXELS]> {
    vec![0; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn crc(pixels: &[u16]) -> u32 {
    let mut c = !0u32;
    for &p in pixels {
        for b in p.to_le_bytes() {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = (c >> 1) ^ if c & 1 != 0 { 0xedb88320 } else { 0 };
            }
        }
    }
    !c
}
#[test]
fn original_converted_images_match_independent_python_frame_crcs() {
    let mut p = image();
    let mut polls = 0;
    startup::draw_loader(&mut p, || polls += 1).unwrap();
    assert_eq!(crc(&p[..]), 0x91404699);
    assert!(polls >= 59);
    startup::draw_overview(&mut p, || polls += 1).unwrap();
    assert_eq!(crc(&p[..]), 0xf2b8b268);
    // Startup images must not be admitted as a Duel intro.
    for b in [
        include_bytes!("../assets/startup/loader.bin").as_slice(),
        include_bytes!("../assets/startup/overview.bin").as_slice(),
    ] {
        assert!(wanted_round::feature_intro::Pack::open(b).is_err());
    }
}
#[test]
fn progress_is_absolute_clamped_and_changes_only_the_source_bar_rectangle() {
    let mut p = image();
    startup::draw_loader(&mut p, || {}).unwrap();
    let baseline = p.clone();
    startup::progress(&mut p, 0, 100);
    assert_eq!(p, baseline);
    startup::progress(&mut p, 75, 100);
    startup::progress(&mut p, 25, 100);
    let mut direct = baseline.clone();
    startup::progress(&mut direct, 25, 100);
    assert_eq!(p, direct);
    for y in 0..W {
        for x in 0..W {
            if !(303..316).contains(&y) || !(99..165).contains(&x) {
                assert_eq!(
                    p[y * W + x],
                    baseline[y * W + x],
                    "unexpected bar paint at {x},{y}"
                );
            }
        }
    }
    startup::progress(&mut p, usize::MAX, 100);
    startup::progress(&mut direct, 100, 100);
    assert_eq!(p, direct);
    assert_eq!(p[310 * W + 200], wanted_round::render::rgb(247, 158, 0));
}
#[test]
fn either_continue_tap_reaches_zero_balance_reels_without_any_other_action() {
    for large in [false, true] {
        for hold in [false, true] {
            if !large && hold {
                continue;
            }
            let mut app = App::fresh_boot(313, None);
            assert_eq!(app.screen, Screen::Splash);
            let game = app.game.clone();
            let editor = app.credit_editor.clone();
            if large {
                app.large_button(hold, 100);
            } else {
                app.small_button(hold, 100);
            }
            assert_eq!(app.screen, Screen::Game);
            assert_eq!(app.game, game);
            assert_eq!(app.credit_editor.amount_minor(), editor.amount_minor());
            assert_eq!(app.auto, 0);
            assert_eq!(
                (
                    app.game.credits,
                    app.game.spins,
                    app.game.mode,
                    app.game.phase
                ),
                (0, 0, Mode::Base, Phase::Ready)
            );
            app.large_button(false, 200);
            assert_eq!(app.screen, Screen::Credits);
            assert_eq!(app.credit_editor.amount_minor(), 0);
            app.large_button(false, 300);
            assert_eq!(app.credit_editor.amount_minor(), 100000);
        }
    }
}
#[test]
fn overview_draw_needs_no_bank_and_never_mutates_the_game() {
    let app = App::fresh_boot(19, None);
    let game = app.game.clone();
    let mut p = image();
    Canvas {
        pixels: &mut p,
        data: &[][..],
        sprites: None,
    }
    .draw(&app, 0);
    assert_eq!(app.game, game);
    assert_eq!((app.volume, app.auto, app.game.credits), (10, 0, 0));
    assert_eq!((p[0], p[W - 1], p[PIXELS - 1]), (0, 0, 0));
}

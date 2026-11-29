mod support;
use wanted_round::{
    app::{AUTO_INFINITE, App},
    asset_view::{Status, mode_background},
    game::Mode,
    render::{AUTOPLAY_RECT, Canvas, FREE_SPINS_RECT, PIXELS, W},
    save,
};
fn draw(app: &App, compact: bool) -> Box<[u16; PIXELS]> {
    let mut pixels: Box<[u16; PIXELS]> =
        vec![0x1274; PIXELS].into_boxed_slice().try_into().unwrap();
    if compact {
        Canvas {
            pixels: &mut pixels,
            data: support::compact(mode_background(app.game.mode), &Status::new()),
            sprites: None,
        }
        .draw_hud(app);
    } else {
        Canvas {
            pixels: &mut pixels,
            data: include_bytes!("../assets/wanted-assets.bin").as_slice(),
            sprites: None,
        }
        .draw_hud(app);
    }
    pixels
}
#[test]
fn autoplay_stop_and_finishing_status_follow_the_real_app_without_moving_money_fields() {
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        let mut app = App::new(912);
        app.game.mode = mode;
        let off = draw(&app, false);
        assert_eq!(off, draw(&app, true));
        app.start_autoplay(AUTO_INFINITE);
        let before = save::encode(&app);
        let on = draw(&app, false);
        assert_eq!(before, save::encode(&app));
        assert_eq!(on, draw(&app, true));
        let mut changed = 0;
        for i in 0..PIXELS {
            if off[i] != on[i] {
                changed += 1;
                let x = (i % W) as i32;
                let y = (i / W) as i32;
                let inside = |r: (i32, i32, i32, i32)| {
                    x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3
                };
                assert!(inside(AUTOPLAY_RECT) || (mode == Mode::Base && inside(FREE_SPINS_RECT)));
                assert!((x - 233).pow(2) + (y - 233).pow(2) <= 233 * 233);
            }
        }
        assert!(changed > 0);
        app.auto = 0;
        app.auto_finishing_round = true;
        let finishing = draw(&app, false);
        for y in 432..454 {
            assert_eq!(
                &finishing[y * W + 159..y * W + 183],
                &on[y * W + 159..y * W + 183]
            );
        }
        app.stop_autoplay();
        assert_eq!(off, draw(&app, false));
    }
}
#[test]
fn finite_remaining_count_changes_its_counter_without_looking_switched_off() {
    let mut app = App::new(913);
    app.start_autoplay(25);
    let a = draw(&app, false);
    app.auto = 24;
    let b = draw(&app, false);
    assert_ne!(a, b);
    for y in 432..454 {
        assert_eq!(&a[y * W + 159..y * W + 183], &b[y * W + 159..y * W + 183]);
    }
}

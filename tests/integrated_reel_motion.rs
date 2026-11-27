use wanted_round::{
    app::App,
    game::{self, Mode, Phase},
    render::{Canvas, PIXELS, REEL_EFFECTS_RECT, W},
    save,
};
const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
fn frame() -> Box<[u16; PIXELS]> {
    vec![0; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn reels(app: &App, now: u32) -> Box<[u16; PIXELS]> {
    let mut p = frame();
    Canvas {
        pixels: &mut p,
        data: DATA,
        sprites: None,
    }
    .draw_reels(app, now);
    p
}
#[test]
fn first_start_frame_keeps_the_previous_display_and_lands_all_five_result_rows() {
    for turbo in [false, true] {
        let mut app = App::new(321);
        app.game.turbo = turbo;
        let before = reels(&app, 0);
        let old_grid = app.game.grid;
        assert!(app.game.spin(100));
        assert_eq!(app.game.previous_grid, old_grid);
        app.game.grid = [[10; 5]; 5];
        let first = reels(&app, 100);
        assert_eq!(
            &*before, &*first,
            "first spin frame jumped away from previous grid"
        );
        let rng = app.game.rng;
        let saved = save::encode(&app);
        let finished_at = 100 + app.game.spin_duration_ms();
        let landing = reels(&app, finished_at);
        assert_eq!(app.game.rng, rng);
        assert_eq!(save::encode(&app), saved);
        app.game.phase = Phase::Ready;
        let stationary = reels(&app, finished_at);
        assert_eq!(
            &*landing, &*stationary,
            "final strip indices must match all five result rows exactly"
        );
        // Settled source tiles have a null stencil. The expanded source
        // canvas envelope is restored before every partial repaint, so it
        // includes background pixels as well as tiles extending outside GRID.
        let (left, top, width, height) = REEL_EFFECTS_RECT;
        let right = left + width;
        let bottom = top + height;
        for y in 0..W {
            for x in 0..W {
                if !(left as usize..right as usize).contains(&x)
                    || !(top as usize..bottom as usize).contains(&y)
                {
                    assert_eq!(landing[y * W + x], 0);
                }
            }
        }
    }
}
#[test]
fn engine_waits_for_authored_bounces_before_reveal_and_latches_spin_speed() {
    for turbo in [false, true] {
        let mut g = game::Game::new(4);
        g.turbo = turbo;
        g.spin(0);
        g.grid = [[game::BLANK; 5]; 5];
        let duration = g.spin_duration_ms();
        let cfg = g.spin_motion_config();
        // A settings edit during this spin affects the next spin, not this one.
        g.turbo = !turbo;
        assert_eq!(g.spin_duration_ms(), duration);
        let first_end = cfg.all_started_ms(5) + cfg.bounce_duration_ms;
        g.tick(first_end - 1);
        assert_eq!(g.stopped, 0);
        assert_eq!(g.phase, Phase::Spin);
        g.tick(first_end);
        assert_eq!(g.stopped, 1);
        assert_eq!(g.phase, Phase::Spin);
        g.tick(duration - 1);
        assert_eq!(g.stopped, 4);
        assert_eq!(g.phase, Phase::Spin);
        g.tick(duration);
        assert_eq!(g.stopped, 5);
        assert_eq!(g.phase, Phase::Award);
    }
}
#[test]
fn explicit_quick_stop_preserves_the_chosen_result_and_debits_only_once() {
    let mut g = game::Game::new(3);
    let before = g.credits;
    g.spin(0);
    g.grid = [[game::BLANK; 5]; 5];
    let result = g.grid;
    g.activate(200);
    g.tick(200);
    assert_eq!(g.grid, result);
    assert_eq!(g.credits, before - g.bet() as u64);
    assert_eq!(g.phase, Phase::Award);
    assert_eq!(g.spins, 1);
}
#[test]
fn motion_extension_preserves_previous_grid_latched_speed_and_two_percent_volume() {
    let mut app = App::new(32);
    app.volume = 2;
    app.game.turbo = true;
    app.game.spin(100);
    app.game.turbo = false;
    let previous = app.game.previous_grid;
    let credits = app.game.credits;
    let grid = app.game.grid;
    let restored = save::decode(&save::encode(&app), 5000).unwrap();
    assert_eq!(restored.volume, 2);
    assert_eq!(restored.game.credits, credits);
    assert_eq!(restored.game.grid, grid);
    assert_eq!(restored.game.previous_grid, previous);
    assert!(restored.game.spin_turbo);
    assert!(!restored.game.turbo);
}
#[test]
fn pre_motion_v1_saves_load_without_losing_credits_or_low_volume() {
    let mut app = App::new(89);
    app.volume = 2;
    app.game.turbo = true;
    app.game.spin(100);
    let mut bytes = save::encode(&app);
    bytes[368..508].fill(0);
    let c = save::crc(&bytes[..508]);
    bytes[508..].copy_from_slice(&c.to_le_bytes());
    let restored = save::decode(&bytes, 9000).unwrap();
    assert_eq!(restored.volume, 2);
    assert_eq!(restored.game.credits, app.game.credits);
    assert_eq!(restored.game.grid, app.game.grid);
    assert_eq!(restored.game.previous_grid, app.game.grid);
    assert!(restored.game.spin_turbo);
}
#[test]
fn bonus_modes_keep_the_same_authored_motion_and_capped_results() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut app = App::new(94);
        app.game.buy(mode, 0);
        app.game.activate(0);
        app.game.spin(501);
        let old = app.game.previous_grid;
        let rng = app.game.rng;
        let _ = reels(&app, 501);
        let _ = reels(&app, 645);
        let _ = reels(&app, 501 + app.game.spin_duration_ms());
        assert_eq!(app.game.previous_grid, old);
        assert_eq!(app.game.rng, rng);
        assert!(app.game.round_win <= app.game.bet() as u64 * 12500);
    }
}

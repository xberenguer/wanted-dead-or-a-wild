use wanted_round::{
    app::App,
    assets,
    game::{self, Mode, Phase},
    render::{
        Canvas, DEAD_COUNTER_RECT, PIXELS, REEL_EFFECTS_RECT, REEL_HEIGHT, REEL_PITCH_X,
        REEL_PITCH_Y, REEL_WIDTH, REEL_X, REEL_Y, STATIC_DX, STATIC_DY, SYMBOL_SIDE, W,
    },
};

const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const MARKER: u16 = 0x1274;
fn frame(value: u16) -> Box<[u16; PIXELS]> {
    vec![value; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn in_rect(x: usize, y: usize, rect: (i32, i32, i32, i32)) -> bool {
    let (left, top, width, height) = rect;
    (x as i32) >= left
        && (x as i32) < left + width
        && (y as i32) >= top
        && (y as i32) < top + height
}

#[test]
fn each_strip_uses_authored_bounce_and_staggered_offline_deadline() {
    for turbo in [false, true] {
        let mut game = game::Game::new(32);
        game.turbo = turbo;
        game.spin(0);
        let cfg = game.spin_motion_config();
        for column in 0..5 {
            let sample = game.reel_travel(0, column);
            let stop = sample.bounce_start_ms + cfg.bounce_duration_ms;
            assert!(!game.reel_travel(stop - 1, column).finished);
            let final_frame = game.reel_travel(stop, column);
            assert!(final_frame.finished);
            assert_eq!(final_frame.symbols, final_frame.final_symbols as f32);
            assert!(game.reel_travel(u32::MAX, column).finished);
            if column < 4 {
                assert!(!game.reel_travel(stop, column + 1).finished);
            }
        }
        assert_eq!(
            game.spin_duration_ms(),
            cfg.all_started_ms(5) + 4 * cfg.reel_stagger_ms + cfg.bounce_duration_ms
        );
    }
}
#[test]
fn authored_strip_preserves_signed_back_kick_and_overshoot_without_splicing_jumps() {
    for turbo in [false, true] {
        let mut game = game::Game::new(31);
        game.turbo = turbo;
        game.spin(0);
        let cfg = game.spin_motion_config();
        for column in 0..5 {
            let begin = game.reel_travel(0, column).bounce_start_ms;
            let delay = cfg.reel_start_ms(column as u32);
            assert!(
                game.reel_travel(delay + cfg.start_duration_ms * 36 / 100, column)
                    .symbols
                    < -0.46
            );
            let before = game.reel_travel(begin - 1, column).symbols;
            let at = game.reel_travel(begin, column).symbols;
            assert!(
                (at - before).abs() < 0.04,
                "start/cruise-to-bounce splice jumped"
            );
            let halfway = game.reel_travel(begin + cfg.bounce_duration_ms / 2, column);
            assert!(
                halfway.symbols > halfway.final_symbols as f32,
                "bounce overshoot must remain visible"
            );
            let mut previous = game.reel_travel(0, column).symbols;
            for t in 1..=game.spin_duration_ms() {
                let next = game.reel_travel(t, column).symbols;
                assert!(next.is_finite());
                assert!(
                    (next - previous).abs() < 0.1,
                    "motion discontinuity at {t}, reel {column}"
                );
                previous = next;
            }
        }
    }
}

#[test]
fn scaled_sprite_scissor_contains_every_write_including_negative_origins() {
    let image = assets::IMAGES[5];
    let mut data = vec![0; image.offset + image.w * image.h * 2];
    for pixel in data[image.offset..].chunks_exact_mut(2) {
        pixel.copy_from_slice(&0x4aa9u16.to_le_bytes());
    }
    for rect in [(71, 71, 64, 64), (-15, -10, 55, 55), (450, 450, 40, 40)] {
        let mut pixels = frame(MARKER);
        Canvas {
            sprites: None,
            pixels: &mut pixels,
            data: &data,
        }
        .image_clipped(
            5,
            rect.0 - 17,
            rect.1 - 30,
            110,
            113,
            rect.0,
            rect.1,
            rect.2,
            rect.3,
        );
        let mut changed = 0;
        for y in 0..W {
            for x in 0..W {
                let value = pixels[y * W + x];
                if value != MARKER {
                    changed += 1;
                    assert!(in_rect(x, y, rect), "write escaped clip at ({x},{y})");
                    assert_eq!(value, 0x4aa9);
                }
            }
        }
        assert!(changed > 0, "the visible clipped region should be drawn");
    }
}

#[test]
fn reference_sprite_does_not_write_outside_its_cell_or_transparent_background() {
    let mut pixels = frame(MARKER);
    Canvas {
        sprites: None,
        pixels: &mut pixels,
        data: DATA,
    }
    .image_clipped(16, 70, 45, 95, 95, 71, 71, 64, 64);
    let changed = pixels
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != MARKER)
        .count();
    assert!(changed > 0 && changed < 64 * 64);
    for y in 0..W {
        for x in 0..W {
            if !in_rect(x, y, (71, 71, 64, 64)) {
                assert_eq!(pixels[y * W + x], MARKER);
            }
        }
    }
    let image = assets::IMAGES[5];
    let mut transparent = vec![0; image.offset + image.w * image.h * 2];
    for pixel in transparent[image.offset..].chunks_exact_mut(2) {
        pixel.copy_from_slice(&0xf81fu16.to_le_bytes());
    }
    let before = pixels.clone();
    Canvas {
        sprites: None,
        pixels: &mut pixels,
        data: &transparent,
    }
    .image_clipped(5, 50, 50, 95, 95, 71, 71, 64, 64);
    assert_eq!(&*pixels, &*before);
}

fn exercise_partial(phase: Phase, mode: Mode, now: u32) {
    let mut app = App::new(0x7354);
    app.game.phase = phase;
    app.game.mode = mode;
    app.game.since = 0;
    app.game.stopped = 0;
    app.game.grid[0] = [1; 5];
    app.game.result = game::evaluate(&app.game.grid, &[0; 5], app.game.bet(), 1);
    app.game.vs_reels = 0b10101;
    app.game.mults = [100, 0, 5, 0, 25];
    app.game.opponents = [2, 0, 100, 0, 50];
    app.game.remaining = 6;
    if mode == Mode::Train {
        app.game.sticky = 0b10101;
    }
    let state = wanted_round::save::encode(&app);
    let mut partial = frame(0);
    let mut full = frame(0);
    Canvas {
        sprites: None,
        pixels: &mut partial,
        data: DATA,
    }
    .draw(&app, 0);
    let before = partial.clone();
    Canvas {
        sprites: None,
        pixels: &mut partial,
        data: DATA,
    }
    .draw_reels(&app, now);
    // Live partial frames repaint the HUD where the translated source effect
    // bounds now overlap its first rows; panel upload already covers them.
    Canvas {
        sprites: None,
        pixels: &mut partial,
        data: DATA,
    }
    .draw_hud(&app);
    Canvas {
        sprites: None,
        pixels: &mut full,
        data: DATA,
    }
    .draw(&app, now);
    for y in 0..W {
        for x in 0..W {
            if !in_rect(x, y, REEL_EFFECTS_RECT)
                && !(matches!(mode, Mode::Collect | Mode::Showdown)
                    && in_rect(x, y, DEAD_COUNTER_RECT))
            {
                assert_eq!(
                    partial[y * W + x],
                    before[y * W + x],
                    "partial update escaped source effect/header extent"
                );
            }
        }
    }
    assert_eq!(
        &*partial, &*full,
        "partial and full frames differ: {phase:?}/{mode:?} at {now}"
    );
    assert_eq!(
        wanted_round::save::encode(&app),
        state,
        "rendering changed persistent game/RNG state"
    );
}

#[test]
fn reel_only_updates_equal_full_render_and_preserve_caps_and_rng() {
    for (phase, mode, times) in [
        (Phase::Spin, Mode::Base, &[17, 196, 550, 749, 951, 1350][..]),
        (Phase::Spin, Mode::Train, &[39, 731, 1350][..]),
        (Phase::Duel, Mode::Duel, &[700, 1120, 1600][..]),
        (Phase::Award, Mode::Base, &[250, 550, 1100][..]),
    ] {
        for &now in times {
            exercise_partial(phase, mode, now);
        }
    }
}

#[test]
fn cached_symbols_match_psram_symbols_and_work_without_the_asset_slice() {
    let start = assets::IMAGES[5].offset;
    let end = assets::IMAGES[21].offset + assets::IMAGES[21].w * assets::IMAGES[21].h * 2;
    let cache = &DATA[start..end];
    let mut expected = frame(MARKER);
    let mut cached = frame(MARKER);
    Canvas {
        pixels: &mut expected,
        data: DATA,
        sprites: None,
    }
    .image_clipped(5, 70, 53, 64, 64, 71, 71, 64, 64);
    // Empty backing data proves the successful cache is the source of pixels.
    Canvas {
        pixels: &mut cached,
        data: &[],
        sprites: Some(cache),
    }
    .image_clipped(5, 70, 53, 64, 64, 71, 71, 64, 64);
    assert_eq!(&*expected, &*cached);
    let mut fallback = frame(MARKER);
    Canvas {
        pixels: &mut fallback,
        data: DATA,
        sprites: Some(&cache[..10]),
    }
    .image_clipped(5, 70, 53, 64, 64, 71, 71, 64, 64);
    assert_eq!(
        &*expected, &*fallback,
        "incomplete caches fall back to the complete asset"
    );

    let mut app = App::new(0x7173);
    app.game.spin(100);
    for now in [101, 433, 752, 1137, 1450] {
        Canvas {
            pixels: &mut expected,
            data: DATA,
            sprites: None,
        }
        .draw(&app, now);
        Canvas {
            pixels: &mut cached,
            data: DATA,
            sprites: Some(cache),
        }
        .draw(&app, now);
        assert_eq!(
            &*expected, &*cached,
            "cached rolling frame differs at {now}"
        );
    }
}

fn dynamic_area(x: usize, y: usize, mode: Mode) -> bool {
    in_rect(x, y, REEL_EFFECTS_RECT)
        || in_rect(x, y, (108, 398, 252, 68))
        || (matches!(mode, Mode::Collect | Mode::Showdown) && in_rect(x, y, DEAD_COUNTER_RECT))
}

#[test]
fn bonus_frames_preserve_the_logo_during_play_and_use_scenery_after_the_original_result_fade() {
    for (mode, background) in [
        (Mode::Train, 1),
        (Mode::Duel, 2),
        (Mode::Collect, 3),
        (Mode::Showdown, 3),
    ] {
        let mut app = App::new(71);
        app.game.mode = mode;
        app.game.remaining = 7;
        app.game.collected = 12;
        app.game.multiplier = 55;
        app.game.bonus_win = 123_456;
        let bg = assets::IMAGES[background];
        for phase in [
            Phase::Ready,
            Phase::Spin,
            Phase::Award,
            Phase::Intro,
            Phase::Summary,
        ] {
            app.game.phase = phase;
            // The genuine Duel intro is a separate full scene, not a mode
            // banner over the cabinet; main forces full draws entering/leaving.
            if mode == Mode::Duel && phase == Phase::Intro {
                continue;
            }
            let mut output = frame(0);
            Canvas {
                pixels: &mut output,
                data: DATA,
                sprites: None,
            }
            .draw(&app, 701);
            // Source-backed Dead counters belong in the side wood panels.
            // They never belong across this central original-logo region.
            for y in 20..REEL_EFFECTS_RECT.1 as usize {
                for x in 150..316 {
                    let at = bg.offset + (y * W + x) * 2;
                    let expected = if (x as i32 - 233).pow(2) + (y as i32 - 233).pow(2) <= 233 * 233
                    {
                        let source=u16::from_le_bytes([DATA[at],DATA[at+1]]);
                        if phase==Phase::Summary {
                            let bytes=include_bytes!("fixtures/result_actors/header-scenery-only.rgb565");
                            let at=((background-1)*166*83+(y-20)*166+x-150)*2;
                            u16::from_le_bytes([bytes[at],bytes[at+1]])
                        }else{source}
                    } else {
                        0
                    };
                    assert_eq!(
                        output[y * W + x],
                        expected,
                        "{mode:?}/{phase:?} covered the source cabinet logo at ({x},{y})"
                    );
                }
            }
            if matches!(mode, Mode::Train | Mode::Duel) && phase!=Phase::Summary {
                let mut partial = frame(MARKER);
                Canvas {
                    pixels: &mut partial,
                    data: DATA,
                    sprites: None,
                }
                .draw_game(&app, 701);
                assert!(
                    partial[..REEL_EFFECTS_RECT.1 as usize * W]
                        .iter()
                        .all(|&pixel| pixel == MARKER),
                    "Train/Duel added an unreferenced mode/remaining banner"
                );
            }
        }
    }
}

#[test]
fn dynamic_game_updates_match_full_frames_across_phase_changes_without_spill() {
    for (mode, before_phase, after_phase, before_max) in [
        (Mode::Base, Phase::Ready, Phase::Spin, false),
        (Mode::Base, Phase::Spin, Phase::Duel, false),
        (Mode::Base, Phase::Duel, Phase::Award, false),
        (Mode::Base, Phase::Award, Phase::Ready, false),
        (Mode::Base, Phase::Award, Phase::Spin, true),
        (Mode::Train, Phase::Intro, Phase::Ready, false),
        (Mode::Train, Phase::Ready, Phase::Spin, false),
        (Mode::Train, Phase::Spin, Phase::Award, false),
        (Mode::Train, Phase::Award, Phase::Summary, false),
        (Mode::Train, Phase::Summary, Phase::Ready, false),
        (Mode::Duel, Phase::Intro, Phase::Spin, false),
        (Mode::Duel, Phase::Award, Phase::Summary, false),
        (Mode::Collect, Phase::Award, Phase::Spin, false),
    ] {
        let mut app = App::new(8123);
        app.game.mode = mode;
        app.game.phase = before_phase;
        app.game.max_win = before_max;
        app.game.vs_reels = 0b10101;
        app.game.mults = [100, 0, 25, 0, 5];
        app.game.opponents = [2, 0, 100, 0, 50];
        app.game.remaining = 7;
        app.game.last_win = 123400;
        app.game.bonus_win = 8651200;
        app.game.round_win = 8651200;
        app.game.grid[0] = [1; 5];
        app.game.result = game::evaluate(&app.game.grid, &app.game.mults, app.game.bet(), 1);
        let mut partial = frame(0);
        let mut full = frame(0);
        Canvas {
            pixels: &mut partial,
            data: DATA,
            sprites: None,
        }
        .draw(&app, 100);
        let before = partial.clone();
        app.game.phase = after_phase;
        app.game.max_win = false;
        app.game.stopped = 0;
        app.game.credits = u64::MAX; // HUD clipping also contains extreme balances.
        app.game.last_win = u64::MAX;
        app.game.remaining = 3;
        app.game.multiplier = 1234;
        app.game.collected = 25;
        app.auto = 50;
        let full_scene =
            (mode == Mode::Duel && (before_phase == Phase::Intro || after_phase == Phase::Intro))
            || before_phase==Phase::Summary || after_phase==Phase::Summary;
        let mut canvas = Canvas {
            pixels: &mut partial,
            data: DATA,
            sprites: None,
        };
        if full_scene {
            canvas.draw(&app, 700);
        } else {
            canvas.draw_game(&app, 700);
        }
        Canvas {
            pixels: &mut full,
            data: DATA,
            sprites: None,
        }
        .draw(&app, 700);
        assert_eq!(
            &*partial, &*full,
            "dynamic redraw differs for {mode:?} {before_phase:?}->{after_phase:?}"
        );
        for y in 0..W {
            for x in 0..W {
                if !full_scene && !dynamic_area(x, y, mode) {
                    assert_eq!(
                        partial[y * W + x],
                        before[y * W + x],
                        "dynamic update escaped at ({x},{y}) for {mode:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn all_game_overlays_stay_inside_reels_and_clear_with_a_reel_update() {
    for (phase, mode, max_win, message) in [
        (Phase::Intro, Mode::Train, false, false),
        (Phase::Summary, Mode::Duel, true, false),
        (Phase::Award, Mode::Base, true, false),
        (Phase::Ready, Mode::Base, false, true),
    ] {
        let mut app = App::new(17);
        app.game.phase = phase;
        app.game.mode = mode;
        app.game.max_win = max_win;
        if message {
            app.message = "LOW BALANCE";
            app.message_until = 1000;
        }
        let mut first = frame(0);
        Canvas {
            pixels: &mut first,
            data: DATA,
            sprites: None,
        }
        .draw(&app, 100);
        app.game.phase = Phase::Ready;
        app.game.max_win = false;
        app.message_until = 0;
        let mut second = first.clone();
        let mut canvas=Canvas{pixels:&mut second,data:DATA,sprites:None};
        if phase==Phase::Summary {canvas.draw(&app,200);}else{canvas.draw_game(&app,200);}
        let mut full = frame(0);
        Canvas {
            pixels: &mut full,
            data: DATA,
            sprites: None,
        }
        .draw(&app, 200);
        assert_eq!(
            &*second, &*full,
            "overlay left stale pixels after dismissal"
        );
    }
}

/// Independent inverse projection with opaque gradient sprites. Because the
/// authored canvas overlaps the row pitch, so the lower strip symbol wins
/// the overlap. No renderer strip-index/hash algorithm is copied here.
#[test]
fn rolling_reels_do_not_slice_opaque_pixels_at_fixed_row_boundaries() {
    let mut gradient = DATA.to_vec();
    for image in &assets::IMAGES[5..=21] {
        assert_eq!((image.w, image.h), (SYMBOL_SIDE, SYMBOL_SIDE));
        for y in 0..SYMBOL_SIDE {
            for x in 0..SYMBOL_SIDE {
                let at = image.offset + (y * SYMBOL_SIDE + x) * 2;
                gradient[at..at + 2]
                    .copy_from_slice(&(0x2000u16 + y as u16 * 64 + x as u16).to_le_bytes());
            }
        }
    }
    for turbo in [false, true] {
        let mut app = App::new(738);
        app.game.turbo = turbo;
        app.game.spin(0);
        app.game.stopped = 0;
        for now in [0, 37, 72, 144, 201, 399, 760, 1200, 1640, 2000] {
            let mut output = frame(MARKER);
            Canvas {
                pixels: &mut output,
                data: &gradient,
                sprites: None,
            }
            .draw_reels(&app, now);
            for c in 0..5 {
                let travel = (app.game.reel_travel(now, c).symbols * REEL_PITCH_Y as f32) as i32;
                for y in REEL_Y..REEL_Y + REEL_HEIGHT {
                    let source_y = (y - REEL_Y - STATIC_DY - travel).rem_euclid(REEL_PITCH_Y);
                    // Stay away from the intentional horizontal overlap;
                    // the later neighboring column owns those edge pixels.
                    for local_x in [3, 17, 29, 50] {
                        let x = REEL_X + c as i32 * REEL_PITCH_X + local_x;
                        let expected =
                            0x2000u16 + source_y as u16 * 64 + (local_x - STATIC_DX) as u16;
                        assert_eq!(
                            output[y as usize * W + x as usize],
                            expected,
                            "fixed cell clipping cut the reel at ({x},{y}), elapsed {now}, turbo={turbo}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn sticky_foreground_is_stationary_but_its_transparent_area_keeps_the_moving_backing() {
    let mut app = App::new(420);
    app.game.mode = Mode::Train;
    app.game.sticky = (1 << 0) | (1 << 12) | (1 << 24);
    for (r, c) in [(0, 0), (2, 2), (4, 4)] {
        app.game.grid[r][c] = game::WILD;
    }
    let mut stationary = frame(0);
    Canvas {
        pixels: &mut stationary,
        data: DATA,
        sprites: None,
    }
    .draw_reels(&app, 0);
    app.game.remaining = 10;
    app.game.spin(0);
    for now in [37, 144, 399, 760, 1200, 1700] {
        let mut moving = frame(0);
        Canvas {
            pixels: &mut moving,
            data: DATA,
            sprites: None,
        }
        .draw_reels(&app, now);
        for (r, c) in [(0, 0), (2, 2), (4, 4)] {
            let top = (REEL_Y + r * REEL_PITCH_Y + STATIC_DY).max(REEL_Y);
            let bottom = (REEL_Y + r * REEL_PITCH_Y + STATIC_DY + SYMBOL_SIDE as i32)
                .min(REEL_Y + REEL_HEIGHT);
            let left = (REEL_X + c * REEL_PITCH_X + STATIC_DX).max(REEL_X);
            let right = (REEL_X + c * REEL_PITCH_X + STATIC_DX + SYMBOL_SIDE as i32)
                .min(REEL_X + REEL_WIDTH);
            let image = assets::IMAGES[5 + game::WILD as usize];
            let mut opaque = 0;
            for y in top..bottom {
                for x in left..right {
                    let sx = (x - (REEL_X + c * REEL_PITCH_X + STATIC_DX)) as usize;
                    let sy = (y - (REEL_Y + r * REEL_PITCH_Y + STATIC_DY)) as usize;
                    let at = image.offset + (sy * image.w + sx) * 2;
                    let source = u16::from_le_bytes([DATA[at], DATA[at + 1]]);
                    if source != 0xf81f {
                        opaque += 1;
                        assert_eq!(
                            moving[y as usize * W + x as usize],
                            source,
                            "foreground moved at{x},{y}"
                        );
                    }
                }
            }
            assert!(opaque > 0);
        }
    }
}

#[test]
fn source_train_backing_has_no_sticky_position_holes() {
    struct TransparentForeground;
    impl wanted_round::render::ReelEffects for TransparentForeground {
        fn handles_sticky_foreground(&self) -> bool {
            true
        }
    }
    let mut app = App::new(420);
    app.game.mode = Mode::Train;
    app.game.remaining = 10;
    app.game.sticky = (1 << 0) | (1 << 12) | (1 << 24);
    for (r, c) in [(0, 0), (2, 2), (4, 4)] {
        app.game.grid[r][c] = game::WILD;
    }
    app.game.spin(0);
    let mut plain = App::new(420);
    plain.game = app.game.clone();
    plain.game.sticky = 0;
    let saved = wanted_round::save::encode(&app);
    let mut previous = None;
    for now in [37, 144, 399, 760] {
        let mut backing = frame(0);
        let mut without_sticky = frame(0);
        Canvas {
            pixels: &mut backing,
            data: DATA,
            sprites: None,
        }
        .draw_reels_layers_with_effects(&app, now, 0, None, &mut TransparentForeground);
        Canvas {
            pixels: &mut without_sticky,
            data: DATA,
            sprites: None,
        }
        .draw_reels_layers_with_effects(&plain, now, 0, None, &mut TransparentForeground);
        assert_eq!(
            backing, without_sticky,
            "source backing is independent of foreground sticky membership"
        );
        if let Some(old) = previous {
            assert_ne!(backing, old, "underlying reel must move");
        }
        previous = Some(backing);
    }
    assert_eq!(wanted_round::save::encode(&app), saved);
}

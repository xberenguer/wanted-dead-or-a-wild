mod support;
use wanted_round::asset_view::{CompactAssets, Status, mode_background};
// Source-derived lettering is an oracle for ordinary rolling alignment.
// Authentic win/VS/sticky overflow remains allowed and is tested separately.
use wanted_round::{
    app::App,
    assets, body_player,
    game::{LINES, Mode},
    layout,
    render::{Canvas, PIXELS, REEL_EFFECTS_RECT, W},
    win_assets,
};
const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const MASK: &[u8] = include_bytes!("fixtures/logo/green-mask.bin");
const ROI: (usize, usize, usize, usize) = (161, 85, 151, 22);

fn pixels(color: u16) -> Box<[u16; PIXELS]> {
    vec![color; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn canvas<'a>(
    pixels: &'a mut [u16; PIXELS],
    mode: Mode,
    status: &'a Status,
) -> Canvas<'a, CompactAssets<'a>> {
    Canvas {
        pixels,
        data: support::compact(mode_background(mode), status),
        sprites: None,
    }
}
fn assert_logo(pixels: &[u16; PIXELS], image: usize, now: u32, mode: Mode) {
    let background = assets::IMAGES[image];
    for (i, &selected) in MASK.iter().enumerate() {
        if selected == 0 {
            continue;
        }
        let x = ROI.0 + i % ROI.2;
        let y = ROI.1 + i / ROI.2;
        let offset = background.offset + (y * W + x) * 2;
        let source = u16::from_le_bytes([DATA[offset], DATA[offset + 1]]);
        assert_eq!(
            pixels[y * W + x],
            source,
            "genuine green letter overwritten at{x},{y}: {mode:?} spin{now}ms"
        );
    }
}

#[test]
fn source_fixture_coordinates_and_live_reel_translation_are_separate() {
    assert_eq!(
        (body_player::SOURCE_GRID.left, body_player::SOURCE_GRID.top),
        (80, 103)
    );
    assert_eq!(body_player::GRID, body_player::SOURCE_GRID);
    assert_eq!(
        (
            body_player::RUNTIME_GRID.left,
            body_player::RUNTIME_GRID.top
        ),
        (81, 111)
    );
    assert_eq!((layout::REEL_X, layout::REEL_Y), (81, 111));
    assert_eq!(REEL_EFFECTS_RECT, (64, 90, 340, 316));
    assert_eq!(win_assets::sticky_origin(0, 0), Some([63, 82]));
    assert_eq!(win_assets::runtime_sticky_origin(0, 0), Some([64, 90]));
    for line in LINES {
        let rows = line.map(|r| r as u8);
        let source = win_assets::payline_segments(rows).unwrap();
        let live = win_assets::runtime_payline_segments(rows).unwrap();
        for (old, new) in source.iter().flatten().zip(live.iter().flatten()) {
            assert_eq!([new[0] - old[0], new[1] - old[1]], [1., 8.]);
        }
    }
    assert!(win_assets::runtime_payline_segments([0, 0, 5, 0, 0]).is_none());
    assert!(win_assets::runtime_sticky_origin(5, 0).is_none());
}

#[test]
fn genuine_logo_and_overlapped_footer_survive_all_rolling_stages_on_both_buffers() {
    assert_eq!(MASK.len(), ROI.2 * ROI.3);
    assert_eq!(MASK.iter().filter(|&&v| v != 0).count(), 942);
    let mut cases = 0;
    let mut overwritten_hud_samples = 0;
    for (mode, background) in [(Mode::Base, 0), (Mode::Duel, 2), (Mode::Collect, 3)] {
        let status = Status::new();
        for turbo in [false, true] {
            for seed in [1, 42] {
                let mut app = App::new(seed);
                app.game.turbo = turbo;
                app.game.grid = core::array::from_fn(|r| {
                    core::array::from_fn(|c| 1 + ((r * 7 + c * 3) % 10) as u8)
                });
                assert!(app.game.spin(0));
                // Only ordinary backing art: no selected wins/VS/sticky overlay
                // can legitimately cover the lettering during this probe.
                app.game.grid = core::array::from_fn(|r| {
                    core::array::from_fn(|c| 1 + ((r * 3 + c * 7 + 5) % 10) as u8)
                });
                app.game.mode = mode;
                app.game.remaining = if mode == Mode::Collect { 3 } else { 7 };
                let template = app.game.clone();
                let mut times = vec![0, 1, 20, 40, 75, 120, 200, 399];
                let settle = if turbo { 300 } else { 600 };
                for column in 0..5 {
                    let at = template.reel_travel(0, column).bounce_start_ms;
                    times.extend([
                        at.saturating_sub(1),
                        at,
                        at + settle / 2,
                        at + settle - 1,
                        at + settle,
                    ]);
                }
                times.sort_unstable();
                times.dedup();
                let mut buffers = [pixels(0x17ad), pixels(0xb153)];
                for buffer in &mut buffers {
                    canvas(buffer, mode, &status).draw(&app, 0);
                }
                let mut panel = buffers[0].clone();
                let mut expected_hud = pixels(0x7bad);
                canvas(&mut expected_hud, mode, &status).draw_hud(&app);
                for (index, now) in times.into_iter().enumerate() {
                    app.game = template.clone();
                    app.game.stopped = (0..5)
                        .take_while(|&c| app.game.reel_travel(now, c).finished)
                        .count() as u8;
                    let buffer = &mut buffers[index % 2];
                    canvas(buffer, mode, &status).draw_reels(&app, now);
                    assert_logo(buffer, background, now, mode);
                    // The source-correct effect extent now overlaps HUD399..406.
                    // This assertion ensures the repaint gate is exercised.
                    overwritten_hud_samples += usize::from((399..406).any(|y| {
                        (108..359).any(|x| {
                            let i = y * W + x;
                            expected_hud[i] != 0x7bad && expected_hud[i] != buffer[i]
                        })
                    }));
                    canvas(buffer, mode, &status).draw_hud(&app);
                    let (x, y, width, height) = REEL_EFFECTS_RECT;
                    for yy in y..y + height {
                        let start = yy as usize * W + x as usize;
                        panel[start..start + width as usize]
                            .copy_from_slice(&buffer[start..start + width as usize]);
                    }
                    assert_logo(&panel, background, now, mode);
                    for (i, &expected) in expected_hud.iter().enumerate() {
                        if expected != 0x7bad {
                            assert_eq!(
                                panel[i],
                                expected,
                                "HUD lost at{},{} during{mode:?}/{now}",
                                i % W,
                                i / W
                            );
                        }
                    }
                    cases += 1;
                }
            }
        }
    }
    assert!(cases >= 250);
    assert_eq!(overwritten_hud_samples, cases);
}

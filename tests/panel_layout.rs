//! Full source-canvas transport; moving GRID remains unchanged.
#[path = "../firmware/src/round_panel_layout.rs"]
mod layout;
#[path = "../firmware/src/pack_strip.rs"]
mod pack_strip;
use layout::{
    BONUS_HEADER, BONUS_HEADER_CAP, EFFECTS, EFFECTS_TRANSFER, GAME_HUD, PIXELS, W, game_regions,
};
use wanted_round::{animation, layout as source};
#[test]
fn all25_win_and_static_canvases_fit_exact_effect_envelope() {
    assert_eq!(
        wanted_round::render::REEL_EFFECTS_RECT,
        (
            EFFECTS_TRANSFER.x as i32,
            EFFECTS_TRANSFER.y as i32,
            EFFECTS_TRANSFER.width as i32,
            EFFECTS_TRANSFER.height as i32,
        ),
        "partial framebuffer restore and panel transfer must use the same padded envelope"
    );
    assert_eq!(
        (
            source::REEL_X,
            source::REEL_Y,
            source::REEL_WIDTH,
            source::REEL_HEIGHT
        ),
        (80, 103, 305, 275)
    );
    assert_eq!((source::WIN_DX, source::WIN_DY), (-17, -21));
    let mut min = [usize::MAX; 2];
    let mut max = [0; 2];
    for row in 0..5 {
        for col in 0..5 {
            for (dx, dy, side) in [
                (source::WIN_DX, source::WIN_DY, animation::SIDE),
                (source::STATIC_DX, source::STATIC_DY, source::SYMBOL_SIDE),
            ] {
                let x = (source::REEL_X + col * source::REEL_PITCH_X + dx) as usize;
                let y = (source::REEL_Y + row * source::REEL_PITCH_Y + dy) as usize;
                for cy in y..y + side {
                    for cx in x..x + side {
                        assert!(EFFECTS.contains(cx, cy));
                    }
                }
                if side == animation::SIDE {
                    min[0] = min[0].min(x);
                    min[1] = min[1].min(y);
                    max[0] = max[0].max(x + side);
                    max[1] = max[1].max(y + side);
                }
            }
        }
    }
    assert_eq!(min, [EFFECTS.x, EFFECTS.y]);
    assert_eq!(max, [EFFECTS.right(), EFFECTS.bottom()]);
}
#[test]
fn all_authored_opaque_animation_pixels_at_every_cell_are_transferred() {
    let mut tile = [0; 96 * 96];
    let mut frames = 0;
    let mut outside = 0;
    for symbol in 1..=10 {
        for frame in 0..animation::frame_count(symbol).unwrap() {
            assert!(animation::decode_frame(symbol, frame, &mut tile));
            frames += 1;
            for row in 0..5 {
                for col in 0..5 {
                    let x = (source::REEL_X + col * source::REEL_PITCH_X + source::WIN_DX) as usize;
                    let y = (source::REEL_Y + row * source::REEL_PITCH_Y + source::WIN_DY) as usize;
                    for (i, &pixel) in tile.iter().enumerate() {
                        if pixel == 0xf81f {
                            continue;
                        }
                        let (px, py) = (x + i % 96, y + i / 96);
                        assert!(EFFECTS.contains(px, py));
                        outside += usize::from(px < 80 || px >= 385 || py < 103 || py >= 378);
                    }
                }
            }
        }
    }
    assert_eq!(frames, 415);
    assert!(
        outside > 0,
        "source art must exercise pixels omitted by the old GRID transfer"
    );
}
#[test]
fn game_windows_are_disjoint_exact_union_with_current_hud_and_header() {
    assert_eq!(
        wanted_round::render::DEAD_COUNTER_RECT,
        (
            BONUS_HEADER.x as i32,
            BONUS_HEADER.y as i32,
            BONUS_HEADER.width as i32,
            BONUS_HEADER.height as i32
        )
    );
    assert_eq!(BONUS_HEADER_CAP.bottom(), EFFECTS.y);
    assert_eq!(EFFECTS.bottom(), GAME_HUD.y);
    for bonus in [false, true] {
        let regions = game_regions(bonus);
        let mut n = 0;
        for y in 0..W {
            for x in 0..W {
                let copies = regions
                    .iter()
                    .flatten()
                    .filter(|r| r.contains(x, y))
                    .count();
                assert!(copies <= 1);
                assert_eq!(
                    copies == 1,
                    EFFECTS_TRANSFER.contains(x, y)
                        || GAME_HUD.contains(x, y)
                        || (bonus && BONUS_HEADER.contains(x, y))
                );
                n += copies;
            }
        }
        assert_eq!(n * 2, if bonus { 257_856 } else { 250_416 });
    }
    assert_eq!(EFFECTS.bytes(), 214_880);
    assert_eq!(EFFECTS.bytes() - 305 * 275 * 2, 47_130);
}
#[test]
fn rotated_effect_strip_stream_covers_all_corners_and_padding_without_spill() {
    let fb: Vec<u16> = (0..PIXELS).map(|n| (n as u16).wrapping_mul(709)).collect();
    let fb: &[u16; PIXELS] = fb.as_slice().try_into().unwrap();
    for flipped in [false, true] {
        let rect = layout::native_rect(
            EFFECTS_TRANSFER.x,
            EFFECTS_TRANSFER.y,
            EFFECTS_TRANSFER.width,
            EFFECTS_TRANSFER.height,
            flipped,
        )
        .unwrap();
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            if flipped {
                (82, 62, 316, 342)
            } else {
                (68, 62, 316, 342)
            }
        );
        assert!(rect.width.is_multiple_of(2) && rect.y.is_multiple_of(2));
        #[repr(align(4))]
        struct Aligned([u8; 4104]);
        for offset in [1, 4] {
            let mut seen = vec![false; PIXELS];
            let mut buffer = Aligned([0xa5; 4104]);
            let mut bytes = 0;
            let rows = 4096 / (rect.width * 2);
            if offset == 4 {
                assert!((buffer.0[offset..].as_ptr() as usize).is_multiple_of(4));
            }
            for y in (rect.y..rect.y + rect.height).step_by(rows) {
                let h = rows.min(rect.y + rect.height - y);
                buffer.0.fill(0xa5);
                let n = pack_strip::pack_strip(
                    fb,
                    rect.x,
                    y,
                    rect.width,
                    h,
                    flipped,
                    &mut buffer.0[offset..offset + 4096],
                );
                assert!(n <= 4096);
                assert!(buffer.0[..offset].iter().all(|&b| b == 0xa5));
                assert!(buffer.0[n + offset..].iter().all(|&b| b == 0xa5));
                for dy in 0..h {
                    for dx in 0..rect.width {
                        let at = layout::logical_index(rect.x + dx, y + dy, flipped);
                        let wire = (dy * rect.width + dx) * 2 + offset;
                        assert_eq!(&buffer.0[wire..wire + 2], &fb[at].to_be_bytes());
                        assert!(EFFECTS_TRANSFER.contains(at % W, at / W));
                        assert!(!seen[at]);
                        seen[at] = true;
                    }
                }
                bytes += n;
            }
            for (x, y) in [
                (EFFECTS_TRANSFER.x, EFFECTS_TRANSFER.y),
                (EFFECTS_TRANSFER.right() - 1, EFFECTS_TRANSFER.y),
                (EFFECTS_TRANSFER.x, EFFECTS_TRANSFER.bottom() - 1),
                (EFFECTS_TRANSFER.right() - 1, EFFECTS_TRANSFER.bottom() - 1),
            ] {
                assert!(seen[y * W + x]);
            }
            assert_eq!(bytes, EFFECTS_TRANSFER.bytes());
            for y in 0..W {
                for x in 0..W {
                    assert_eq!(seen[y * W + x], EFFECTS_TRANSFER.contains(x, y));
                }
            }
        }
    }
}
#[test]
fn ideal_round_glass_corner_padding_is_transferred_without_changing_circle_mask() {
    let mut padding = 0;
    for y in EFFECTS.y..EFFECTS.bottom() {
        for x in EFFECTS.x..EFFECTS.right() {
            let dx = 2 * x as i32 + 1 - W as i32;
            let dy = 2 * y as i32 + 1 - W as i32;
            let inside = dx * dx + dy * dy <= (W * W) as i32;
            padding += usize::from(!inside);
            for flipped in [false, true] {
                let (nx, ny) = if flipped {
                    (y, W - 1 - x)
                } else {
                    (W - 1 - y, x)
                };
                let a = 2 * nx as i32 + 1 - W as i32;
                let b = 2 * ny as i32 + 1 - W as i32;
                assert_eq!(inside, a * a + b * b <= (W * W) as i32);
            }
        }
    }
    assert!(padding > 0);
}

#[test]
fn transport_padding_is_only_two_bounded_columns() {
    assert_eq!(EFFECTS_TRANSFER.y, EFFECTS.y);
    assert_eq!(EFFECTS_TRANSFER.bottom(), EFFECTS.bottom());
    assert_eq!(EFFECTS_TRANSFER.x + 1, EFFECTS.x);
    assert_eq!(EFFECTS_TRANSFER.right() - 1, EFFECTS.right());
    assert!(EFFECTS_TRANSFER.right() <= W && EFFECTS_TRANSFER.bottom() <= W);
    assert_eq!(EFFECTS_TRANSFER.bytes(), 216_144);
    assert_eq!(EFFECTS_TRANSFER.bytes() - EFFECTS.bytes(), 1_264);
    for y in 0..W {
        for x in 0..W {
            if EFFECTS_TRANSFER.contains(x, y) && !EFFECTS.contains(x, y) {
                assert!(x == 62 || x == 403);
                assert!((82..398).contains(&y));
            }
        }
    }
}

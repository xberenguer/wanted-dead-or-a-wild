#[path = "../src/animation.rs"]
mod animation;
#[path = "animation_golden.rs"]
mod golden;
const SIDE: usize = animation::SIDE;
const W: usize = 466;
const SENTINEL: u16 = 0x1357;
const TRANSPARENT: u16 = 0xf81f;
fn crc(pixels: &[u16]) -> u32 {
    let mut c = !0u32;
    for p in pixels {
        for b in p.to_le_bytes() {
            c ^= b as u32;
            for _ in 0..8 {
                c = (c >> 1) ^ (0xedb88320u32 & 0u32.wrapping_sub(c & 1));
            }
        }
    }
    !c
}
fn canvas() -> Box<[u16; W * W]> {
    vec![SENTINEL; W * W].into_boxed_slice().try_into().unwrap()
}
#[test]
fn every_original_timeline_frame_matches_independent_python_decode() {
    assert_eq!(golden::GOLDEN.len(), 415);
    let mut pixels = [0; SIDE * SIDE];
    for &(symbol, frame, expected) in golden::GOLDEN {
        assert!(animation::decode_frame(symbol, frame, &mut pixels));
        assert_eq!(crc(&pixels), expected, "symbol={symbol} frame={frame}");
    }
    assert_eq!(
        (1..=10)
            .map(|s| animation::frame_count(s).unwrap())
            .sum::<usize>(),
        415
    );
}
#[test]
fn thirty_five_fps_timeline_includes_repeated_indices_and_holds_the_end() {
    for s in 1..=10 {
        let n = animation::frame_count(s).unwrap();
        for index in 0..n {
            let t = (index as u32 * 1000).div_ceil(35);
            assert_eq!(animation::frame_index(s, t), Some(index));
            if index > 0 {
                assert_eq!(animation::frame_index(s, t - 1), Some(index - 1));
            }
        }
        assert_eq!(animation::frame_index(s, u32::MAX), Some(n - 1));
        assert_eq!(animation::frame_index(s, 10000), Some(n - 1));
    }
    assert_eq!(animation::frame_count(1), Some(42));
    assert_eq!(animation::frame_count(6), Some(41));
}
#[test]
fn every_frame_draw_preserves_transparency_and_canvas_sentinels() {
    let mut pixels = canvas();
    let mut tile = [0; SIDE * SIDE];
    for &(symbol, frame, _) in golden::GOLDEN {
        pixels.fill(SENTINEL);
        assert!(animation::decode_frame(symbol, frame, &mut tile));
        let t = (frame as u32 * 1000).div_ceil(35);
        assert!(animation::draw_frame(&mut pixels, symbol, 71, 71, t));
        for y in 0..SIDE {
            for x in 0..SIDE {
                let color = tile[y * SIDE + x];
                assert_eq!(
                    pixels[(y + 71) * W + x + 71],
                    if color == TRANSPARENT {
                        SENTINEL
                    } else {
                        color
                    }
                );
            }
            assert_eq!(pixels[(y + 71) * W + 70], SENTINEL);
            assert_eq!(pixels[(y + 71) * W + 71 + SIDE], SENTINEL);
        }
        assert!(pixels[..71 * W].iter().all(|&p| p == SENTINEL));
        assert!(pixels[(71 + SIDE) * W..].iter().all(|&p| p == SENTINEL));
    }
}
#[test]
fn negative_and_outside_image_coordinates_are_clipped_without_other_writes() {
    let mut pixels = canvas();
    let mut tile = [0; SIDE * SIDE];
    for symbol in [1, 6, 10] {
        let frame = animation::frame_count(symbol).unwrap() - 1;
        assert!(animation::decode_frame(symbol, frame, &mut tile));
        for (x, y) in [
            (-63, -63),
            (-17, 22),
            (450, 451),
            (0, 0),
            (-64, 22),
            (466, 30),
            (i32::MAX, i32::MIN),
            (i32::MIN, i32::MAX),
        ] {
            pixels.fill(SENTINEL);
            assert!(animation::draw_frame(&mut pixels, symbol, x, y, u32::MAX));
            for yy in 0..W {
                for xx in 0..W {
                    let sx = xx as i64 - x as i64;
                    let sy = yy as i64 - y as i64;
                    let expected =
                        if (0..SIDE as i64).contains(&sx) && (0..SIDE as i64).contains(&sy) {
                            let color = tile[sy as usize * SIDE + sx as usize];
                            if color == TRANSPARENT {
                                SENTINEL
                            } else {
                                color
                            }
                        } else {
                            SENTINEL
                        };
                    assert_eq!(
                        pixels[yy * W + xx],
                        expected,
                        "symbol={symbol} origin=({x},{y}) dest=({xx},{yy})"
                    );
                }
            }
        }
    }
}
#[test]
fn unsupported_symbols_and_invalid_indices_fail_without_drawing() {
    let mut pixels = canvas();
    let mut tile = [SENTINEL; SIDE * SIDE];
    for symbol in [11, 16, 255] {
        assert_eq!(animation::frame_index(symbol, 0), None);
        assert!(!animation::draw_frame(&mut pixels, symbol, 0, 0, 0));
        assert!(!animation::decode_frame(symbol, 0, &mut tile));
    }
    assert!(pixels.iter().all(|&p| p == SENTINEL));
    assert!(!animation::decode_frame(1, usize::MAX, &mut tile));
    assert!(tile.iter().all(|&p| p == SENTINEL));
}

#[test]
fn oversized_win_effects_respect_the_reel_stencil_and_leave_hud_untouched() {
    let mut pixels = canvas();
    let mut reference = canvas();
    let rect = (86, 114, 295, 270);
    for (x, y) in [(67, 93), (303, 309), (375, 370)] {
        pixels.fill(SENTINEL);
        reference.fill(SENTINEL);
        assert!(animation::draw_frame(&mut reference, 8, x, y, 230));
        assert!(animation::draw_frame_clipped(
            &mut pixels,
            8,
            x,
            y,
            230,
            rect
        ));
        for yy in 0..W {
            for xx in 0..W {
                let inside = (86..381).contains(&xx) && (114..384).contains(&yy);
                assert_eq!(
                    pixels[yy * W + xx],
                    if inside {
                        reference[yy * W + xx]
                    } else {
                        SENTINEL
                    }
                );
            }
        }
    }
}

#[test]
fn original_wild_and_feature_frames_match_independent_projection_and_multiplier_alias() {
    mod extra {
        include!("extra_animation_golden.rs");
    }
    assert_eq!(extra::GOLDEN.len(), 168);
    let mut tile = [0; SIDE * SIDE];
    let mut alias = [0; SIDE * SIDE];
    for &(symbol, frame, expected) in extra::GOLDEN {
        assert!(animation::decode_frame(symbol, frame, &mut tile));
        assert_eq!(crc(&tile), expected, "symbol{symbol} frame{frame}");
        if symbol == 0 {
            assert!(animation::decode_frame(15, frame, &mut alias));
            assert_eq!(alias, tile)
        }
    }
    for symbol in [0, 12, 13, 14, 15] {
        assert_eq!(animation::frame_count(symbol), Some(42));
        assert_eq!(animation::frame_index(symbol, u32::MAX), Some(41));
        assert!(!animation::decode_frame(symbol, 42, &mut tile));
    }
}

use wanted_round::{
    app::App,
    assets,
    game::{Mode, Phase},
    render::{Canvas, PIXELS, W},
};

const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");

fn frame(value: u16) -> Box<[u16; PIXELS]> {
    vec![value; PIXELS].into_boxed_slice().try_into().unwrap()
}

fn backing(data: &[u8], aligned: bool) -> (Vec<u8>, usize) {
    let mut storage = vec![0; data.len() + 2];
    let start = (storage.as_ptr() as usize & 1) ^ usize::from(!aligned);
    storage[start..start + data.len()].copy_from_slice(data);
    assert_eq!((storage[start..].as_ptr() as usize & 1) == 0, aligned);
    (storage, start)
}

#[test]
fn all_four_backgrounds_copy_exactly_from_aligned_and_unaligned_backing_data() {
    for aligned in [true, false] {
        let (storage, start) = backing(DATA, aligned);
        let data = &storage[start..start + DATA.len()];
        for id in 0..4 {
            let image = assets::IMAGES[id];
            assert_eq!((image.w, image.h), (W, W));
            let mut output = frame(0x4abd);
            Canvas {
                pixels: &mut output,
                data,
                sprites: None,
            }
            .image(id, 0, 0, W, W);
            for (i, &actual) in output.iter().enumerate() {
                let at = image.offset + i * 2;
                let expected = u16::from_le_bytes([DATA[at], DATA[at + 1]]);
                assert_eq!(
                    actual, expected,
                    "background{id}, alignment{aligned}, pixel{i}"
                );
            }
        }
    }
}

#[test]
fn clipped_native_background_copies_match_independent_source_coordinates_and_preserve_other_pixels()
{
    for aligned in [true, false] {
        let (storage, start) = backing(DATA, aligned);
        let data = &storage[start..start + DATA.len()];
        for id in 0..4 {
            for (x, y, cx, cy, cw, ch) in [
                (0, 0, 80, 103, 305, 275),
                (-17, 23, 0, 0, 466, 466),
                (0, 0, -10, -10, 25, 25),
                (0, 0, 435, 435, 50, 50),
                (13, -19, 112, 398, 251, 68),
            ] {
                let mut output = frame(0x4abd);
                Canvas {
                    pixels: &mut output,
                    data,
                    sprites: None,
                }
                .image_clipped(id, x, y, W, W, cx, cy, cw, ch);
                for yy in 0..W {
                    for xx in 0..W {
                        let dx = xx as i32;
                        let dy = yy as i32;
                        let inside = dx >= x
                            && dx < x + W as i32
                            && dy >= y
                            && dy < y + W as i32
                            && dx >= cx
                            && dx < cx + cw
                            && dy >= cy
                            && dy < cy + ch;
                        let expected = if inside {
                            let source = (dy - y) as usize * W + (dx - x) as usize;
                            let at = assets::IMAGES[id].offset + source * 2;
                            u16::from_le_bytes([DATA[at], DATA[at + 1]])
                        } else {
                            0x4abd
                        };
                        assert_eq!(
                            output[yy * W + xx],
                            expected,
                            "id{id},alignment{aligned},({xx},{yy})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn native_copy_preserves_every_rgb565_bit_pattern_including_the_transparency_key() {
    let bytes = assets::IMAGES[3].offset + PIXELS * 2;
    let mut source = vec![0; bytes];
    for id in 0..4 {
        let image = assets::IMAGES[id];
        for i in 0..PIXELS {
            // Odd multiplier73 permutes all65536 bit patterns. This includes
            // black, white, byte-order asymmetries and the reserved sprite key.
            let value = (i as u16).wrapping_mul(73).wrapping_add(id as u16 * 991);
            source[image.offset + i * 2..image.offset + i * 2 + 2]
                .copy_from_slice(&value.to_le_bytes());
        }
    }
    for aligned in [true, false] {
        let (storage, start) = backing(&source, aligned);
        for id in 0..4 {
            let mut output = frame(0x4abd);
            Canvas {
                pixels: &mut output,
                data: &storage[start..start + source.len()],
                sprites: None,
            }
            .image(id, 0, 0, W, W);
            for (i, &actual) in output.iter().enumerate() {
                let expected = (i as u16).wrapping_mul(73).wrapping_add(id as u16 * 991);
                assert_eq!(actual, expected);
            }
            assert!(
                output.contains(&0xf81f),
                "opaque backgrounds must copy this color too"
            );
        }
    }
}

#[test]
fn round_mask_matches_the_original_squared_distance_for_every_framebuffer_pixel() {
    let mut output = frame(0);
    for (i, pixel) in output.iter_mut().enumerate() {
        *pixel = (i as u16).wrapping_mul(73) | 1; // Nonzero even at the edges.
    }
    let original = output.clone();
    Canvas {
        pixels: &mut output,
        data: &[],
        sprites: None,
    }
    .mask_round_panel();
    for y in 0..W {
        for x in 0..W {
            let inside = (x as i64 - 233).pow(2) + (y as i64 - 233).pow(2) <= 233i64.pow(2);
            assert_eq!(
                output[y * W + x],
                if inside { original[y * W + x] } else { 0 },
                "integer circle changed at ({x},{y})"
            );
        }
    }
    assert_eq!(output[..W].iter().filter(|&&v| v != 0).count(), 1);
    assert_ne!(output[233], 0);
    assert_ne!(output[233 * W], 0); // Exact inclusive-radius boundary.
    let masked = output.clone();
    Canvas {
        pixels: &mut output,
        data: &[],
        sprites: None,
    }
    .mask_round_panel();
    assert_eq!(output, masked);
}

#[test]
fn complete_frames_match_an_independent_byte_decode_and_original_circle_predicate() {
    for (mode, background) in [
        (Mode::Base, 0),
        (Mode::Train, 1),
        (Mode::Duel, 2),
        (Mode::Collect, 3),
        (Mode::Showdown, 3),
    ] {
        let mut app = App::new(912);
        app.game.mode = mode;
        app.game.remaining = 7;
        app.game.collected = 25;
        app.game.multiplier = 65535;
        for phase in [
            Phase::Ready,
            Phase::Spin,
            Phase::Award,
            Phase::Intro,
            Phase::Summary,
        ] {
            app.game.phase = phase;
            let mut expected = frame(0x4abd);
            let image = assets::IMAGES[background];
            for y in 0..W {
                for x in 0..W {
                    let at = image.offset + (y * W + x) * 2;
                    expected[y * W + x] =
                        if (x as i64 - 233).pow(2) + (y as i64 - 233).pow(2) > 233i64.pow(2) {
                            0
                        } else {
                            u16::from_le_bytes([DATA[at], DATA[at + 1]])
                        };
                }
            }
            // Only the unchanged game layer is shared by the integration
            // comparison; copying and silhouette masking above are independent.
            Canvas {
                pixels: &mut expected,
                data: DATA,
                sprites: None,
            }
            .draw_game(&app, 1261);
            let mut actual = frame(0x4abd);
            Canvas {
                pixels: &mut actual,
                data: DATA,
                sprites: None,
            }
            .draw(&app, 1261);
            assert_eq!(
                actual, expected,
                "full-frame mismatch for {mode:?}/{phase:?}"
            );
        }
    }
}

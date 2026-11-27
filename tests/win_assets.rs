use std::{cell::Cell, rc::Rc};
use wanted_round::win_assets::*;
const STICKY: &[u8] = include_bytes!("../assets/winfx/sticky.bin");
const LINE: &[u8] = include_bytes!("../assets/winfx/winline.bin");
const RAW: &[u8] = include_bytes!("fixtures/winfx/decoded-crc.u32le");
const GOLDEN: &[u8] = include_bytes!("fixtures/winfx/sticky-render-crc.u32le");
const PIXELS: usize = 466 * 466;
fn crc(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let mut c = !0u32;
    for b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = (c >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(c & 1));
        }
    }
    !c
}
fn expected(bytes: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap())
}
fn underlay(pattern: u32) -> Vec<u16> {
    (0..PIXELS)
        .map(|i| {
            let x = (i % 466) as u32;
            let y = (i / 466) as u32;
            if pattern == 0 {
                ((((x * 7 + y * 3) & 31) << 11)
                    | (((x * 5 + y * 11) & 63) << 5)
                    | ((x * 13 + y * 17) & 31)) as u16
            } else {
                (((x * 131 + y * 73 + 0x4e19) ^ ((x + y) * 917)) & 65535) as u16
            }
        })
        .collect()
}
#[test]
fn authentic_sticky_projection_matches_1286_independent_png_rasters() {
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let backgrounds = [underlay(0), underlay(1)];
    let mut pixels = vec![0; PIXELS];
    let mut case = 0;
    for i in 0..25 {
        let frame = player.decode(i, &mut compressed, &mut decoded).unwrap();
        for row in 0..5 {
            for column in 0..5 {
                for background in &backgrounds {
                    pixels.copy_from_slice(background);
                    assert!(frame.draw(
                        &mut pixels,
                        466,
                        466,
                        sticky_origin(column, row).unwrap(),
                        GRID,
                        255
                    ));
                    assert_eq!(
                        crc(pixels.iter().flat_map(|p| p.to_le_bytes())),
                        expected(GOLDEN, case),
                        "case{case}"
                    );
                    case += 1;
                }
            }
        }
    }
    for i in [0, 12, 24] {
        let frame = player.decode(i, &mut compressed, &mut decoded).unwrap();
        for opacity in [0, 1, 33, 100, 199, 255] {
            for background in &backgrounds {
                pixels.copy_from_slice(background);
                assert!(frame.draw(
                    &mut pixels,
                    466,
                    466,
                    sticky_origin(2, 2).unwrap(),
                    GRID,
                    opacity
                ));
                assert_eq!(
                    crc(pixels.iter().flat_map(|p| p.to_le_bytes())),
                    expected(GOLDEN, case),
                    "case{case}"
                );
                case += 1;
            }
        }
    }
    assert_eq!(case, 1286);
    assert_eq!(GOLDEN.len(), case * 4);
}
#[test]
fn all_original_projected_frames_and_native_line_rows_match_png_pixels() {
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut rgba = vec![0; 96 * 96 * 3];
    for i in 0..25 {
        let f = player.decode(i, &mut compressed, &mut decoded).unwrap();
        assert!(f.copy_rgb565a8(&mut rgba));
        assert_eq!(crc(rgba.iter().copied()), expected(RAW, i), "frame{i}");
    }
    let mut player = Player::open(SliceReader(LINE), &mut []).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut row = vec![0; player.max_decoded];
    let mut native = vec![];
    for y in 0..34 {
        let f = player.decode(y, &mut compressed, &mut row).unwrap();
        let mut pixels = vec![0; ROW_BYTES];
        assert!(f.copy_rgb565a8(&mut pixels));
        native.extend(pixels);
    }
    assert_eq!(crc(native), expected(RAW, 25));
    assert_eq!(RAW.len(), 26 * 4);
}
#[test]
fn source_loop_and_start_delay_boundaries_and_clipped_underlay_are_preserved() {
    assert_eq!(sticky_frame(0, false), None);
    assert_eq!(sticky_frame(99_999, false), None);
    for (time, frame) in [
        (100_000, 0),
        (133_333, 0),
        (133_334, 1),
        (933_333, 24),
        (933_334, 0),
        (1_766_667, 0),
    ] {
        assert_eq!(sticky_frame(time, false), Some(frame));
    }
    assert_eq!(sticky_frame(0, true), Some(0));
    assert_eq!(sticky_origin(5, 0), None);
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let frame = player.decode(0, &mut compressed, &mut decoded).unwrap();
    let original = underlay(1);
    let mut pixels = original.clone();
    let clip = Rect {
        left: 22,
        top: 17,
        right: 39,
        bottom: 28,
    };
    assert!(frame.draw(&mut pixels, 466, 466, [-20, -30], clip, 255));
    for i in 0..PIXELS {
        let x = (i % 466) as i32;
        let y = (i / 466) as i32;
        if !(22..39).contains(&x) || !(17..28).contains(&y) {
            assert_eq!(pixels[i], original[i]);
        }
    }
}
struct Counting<'a> {
    bytes: &'a [u8],
    reads: Rc<Cell<usize>>,
}
impl ReadAt for Counting<'_> {
    type Error = ();
    fn len(&self) -> u32 {
        self.bytes.len() as u32
    }
    fn read_exact_at(&mut self, offset: u32, target: &mut [u8]) -> Result<(), ()> {
        self.reads.set(self.reads.get() + 1);
        SliceReader(self.bytes).read_exact_at(offset, target)
    }
}
#[test]
fn native_winline_streams_two_rows_without_a_whole_texture_allocation() {
    let reads = Rc::new(Cell::new(0));
    let mut player = Player::open(
        Counting {
            bytes: LINE,
            reads: reads.clone(),
        },
        &mut [],
    )
    .unwrap();
    let mut cache_arena = vec![0; ROW_CACHE_BYTES];
    let mut cache = RowCache::new(&mut cache_arena).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    reads.set(0);
    let first = player
        .sample_line(0.5, 0.5, &mut compressed, &mut cache)
        .unwrap();
    assert!(first[3] > 0);
    assert_eq!(reads.get(), 2);
    for x in [0., 0.1, 0.9, 1.] {
        player
            .sample_line(x, 0.5, &mut compressed, &mut cache)
            .unwrap();
    }
    assert_eq!(reads.get(), 2);
    assert!(matches!(
        player.sample_line(f32::NAN, 0.5, &mut compressed, &mut cache),
        Err(Error::Bounds)
    ));
}
#[test]
fn source_shader_and_world_perpendicular_geometry_are_not_guessed_screen_lines() {
    let reveal = LinePose {
        progress: 0.25,
        direction: 1,
    };
    let hide = LinePose {
        progress: 0.25,
        direction: -1,
    };
    assert_eq!(reveal.alpha(0., 0.5), 1.);
    assert_eq!(reveal.alpha(1., 0.5), 0.);
    assert_eq!(hide.alpha(0., 0.5), 0.);
    assert_eq!(hide.alpha(1., 0.5), 1.);
    assert_eq!(
        LinePose {
            progress: 0.5,
            direction: 1
        }
        .alpha(0.5, 0.5),
        0.5
    );
    let segments = payline_segments([0, 1, 2, 3, 4]).unwrap();
    assert_eq!(segments.len(), 4);
    assert_eq!(segments[0][0], [111.0, 130.0]);
    assert_eq!(segments[3][1], [355.0, 350.0]);
    assert!(payline_segments([0, 1, 2, 3, 5]).is_none());
    let q = line_quad([111., 130.], [172., 350.]);
    // Source709×34, scale.7/reference512 and WORLD-space normal before
    // projection: anisotropic target axes must not use the screen normal.
    assert!((q.x_axis[0] - 59.1294921875).abs() < 0.00002);
    assert!((q.x_axis[1] - 213.25390625).abs() < 0.00002);
    assert!((q.y_axis[0] - (-10.311079545454543)).abs() < 0.00002);
    assert!((q.y_axis[1] - 2.8123046875).abs() < 0.00002);
}
#[test]
fn malformed_packs_and_undersized_caller_arenas_fail_before_drawing() {
    assert!(matches!(
        Player::open(SliceReader(STICKY), &mut []),
        Err(Error::Buffer)
    ));
    let mut bad = STICKY.to_vec();
    bad[0] = 0;
    assert!(matches!(
        Player::open(SliceReader(&bad), &mut [0; 13479]),
        Err(Error::Header)
    ));
    let mut bad = STICKY.to_vec();
    bad[64..68].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        Player::open(SliceReader(&bad), &mut [0; 13479]),
        Err(Error::Bounds)
    ));
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    assert!(matches!(
        player.decode(25, &mut [], &mut []),
        Err(Error::Bounds)
    ));
    assert!(matches!(
        player.decode(0, &mut [], &mut []),
        Err(Error::Buffer)
    ));
    assert!(RowCache::new(&mut [0; ROW_CACHE_BYTES - 1]).is_none());
}

#[test]
fn green_texture_shader_and_projected_quads_match_140_independent_png_rasters() {
    let expected_bytes = include_bytes!("fixtures/winfx/line-render-crc.u32le");
    let mut player = Player::open(SliceReader(LINE), &mut []).unwrap();
    let mut compressed = vec![0; 10574];
    let mut arena = vec![0; ROW_BYTES * 8];
    let mut cache = RowCache::new(&mut arena).unwrap();
    assert_eq!(cache.slots(), 8);
    let backgrounds = [underlay(0), underlay(1)];
    let mut pixels = vec![0; PIXELS];
    let mut case = 0;
    for dy in [0, 55, -55, 110, -110, 220, -220] {
        let y = if dy >= 0 { 130. } else { 350. };
        let p0 = [111., y];
        let p1 = [172., y + dy as f32];
        for direction in [1, -1] {
            for progress in [0., 0.25, 0.5, 0.75, 1.] {
                for background in &backgrounds {
                    pixels.copy_from_slice(background);
                    player
                        .draw_line_segment(
                            p0,
                            p1,
                            LinePose {
                                direction,
                                progress,
                            },
                            &mut pixels,
                            466,
                            466,
                            GRID,
                            &mut compressed,
                            &mut cache,
                        )
                        .unwrap();
                    assert_eq!(
                        crc(pixels.iter().flat_map(|p| p.to_le_bytes())),
                        expected(expected_bytes, case),
                        "line case{case} dy{dy} direction{direction} progress{progress}"
                    );
                    case += 1;
                }
            }
        }
    }
    assert_eq!(case, 140);
    assert_eq!(expected_bytes.len(), case * 4);
}

#[test]
fn a_checked_decoded_cache_can_be_reused_without_flash_or_lz4() {
    let reads = Rc::new(Cell::new(0));
    let mut dictionary = vec![0; STICKY_DICTIONARY_BYTES];
    let mut player = Player::open(
        Counting {
            bytes: STICKY,
            reads: reads.clone(),
        },
        &mut dictionary,
    )
    .unwrap();
    let mut compressed = vec![0; COMPRESSED_BYTES];
    let mut decoded = vec![0; STICKY_DECODED_BYTES];
    let mut first = vec![0; SIDE * SIDE * 3];
    assert!(
        player
            .decode(0, &mut compressed, &mut decoded)
            .unwrap()
            .copy_rgb565a8(&mut first)
    );
    let before = player.reader().reads.get();
    let count = player.decoded_len(0).unwrap();
    let cached = player.decoded_frame(0, &decoded[..count]).unwrap();
    let mut second = vec![0; SIDE * SIDE * 3];
    assert!(cached.copy_rgb565a8(&mut second));
    assert_eq!(first, second);
    assert_eq!(reads.get(), before);
    assert!(player.decoded_frame(0, &decoded[..count - 1]).is_err());
    assert!(player.decoded_frame(25, &decoded[..count]).is_err());
    decoded[..count].fill(0);
    assert!(player.decoded_frame(0, &decoded[..count]).is_err());
}

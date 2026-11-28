use wanted_train_row_probe::candidate::Error;
use wanted_round::{
    sticky_cache::{MAX_WORDS, MEMORY_BYTES},
    win_assets::*,
};
const STICKY: &[u8] = include_bytes!("../../../../../assets/winfx/sticky.bin");
const GOLDEN: &[u8] = include_bytes!("../../../../../tests/fixtures/winfx/sticky-render-crc.u32le");
const PIXELS: usize = 466 * 466;
const fn table() -> [u32; 256] {
    let mut t = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = (c >> 1) ^ (0xedb88320u32 & 0u32.wrapping_sub(c & 1));
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}
const CRC: [u32; 256] = table();
fn crc(pixels: &[u16]) -> u32 {
    let mut c = !0u32;
    for p in pixels {
        for b in p.to_le_bytes() {
            c = (c >> 8) ^ CRC[((c ^ u32::from(b)) & 255) as usize];
        }
    }
    !c
}
fn expected(i: usize) -> u32 {
    u32::from_le_bytes(GOLDEN[i * 4..i * 4 + 4].try_into().unwrap())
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
fn all1286_frozen_independent_png_rasters_match_the_staged_private_word_copy() {
    let mut dictionary = vec![0; STICKY_DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut packed = vec![0; COMPRESSED_BYTES];
    let mut decoded = vec![0; STICKY_DECODED_BYTES];
    let mut words = vec![0; MAX_WORDS];
    let mut cache = Cache::new(&mut words).unwrap();
    let mut staging_words = vec![0; MAX_WORDS];
    let mut staging = Cache::new(&mut staging_words).unwrap();
    let backgrounds = [underlay(0), underlay(1)];
    let mut pixels = vec![0; PIXELS];
    let mut case = 0;
    for index in 0..25 {
        let frame = player.decode(index, &mut packed, &mut decoded).unwrap();
        cache.populate(&frame).unwrap();
        assert_eq!(staging.copy_from(&cache).unwrap(), cache.words_used());
        for row in 0..5 {
            for column in 0..5 {
                for bg in &backgrounds {
                    pixels.copy_from_slice(bg);
                    staging
                        .draw(
                            &mut pixels,
                            466,
                            466,
                            sticky_origin(column, row).unwrap(),
                            GRID,
                            255,
                        )
                        .unwrap();
                    assert_eq!(crc(&pixels), expected(case), "case{case}");
                    case += 1;
                }
            }
        }
    }
    for index in [0, 12, 24] {
        let frame = player.decode(index, &mut packed, &mut decoded).unwrap();
        cache.populate(&frame).unwrap();
        assert_eq!(staging.copy_from(&cache).unwrap(), cache.words_used());
        for opacity in [0, 1, 33, 100, 199, 255] {
            for bg in &backgrounds {
                pixels.copy_from_slice(bg);
                staging
                    .draw(
                        &mut pixels,
                        466,
                        466,
                        sticky_origin(2, 2).unwrap(),
                        GRID,
                        opacity,
                    )
                    .unwrap();
                assert_eq!(crc(&pixels), expected(case), "case{case}");
                case += 1;
            }
        }
    }
    assert_eq!(case, 1286);
    assert_eq!(GOLDEN.len(), case * 4);
}
#[test]
fn all25_actual_frames_fit_the_frozen_maximum_and_half_opacity_matches_uncached_all_cells() {
    let mut dictionary = vec![0; STICKY_DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut packed = vec![0; COMPRESSED_BYTES];
    let mut decoded = vec![0; STICKY_DECODED_BYTES];
    let mut words = vec![0; MAX_WORDS];
    let mut cache = Cache::new(&mut words).unwrap();
    let bg = underlay(1);
    let (mut a, mut b) = (bg.clone(), bg.clone());
    let mut maximum = 0;
    for index in 0..25 {
        let frame = player.decode(index, &mut packed, &mut decoded).unwrap();
        let used = cache.populate(&frame).unwrap();
        maximum = maximum.max(used);
        assert_eq!(cache.words_used(), used);
        for row in 0..5 {
            for column in 0..5 {
                a.copy_from_slice(&bg);
                b.copy_from_slice(&bg);
                let origin = sticky_origin(column, row).unwrap();
                cache.draw(&mut a, 466, 466, origin, GRID, 128).unwrap();
                assert!(frame.draw(&mut b, 466, 466, origin, GRID, 128));
                assert_eq!(a, b, "frame{index} row{row} col{column}");
            }
        }
    }
    assert_eq!(maximum, 4485);
    assert_eq!(MAX_WORDS, maximum);
    assert_eq!(MEMORY_BYTES, 17940);
}
fn put32(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
}
fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}
fn literal(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0xf0];
    let mut n = raw.len() - 15;
    while n >= 255 {
        out.push(255);
        n -= 255;
    }
    out.push(n as u8);
    out.extend_from_slice(raw);
    out
}
fn pack(raws: Vec<Vec<u8>>) -> Vec<u8> {
    let chunks: Vec<_> = raws.iter().map(|r| literal(r)).collect();
    let mut out = vec![0; 64 + 25 * 12];
    out[..8].copy_from_slice(b"WAUTHFX1");
    put16(&mut out, 12, 1);
    put16(&mut out, 14, 1);
    put16(&mut out, 16, 96);
    put16(&mut out, 18, 96);
    put16(&mut out, 20, 30);
    put16(&mut out, 22, 25);
    put32(&mut out, 24, 64);
    put32(&mut out, 28, 364);
    put32(&mut out, 32, 0);
    put32(&mut out, 36, chunks.iter().map(Vec::len).max().unwrap());
    put32(&mut out, 40, raws.iter().map(Vec::len).max().unwrap());
    put32(&mut out, 56, 12);
    for i in 0..25 {
        let raw = &raws[i % raws.len()];
        let chunk = &chunks[i % chunks.len()];
        let offset = out.len();
        put32(&mut out, 64 + i * 12, offset);
        put32(&mut out, 68 + i * 12, chunk.len());
        put32(&mut out, 72 + i * 12, raw.len());
        out.extend_from_slice(chunk);
    }
    let bytes = out.len();
    put32(&mut out, 8, bytes);
    out
}
fn color_block(base: u16, variable_alpha: bool) -> Vec<u8> {
    let mut raw = Vec::new();
    for y in 0..96 {
        if y < 64 {
            raw.push(63);
            for x in 0..64 {
                let c = base.wrapping_add((y * 64 + x) as u16);
                raw.extend_from_slice(&c.to_le_bytes());
                raw.push(if variable_alpha {
                    [0, 1, 128, 254, 255][c as usize % 5]
                } else {
                    255
                });
            }
            raw.push(0x80 | 31);
        } else {
            raw.push(0x80 | 95);
        }
    }
    raw
}
#[test]
fn every_opaque_rgb565_value_roundtrips_without_color_changes_or_outside_writes() {
    let bytes = pack(
        (0..16)
            .map(|i| color_block((i * 4096) as u16, false))
            .collect(),
    );
    let mut player = Player::open(SliceReader(&bytes), &mut []).unwrap();
    let mut packed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut words = vec![0; MAX_WORDS];
    let mut cache = Cache::new(&mut words).unwrap();
    let mut pixels = vec![0xa5a5; 96 * 96];
    for index in 0..16 {
        pixels.fill(0xa5a5);
        let frame = player.decode(index, &mut packed, &mut decoded).unwrap();
        cache.populate(&frame).unwrap();
        assert_eq!(
            cache
                .draw(
                    &mut pixels,
                    96,
                    96,
                    [0, 0],
                    Rect {
                        left: 0,
                        top: 0,
                        right: 96,
                        bottom: 96
                    },
                    255
                )
                .unwrap(),
            4096
        );
        for y in 0..96 {
            for x in 0..96 {
                assert_eq!(
                    pixels[y * 96 + x],
                    if y < 64 && x < 64 {
                        (index * 4096 + y * 64 + x) as u16
                    } else {
                        0xa5a5
                    }
                );
            }
        }
    }
}
#[test]
fn variable_alpha_and_opacity_match_the_uncached_integer_oracle_for_all_rgb565_sources() {
    let bytes = pack(
        (0..16)
            .map(|i| color_block((i * 4096) as u16, true))
            .collect(),
    );
    let mut player = Player::open(SliceReader(&bytes), &mut []).unwrap();
    let mut packed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut words = vec![0; MAX_WORDS];
    let mut cache = Cache::new(&mut words).unwrap();
    let bg: Vec<u16> = (0..96 * 96)
        .map(|i| (i as u16).wrapping_mul(691).wrapping_add(0x718b))
        .collect();
    let (mut a, mut b) = (bg.clone(), bg.clone());
    for index in 0..16 {
        let frame = player.decode(index, &mut packed, &mut decoded).unwrap();
        cache.populate(&frame).unwrap();
        for opacity in [0, 1, 128, 254, 255] {
            for origin in [[0, 0], [-17, -21], [65, 74], [-95, 30], [96, 96]] {
                a.copy_from_slice(&bg);
                b.copy_from_slice(&bg);
                let clip = Rect {
                    left: 3,
                    top: 7,
                    right: 93,
                    bottom: 91,
                };
                cache.draw(&mut a, 96, 96, origin, clip, opacity).unwrap();
                assert!(frame.draw(&mut b, 96, 96, origin, clip, opacity));
                assert_eq!(a, b, "index{index} opacity{opacity} origin{origin:?}");
            }
        }
    }
}
#[test]
fn malformed_capacity_and_destination_fail_without_publishing_a_partial_or_stale_cache() {
    let mut short = vec![0; MAX_WORDS - 1];
    assert!(Cache::new(&mut short).is_none());
    let mut words = vec![0; MAX_WORDS];
    let mut cache = Cache::new(&mut words).unwrap();
    let mut pixels = vec![0x35a9; 96 * 96];
    let clip = Rect {
        left: 0,
        top: 0,
        right: 96,
        bottom: 96,
    };
    assert_eq!(
        cache.draw(&mut pixels, 96, 96, [0, 0], clip, 255),
        Err(Error::NotReady)
    );
    let bytes = pack(vec![color_block(0, false)]);
    let mut player = Player::open(SliceReader(&bytes), &mut []).unwrap();
    let mut packed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut frame = player.decode(0, &mut packed, &mut decoded).unwrap();
    cache.populate(&frame).unwrap();
    assert_eq!(
        cache.draw(&mut pixels, 0, 96, [0, 0], clip, 255),
        Err(Error::Destination)
    );
    assert_eq!(
        cache.draw(&mut pixels, 96, 97, [0, 0], clip, 255),
        Err(Error::Destination)
    );
    let before = pixels.clone();
    assert_eq!(
        cache.draw(&mut pixels, 96, 96, [i32::MAX, i32::MIN], clip, 255),
        Ok(0)
    );
    assert_eq!(pixels, before);
    frame.width = 95;
    assert_eq!(cache.populate(&frame), Err(Error::Frame));
    assert!(!cache.is_ready());
    assert_eq!(cache.words_used(), 0);
    let mut raw = Vec::new();
    for _ in 0..96 {
        raw.push(95);
        for _ in 0..96 {
            raw.extend_from_slice(&[0xff, 0xff, 255]);
        }
    }
    let bytes = pack(vec![raw]);
    let mut player = Player::open(SliceReader(&bytes), &mut []).unwrap();
    let mut packed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let frame = player.decode(0, &mut packed, &mut decoded).unwrap();
    assert_eq!(cache.populate(&frame), Err(Error::Capacity));
    assert!(!cache.is_ready());
    assert_eq!(
        cache.draw(&mut pixels, 96, 96, [0, 0], clip, 255),
        Err(Error::NotReady)
    );
}

#[test]
fn one_cache_preserves_mixed_frame_overlaps_in_the_callers_cell_order() {
    let mut dictionary = vec![0; STICKY_DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut packed = vec![0; COMPRESSED_BYTES];
    let mut decoded = vec![0; STICKY_DECODED_BYTES];
    let mut words = vec![0; MAX_WORDS];
    let mut cache = Cache::new(&mut words).unwrap();
    let mut cached = underlay(0);
    let mut direct = cached.clone();
    for (frame, column, row) in [
        (0, 1, 1),
        (12, 2, 1),
        (0, 1, 2),
        (24, 2, 2),
        (12, 3, 2),
        (0, 2, 3),
    ] {
        let view = player.decode(frame, &mut packed, &mut decoded).unwrap();
        cache.populate(&view).unwrap();
        let origin = sticky_origin(column, row).unwrap();
        cache
            .draw(&mut cached, 466, 466, origin, GRID, 255)
            .unwrap();
        view.draw(&mut direct, 466, 466, origin, GRID, 255);
    }
    assert_eq!(cached, direct);
}

#[test]
fn staging_copy_keeps_its_pixels_after_the_source_is_repopulated_or_invalidated() {
    let mut dictionary = vec![0; STICKY_DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut packed = vec![0; COMPRESSED_BYTES];
    let mut decoded = vec![0; STICKY_DECODED_BYTES];
    let (mut source_words, mut staged_words) = (vec![0; MAX_WORDS], vec![0; MAX_WORDS]);
    let mut source = Cache::new(&mut source_words).unwrap();
    let mut staged = Cache::new(&mut staged_words).unwrap();
    let frame = player.decode(0, &mut packed, &mut decoded).unwrap();
    source.populate(&frame).unwrap();
    staged.copy_from(&source).unwrap();
    let old_words = staged.words_used();
    let mut next = player.decode(12, &mut packed, &mut decoded).unwrap();
    source.populate(&next).unwrap();
    let mut source_pixels = underlay(0);
    source
        .draw(
            &mut source_pixels,
            466,
            466,
            sticky_origin(2, 2).unwrap(),
            GRID,
            255,
        )
        .unwrap();
    assert_eq!(crc(&source_pixels), expected((12 * 25 + 12) * 2));
    next.width = 95;
    assert_eq!(source.populate(&next), Err(Error::Frame));
    assert!(!source.is_ready());
    assert!(staged.is_ready());
    assert_eq!(staged.words_used(), old_words);
    let mut staged_pixels = underlay(0);
    staged
        .draw(
            &mut staged_pixels,
            466,
            466,
            sticky_origin(2, 2).unwrap(),
            GRID,
            255,
        )
        .unwrap();
    assert_eq!(crc(&staged_pixels), expected(12 * 2));
}
#[test]
fn copying_an_unready_source_invalidates_the_destination_instead_of_reusing_stale_art() {
    let mut dictionary = vec![0; STICKY_DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut packed = vec![0; COMPRESSED_BYTES];
    let mut decoded = vec![0; STICKY_DECODED_BYTES];
    let (mut source_words, mut staged_words) = (vec![0; MAX_WORDS], vec![0; MAX_WORDS]);
    let source = Cache::new(&mut source_words).unwrap();
    let mut staged = Cache::new(&mut staged_words).unwrap();
    let frame = player.decode(1, &mut packed, &mut decoded).unwrap();
    staged.populate(&frame).unwrap();
    assert!(staged.is_ready());
    assert_eq!(staged.copy_from(&source), Err(Error::NotReady));
    assert!(!staged.is_ready());
    assert_eq!(staged.words_used(), 0);
    assert!(!source.is_ready());
    let mut pixels = underlay(0);
    let before = pixels.clone();
    assert_eq!(
        staged.draw(
            &mut pixels,
            466,
            466,
            sticky_origin(2, 2).unwrap(),
            GRID,
            255
        ),
        Err(Error::NotReady)
    );
    assert_eq!(pixels, before);
}
#[test]
fn a_ready_empty_frame_copies_as_ready_without_reading_or_drawing_old_words() {
    let bytes = pack(vec![vec![0x80 | 95; 96]]);
    let mut player = Player::open(SliceReader(&bytes), &mut []).unwrap();
    let mut packed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let frame = player.decode(0, &mut packed, &mut decoded).unwrap();
    let (mut source_words, mut staged_words) =
        (vec![0xa5a5a5a5; MAX_WORDS], vec![0xdeadbeef; MAX_WORDS]);
    let mut source = Cache::new(&mut source_words).unwrap();
    let mut staged = Cache::new(&mut staged_words).unwrap();
    assert_eq!(source.populate(&frame), Ok(0));
    assert!(source.is_ready());
    assert_eq!(staged.copy_from(&source), Ok(0));
    assert!(staged.is_ready());
    assert_eq!(staged.words_used(), 0);
    let mut pixels = underlay(1);
    let before = pixels.clone();
    assert_eq!(
        staged.draw(
            &mut pixels,
            466,
            466,
            sticky_origin(2, 2).unwrap(),
            GRID,
            255
        ),
        Ok(0)
    );
    assert_eq!(pixels, before);
}

struct Cache<'a> {
    inner: wanted_train_row_probe::candidate::Cache<'a>,
    scratch: core::cell::RefCell<[u16; 96]>,
}
impl<'a> Cache<'a> {
    fn new(words: &'a mut [u32]) -> Option<Self> {
        Some(Self { inner: wanted_train_row_probe::candidate::Cache::new(words)?, scratch: core::cell::RefCell::new([0; 96]) })
    }
    fn populate(&mut self, frame: &Frame<'_>) -> Result<usize, wanted_train_row_probe::candidate::Error> { self.inner.populate(frame) }
    fn copy_from(&mut self, other: &Self) -> Result<usize, wanted_train_row_probe::candidate::Error> { self.inner.copy_from(&other.inner) }
    fn is_ready(&self) -> bool { self.inner.is_ready() }
    fn words_used(&self) -> usize { self.inner.words_used() }
    fn draw(&self, dst: &mut [u16], stride: usize, height: usize, origin: [i32;2], clip: Rect, opacity:u8) -> Result<usize, wanted_train_row_probe::candidate::Error> {
        self.inner.draw_staged_rows(dst, stride, height, origin, clip, opacity, &mut self.scratch.borrow_mut())
    }
}

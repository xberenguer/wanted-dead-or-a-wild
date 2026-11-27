//! Synthetic codec/fault oracles are not shipped as production art.
//! The LZ4 encoder here emits independent literal-only blocks; restored values
//! and CRCs are generated separately from the production decoder/filter code.
use feature_intro::{Error, HEIGHT, WIDTH};
use wanted_round::{feature_intro, game, render};
const N: usize = WIDTH * HEIGHT;
fn crc(bytes: &[u8]) -> u32 {
    // Independent reflected CRC32/ISO-HDLC bit-at-a-time oracle.
    let mut c = !0u32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xedb88320
            } else {
                c >> 1
            };
        }
    }
    !c
}
fn put32(b: &mut [u8], i: usize, v: u32) {
    b[i..i + 4].copy_from_slice(&v.to_le_bytes());
}
fn put16(b: &mut [u8], i: usize, v: u16) {
    b[i..i + 2].copy_from_slice(&v.to_le_bytes());
}
fn literal_lz4(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![(raw.len().min(15) as u8) << 4];
    if raw.len() >= 15 {
        let mut n = raw.len() - 15;
        while n >= 255 {
            out.push(255);
            n -= 255;
        }
        out.push(n as u8);
    }
    out.extend_from_slice(raw);
    out
}
fn stamp_file(bytes: &mut [u8]) {
    let c = crc(&bytes[64..]);
    put32(bytes, 28, c);
}
fn pixels() -> Vec<u16> {
    (0..N).map(|i| i as u16).collect()
}
fn bytes(pixels: &[u16]) -> Vec<u8> {
    pixels.iter().flat_map(|p| p.to_le_bytes()).collect()
}
fn pack(filters: impl Fn(usize) -> u8) -> (Vec<u8>, Vec<u16>) {
    let image = pixels();
    let raw = bytes(&image);
    let mut out = vec![0; 1008];
    out[..8].copy_from_slice(b"WFSPL001");
    put16(&mut out, 12, 466);
    put16(&mut out, 14, 466);
    put16(&mut out, 16, 59);
    out[18] = 2;
    out[19] = 8;
    put32(&mut out, 20, 1008);
    put32(&mut out, 24, crc(&raw));
    for block in 0..59 {
        let y = block * 8;
        let rows = (466 - y).min(8);
        let source = &image[y * 466..(y + rows) * 466];
        let filter = filters(block);
        let mut words = source.to_vec();
        // Compute XOR independently by indexing the original row, so a
        // decoder that accidentally carries the predictor between rows fails.
        if filter == 2 {
            for row in 0..rows {
                for x in 0..466 {
                    let at = row * 466 + x;
                    words[at] = source[at] ^ if x == 0 { 0 } else { source[at - 1] };
                }
            }
        }
        let transformed = if filter == 0 {
            bytes(&words)
        } else {
            words
                .iter()
                .map(|v| *v as u8)
                .chain(words.iter().map(|v| (*v >> 8) as u8))
                .collect()
        };
        let encoded = literal_lz4(&transformed);
        let at = 64 + block * 16;
        let offset = out.len();
        put32(&mut out, at, offset as u32);
        put32(&mut out, at + 4, encoded.len() as u32);
        put16(&mut out, at + 8, transformed.len() as u16);
        out[at + 10] = rows as u8;
        out[at + 11] = filter;
        put32(&mut out, at + 12, crc(&bytes(source)));
        out.extend_from_slice(&encoded);
    }
    let len = out.len() as u32;
    put32(&mut out, 8, len);
    stamp_file(&mut out);
    (out, image)
}
fn assert_error(bytes: &[u8], expected: Error) {
    assert!(
        matches!(feature_intro::Pack::open(bytes),Err(e)if e==expected),
        "expected {expected:?}"
    );
}
#[test]
fn all_filters_restore_every565_value_and_last_partial_block_exactly() {
    for filter in 0..3 {
        let (packed, expected) = pack(|_| filter);
        let p = feature_intro::Pack::open(&packed).unwrap();
        assert_eq!(p.mode(), game::Mode::Duel);
        assert_eq!(p.header().width, 466);
        assert_eq!(p.header().height, 466);
        assert_eq!(p.header().block_count, 59);
        assert_eq!(p.header().max_rows, 8);
        assert_eq!(p.file_len(), packed.len());
        assert_eq!(&p.header_bytes()[..], &packed[..64]);
        let mut got = vec![0x5aa5; N + 2];
        let output: &mut [u16; N] = (&mut got[1..N + 1]).try_into().unwrap();
        p.draw(output).unwrap();
        assert_eq!(output, &expected[..]);
        assert_eq!(got[0], 0x5aa5);
        assert_eq!(got[N + 1], 0x5aa5);
    }
}
#[test]
fn mixed_block_filters_and_audio_poll_match_no_poll_with_bounded_callbacks() {
    let (packed, expected) = pack(|i| (i % 3) as u8);
    let mut open_polls = 0;
    let p = feature_intro::Pack::open_with_poll(&packed, || open_polls += 1).unwrap();
    assert_eq!(open_polls, (packed.len() - 64).div_ceil(4096) + 59);
    let mut got: Box<[u16; N]> = vec![0; N].into_boxed_slice().try_into().unwrap();
    let mut polls = 0;
    p.draw_with_poll(&mut got, || polls += 1).unwrap();
    assert_eq!(polls, 59);
    assert_eq!(&got[..], expected);
    let mut bad = packed.clone();
    bad[0] ^= 1;
    let mut failed_polls = 0;
    assert!(feature_intro::Pack::open_with_poll(&bad, || failed_polls += 1).is_err());
    assert_eq!(failed_polls, 0);
}
#[test]
fn exact_full_plate_uses_the_existing_canvas_circle_mask_after_copy() {
    let (packed, expected) = pack(|_| 0);
    let p = feature_intro::Pack::open(&packed).unwrap();
    let mut got: Box<[u16; N]> = vec![0x55aa; N].into_boxed_slice().try_into().unwrap();
    p.draw(&mut got).unwrap();
    assert_eq!(&got[..], expected);
    render::Canvas {
        pixels: &mut got,
        data: &[],
        sprites: None,
    }
    .mask_round_panel();
    for y in 0..466 {
        for x in 0..466 {
            let dx = x as i32 - 233;
            let dy = y as i32 - 233;
            assert_eq!(
                got[y * 466 + x],
                if dx * dx + dy * dy <= 233 * 233 {
                    expected[y * 466 + x]
                } else {
                    0
                },
                "{x},{y}"
            );
        }
    }
}
#[test]
fn every_truncation_and_header_identity_or_reserved_mutation_is_rejected() {
    let (packed, _) = pack(|_| 0);
    for len in 0..packed.len() {
        assert!(
            feature_intro::Pack::open(&packed[..len]).is_err(),
            "truncated {len}"
        );
    }
    for at in 0..8 {
        let mut b = packed.clone();
        b[at] ^= 1;
        assert_error(&b, Error::Magic);
    }
    for at in [12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23] {
        let mut b = packed.clone();
        b[at] ^= 1;
        assert_error(&b, Error::Geometry);
    }
    for at in 32..64 {
        let mut b = packed.clone();
        b[at] = 1;
        assert_error(&b, Error::Reserved);
    }
    let mut b = packed.clone();
    b[18] = 1;
    assert_error(&b, Error::Mode);
    let mut b = packed.clone();
    put32(&mut b, 8, u32::MAX);
    assert_error(&b, Error::Length);
    let mut b = packed.clone();
    put32(&mut b, 8, 1008);
    assert_error(&b, Error::Length);
    let mut b = packed.clone();
    b.push(0);
    assert_error(&b, Error::Length);
}
#[test]
fn directory_bounds_overlap_gap_flags_and_decoded_shapes_fail_before_lz4() {
    let (packed, _) = pack(|_| 0);
    for value in [0, 1007, 1009, u32::MAX] {
        let mut b = packed.clone();
        put32(&mut b, 64, value);
        assert_error(&b, Error::Bounds);
    }
    for value in [0, u32::MAX] {
        let mut b = packed.clone();
        put32(&mut b, 68, value);
        assert_error(&b, Error::Bounds);
    }
    for value in [0, 7454, 7458, u16::MAX] {
        let mut b = packed.clone();
        put16(&mut b, 72, value);
        assert_error(&b, Error::Block);
    }
    for value in [0, 7, 9, 255] {
        let mut b = packed.clone();
        b[74] = value;
        assert_error(&b, Error::Block);
    }
    for value in [3, 4, 255] {
        let mut b = packed.clone();
        b[75] = value;
        assert_error(&b, Error::Block);
    }
    let mut b = packed.clone();
    b[64 + 58 * 16 + 10] = 8;
    assert_error(&b, Error::Block);
    // Fully table-accounted trailing bytes are still rejected by the canonical end.
    let mut b = packed.clone();
    b.push(0);
    let n = b.len();
    put32(&mut b, 8, n as u32);
    assert_error(&b, Error::Bounds);
    let mut b = packed.clone();
    let first = b[64..80].to_vec();
    let second = b[80..96].to_vec();
    b[64..80].copy_from_slice(&second);
    b[80..96].copy_from_slice(&first);
    assert_error(&b, Error::Bounds);
}
#[test]
fn compressed_crc_decoded_crc_and_full_frame_crc_are_separate_checks() {
    let (packed, _) = pack(|i| (i % 3) as u8);
    let mut b = packed.clone();
    b[28] ^= 1;
    assert_error(&b, Error::FileCrc);
    let mut b = packed.clone();
    let n = b.len();
    b[n - 1] ^= 1;
    assert_error(&b, Error::FileCrc);
    let mut b = packed.clone();
    put32(&mut b, 76, 0);
    stamp_file(&mut b);
    assert_error(&b, Error::BlockCrc);
    let mut b = packed.clone();
    b[24] ^= 1;
    assert_error(&b, Error::FrameCrc);
    let mut b = packed.clone();
    b[1008] = 0;
    stamp_file(&mut b);
    assert_error(&b, Error::Lz4);
    // A valid literal-only stream producing too few bytes is not accepted.
    let mut b = packed.clone();
    let first_len = u32::from_le_bytes(b[68..72].try_into().unwrap()) as usize;
    let short_raw = bytes(&pixels()[..8 * 466]);
    let encoded = literal_lz4(&short_raw[..short_raw.len() - 2]);
    let removed = first_len - encoded.len();
    b.splice(1008..1008 + first_len, encoded.iter().copied());
    put32(&mut b, 68, encoded.len() as u32);
    for index in 1..59 {
        let at = 64 + index * 16;
        let old = u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        put32(&mut b, at, old - removed as u32);
    }
    let n = b.len();
    put32(&mut b, 8, n as u32);
    stamp_file(&mut b);
    assert_error(&b, Error::Lz4);
}

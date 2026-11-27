//! Production public-API checks against compact independently generated oracles.
//! CI needs only this repository, with no work directory or private test module.
use std::cell::Cell;
use wanted_round::{
    body_player::{self as body, Player, Rate, ReadAt, Rect, SliceReader, Winner},
    numeric_overlay::{self as numeric, DrawParams, GlyphCache, NumericPlayer},
};

#[path = "fixtures/vs/source.rs"]
mod source;
const BODY: &[u8] = include_bytes!("../assets/vs/body.bin");
const METADATA: &[u8] = include_bytes!("../assets/vs/metadata.bin");
const GLYPHS: &[u8] = include_bytes!("../assets/vs/glyphs.bin");
const BODY_CRC: &[u8] = include_bytes!("fixtures/vs/body-crc.u32le");
const BODY_LENGTHS: &[u8] = include_bytes!("fixtures/vs/body-lengths.u16le");
const TIMELINE: &[u8] = include_bytes!("fixtures/vs/body-timeline.u16le");
const NUMERIC: &[u8] = include_bytes!("fixtures/vs/numeric-delta.bin");

#[test]
fn held_frame_cache_and_cleanup_opacity_preserve_the_underlay_and_endpoints() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    let clip = player.clip_for(2, Winner::Bottom).unwrap();
    let selected = player
        .at_time(clip, u64::from(body::DURATION_US), Rate::NORMAL)
        .unwrap();
    let mut compressed = vec![0; body::MAX_COMPRESSED_BYTES];
    let mut decoded = vec![0; body::MAX_RLE_BYTES];
    let rle = player
        .decode(selected, &mut compressed, &mut decoded)
        .unwrap()
        .rle()
        .to_vec();
    assert!(
        player
            .cached_frame(selected.frame_id, &rle[..rle.len() - 1])
            .is_err()
    );
    assert!(player.cached_frame(u16::MAX, &rle).is_err());
    let cached = player.cached_frame(selected.frame_id, &rle).unwrap();
    let matte = 0x632cu16;
    let mut opaque = vec![matte; 466 * 466];
    let mut zero = opaque.clone();
    let mut half = opaque.clone();
    cached
        .blit_rgb565_alpha(&mut zero, 466, 466, 158, 103, body::GRID, 0)
        .unwrap();
    cached
        .blit_rgb565_alpha(&mut half, 466, 466, 158, 103, body::GRID, 128)
        .unwrap();
    cached
        .blit_rgb565(&mut opaque, 466, 466, 158, 103, body::GRID)
        .unwrap();
    assert!(zero.iter().all(|&pixel| pixel == matte));
    assert!(opaque.iter().any(|&pixel| pixel != matte));
    for (index, (&end, &middle)) in opaque.iter().zip(&half).enumerate() {
        let x = index % 466;
        let y = index / 466;
        if !(80..385).contains(&x) || !(103..378).contains(&y) {
            assert_eq!(middle, matte);
        }
        for (shift, mask) in [(11, 31), (5, 63), (0, 31)] {
            let from = ((matte >> shift) & mask) as f64;
            let to = ((end >> shift) & mask) as f64;
            let got = ((middle >> shift) & mask) as f64;
            let expected = from + (to - from) * (128.0 / 255.0);
            assert!((got - expected).abs() <= 0.501);
        }
    }
}

const fn crc_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut value = i as u32;
        let mut bit = 0;
        while bit < 8 {
            value = (value >> 1) ^ (0xedb88320u32 & 0u32.wrapping_sub(value & 1));
            bit += 1;
        }
        table[i] = value;
        i += 1;
    }
    table
}
fn crc(bytes: impl IntoIterator<Item = u8>) -> u32 {
    const TABLE: [u32; 256] = crc_table();
    !bytes.into_iter().fold(!0u32, |value, byte| {
        (value >> 8) ^ TABLE[((value as u8) ^ byte) as usize]
    })
}
fn u16at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
}
fn u32at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn clip<R: ReadAt>(player: &Player<'_, R>, source_index: usize) -> u8 {
    let (name, row, top) = source::SOURCE_CLIPS[source_index];
    let index = player
        .clip_for(row, if top { Winner::Top } else { Winner::Bottom })
        .unwrap();
    assert_eq!(player.clips()[index as usize].name(), name);
    index
}
fn local_grid() -> Rect {
    Rect {
        left: 0,
        top: 0,
        right: 305,
        bottom: 275,
    }
}

#[test]
fn every_production_body_block_matches_independent_uncompressed_source_crc() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    assert_eq!(player.unique_frames(), 1300);
    assert_eq!(BODY_CRC.len(), 1300 * 4);
    assert_eq!(BODY_LENGTHS.len(), 1300 * 2);
    let mut compressed = vec![0; body::MAX_COMPRESSED_BYTES];
    let mut rle = vec![0; body::MAX_RLE_BYTES];
    for id in 0..1300 {
        let frame = player.decode_id(id, &mut compressed, &mut rle).unwrap();
        assert_eq!(
            frame.rle().len(),
            usize::from(u16at(BODY_LENGTHS, id as usize * 2))
        );
        assert_eq!(
            crc(frame.rle().iter().copied()),
            u32at(BODY_CRC, id as usize * 4),
            "body block{id}"
        );
        assert_eq!(
            crc(frame.palette().iter().flat_map(|pixel| pixel.to_le_bytes())),
            source::PALETTE_CRC
        );
    }
}

#[test]
fn all_original_clip_timelines_and_terminal_rate_gates_are_retained() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    assert_eq!(TIMELINE.len(), 1640 * 2);
    for ci in 0..10 {
        let index = clip(&player, ci);
        for sample in 0..164 {
            let selected = player.at_index(index, sample).unwrap();
            assert_eq!(
                selected.frame_id,
                u16at(TIMELINE, (ci * 164 + sample as usize) * 2)
            );
            assert_eq!(selected.finished, sample == 163);
        }
        for (rate, deadline) in [
            (Rate::NORMAL, 4_633_300),
            (Rate::TURBO, 926_660),
            (Rate::SUPER_TURBO, 9_267),
        ] {
            assert!(!player.at_time(index, deadline - 1, rate).unwrap().finished);
            let final_frame = player.at_time(index, deadline, rate).unwrap();
            assert!(final_frame.finished);
            assert_eq!(final_frame.sample_index, 163);
            assert_eq!(final_frame.source_time_us, body::DURATION_US);
            assert_eq!(
                player.at_time(index, u64::MAX, rate).unwrap().frame_id,
                final_frame.frame_id
            );
        }
    }
    assert!(Rate::new(0, 1).is_none());
    assert!(Rate::new(1, 0).is_none());
    assert!(player.at_index(10, 0).is_err());
    assert!(player.at_index(0, 164).is_err());
}

#[test]
fn all_26_glyphs_decode_through_public_draw_into_the_caller_owned_cache() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut body = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    let mut player =
        NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), body.clips()).unwrap();
    let mut compressed = vec![0; numeric::MAX_COMPRESSED_GLYPH_BYTES];
    let mut destination = [0u16];
    for &(value, light, length, checksum, ci, sample) in source::GLYPHS {
        let info = player
            .glyphs()
            .iter()
            .find(|g| g.value == value && g.light == light)
            .unwrap();
        assert_eq!(
            usize::from(info.width) * usize::from(info.height) * 3,
            length
        );
        let selection = body.at_index(clip(&body, ci as usize), sample).unwrap();
        let mut arena = vec![0; numeric::MAX_CACHED_GLYPH_BYTES];
        {
            let mut cache = GlyphCache::<1>::new(&mut arena).unwrap();
            // An empty destination clip still loads the actual source anchor's
            // glyph through public draw; the last active original layer is the
            // independently recorded regular/light probe in this fixture.
            let stats = player
                .draw(
                    selection,
                    DrawParams {
                        winner_value: value,
                        opponent_value: value,
                        origin_x: 0,
                        origin_y: 0,
                        opacity: 255,
                        clip: Rect {
                            left: 0,
                            top: 0,
                            right: 0,
                            bottom: 0,
                        },
                    },
                    &mut destination,
                    1,
                    1,
                    &mut compressed,
                    &mut cache,
                )
                .unwrap();
            assert!(stats.glyph_decodes > 0);
        }
        assert_eq!(
            crc(arena[..length / 3 * 4].chunks_exact(4).flat_map(|p| {
                let c = (u16::from(p[0] >> 3) << 11)
                    | (u16::from(p[1] >> 2) << 5)
                    | u16::from(p[2] >> 3);
                [c as u8, (c >> 8) as u8, p[3]]
            })),
            checksum,
            "value{value} light{light}"
        );
    }
}

#[test]
fn body_overscan_crosses_columns_but_obeys_the_overall_grid_clip() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut player = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    let mut compressed = vec![0; body::MAX_COMPRESSED_BYTES];
    let mut rle = vec![0; body::MAX_RLE_BYTES];
    let frame = player
        .decode_id(source::OVERSCAN_FRAME, &mut compressed, &mut rle)
        .unwrap();
    let mut pixels = vec![0x1248; 466 * 466];
    let painted = frame
        .blit_rgb565(
            &mut pixels,
            466,
            466,
            202 + body::BODY_X_OFFSET,
            103,
            body::GRID,
        )
        .unwrap();
    assert!(painted > 0);
    let mut crossed = 0;
    for y in 0..466 {
        for x in 0..466 {
            if x < 80 || x >= 385 || y < 103 || y >= 378 {
                assert_eq!(pixels[y * 466 + x], 0x1248);
            } else if (x < 202 || x >= 263) && pixels[y * 466 + x] != 0x1248 {
                crossed += 1;
            }
        }
    }
    assert!(crossed > 0, "a per-column clip removed authored overscan");
    assert!(
        frame
            .blit_rgb565(&mut pixels, 0, 466, 0, 0, body::GRID)
            .is_err()
    );
    assert!(
        frame
            .blit_rgb565(&mut pixels, 466, 466, i32::MIN, i32::MAX, body::GRID)
            .is_ok()
    );
}

struct ChangingReader<'a> {
    bytes: &'a [u8],
    corrupt: &'a Cell<bool>,
}
impl ReadAt for ChangingReader<'_> {
    type Error = ();
    fn len(&self) -> u32 {
        self.bytes.len() as u32
    }
    fn read_exact_at(&mut self, offset: u32, dst: &mut [u8]) -> Result<(), ()> {
        SliceReader(self.bytes).read_exact_at(offset, dst)?;
        if self.corrupt.get() && offset == u32at(self.bytes, 32) && dst.len() == 12 {
            dst[..4].copy_from_slice(&0u32.to_le_bytes()); // Descriptor moved into header.
        }
        Ok(())
    }
}

#[test]
fn malformed_external_assets_and_forged_selections_fail_before_blitting() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    assert!(Player::open(SliceReader(&BODY[..63]), &mut dictionary).is_err());
    assert!(Player::open(SliceReader(&BODY[..BODY.len() - 1]), &mut dictionary).is_err());
    assert!(
        Player::open(
            SliceReader(BODY),
            &mut dictionary[..body::DICTIONARY_BYTES - 1]
        )
        .is_err()
    );
    let corrupted = Cell::new(false);
    let mut player = Player::open(
        ChangingReader {
            bytes: BODY,
            corrupt: &corrupted,
        },
        &mut dictionary,
    )
    .unwrap();
    let mut compressed = vec![0; body::MAX_COMPRESSED_BYTES];
    let mut rle = vec![0; body::MAX_RLE_BYTES];
    let selection = player.at_index(0, 0).unwrap();
    let mut forged = selection;
    forged.frame_id = (selection.frame_id + 1) % player.unique_frames();
    assert!(matches!(
        player.decode(forged, &mut compressed, &mut rle),
        Err(body::Error::Format(body::FormatError::Frame))
    ));
    corrupted.set(true);
    assert!(matches!(
        player.decode_id(0, &mut compressed, &mut rle),
        Err(body::Error::Format(body::FormatError::Frame))
    ));
    assert!(player.cached_frame(0, &[0]).is_err());
}

fn expanded(color: u16) -> [u32; 3] {
    [
        u32::from(color >> 11) * 255 / 31,
        u32::from((color >> 5) & 63) * 255 / 63,
        u32::from(color & 31) * 255 / 31,
    ]
}

#[test]
fn numeric_80_independent_canvas_goldens_preserve_source_blend_and_draw_order() {
    assert_eq!(&NUMERIC[..8], b"VSNGOLD1");
    assert_eq!(u16at(NUMERIC, 8), 80);
    let mut at = 10;
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut body = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    let mut numeric =
        NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), body.clips()).unwrap();
    let mut compressed_body = vec![0; body::MAX_COMPRESSED_BYTES];
    let mut rle = vec![0; body::MAX_RLE_BYTES];
    let mut compressed_glyph = vec![0; numeric::MAX_COMPRESSED_GLYPH_BYTES];
    let mut arena = vec![0; 4 * numeric::MAX_CACHED_GLYPH_BYTES];
    let mut cache = GlyphCache::<4>::new(&mut arena).unwrap();
    let (mut actual_error, mut wrong_normal, mut wrong_reverse, mut mask_pixels) =
        (0u64, 0u64, 0u64, 0u64);
    for _ in 0..80 {
        let source_clip = NUMERIC[at] as usize;
        let sample = u16::from(NUMERIC[at + 1]);
        let background = u16at(NUMERIC, at + 2);
        let runs = u16at(NUMERIC, at + 4);
        let underlay_crc = u32at(NUMERIC, at + 6);
        wrong_normal += u64::from(u32at(NUMERIC, at + 10));
        wrong_reverse += u64::from(u32at(NUMERIC, at + 14));
        mask_pixels += u64::from(u32at(NUMERIC, at + 18));
        at += 22;
        let selection = body.at_index(clip(&body, source_clip), sample).unwrap();
        let frame = body
            .decode(selection, &mut compressed_body, &mut rle)
            .unwrap();
        let mut actual = vec![background; 305 * 275];
        frame
            .blit_rgb565(
                &mut actual,
                305,
                275,
                122 + body::BODY_X_OFFSET,
                0,
                local_grid(),
            )
            .unwrap();
        assert_eq!(
            crc(actual.iter().flat_map(|p| p.to_le_bytes())),
            underlay_crc
        );
        let mut expected = actual.clone();
        for _ in 0..runs {
            let start = u32at(NUMERIC, at) as usize;
            let count = usize::from(u16at(NUMERIC, at + 4));
            at += 6;
            for destination in &mut expected[start..start + count] {
                *destination = u16at(NUMERIC, at);
                at += 2;
            }
        }
        numeric
            .draw(
                selection,
                DrawParams {
                    winner_value: 100,
                    opponent_value: 2,
                    origin_x: 122,
                    origin_y: 0,
                    opacity: 255,
                    clip: local_grid(),
                },
                &mut actual,
                305,
                275,
                &mut compressed_glyph,
                &mut cache,
            )
            .unwrap();
        for (&a, &e) in actual.iter().zip(&expected) {
            let a = expanded(a);
            let e = expanded(e);
            actual_error += a
                .into_iter()
                .zip(e)
                .map(|(a, e)| u64::from(a.abs_diff(e)))
                .sum::<u64>();
        }
    }
    assert_eq!(at, NUMERIC.len());
    let mae = actual_error as f64 / (mask_pixels * 3) as f64;
    println!(
        "80 source numeric composites: RGB MAE {mae:.6}; incorrect normal blend {:.6}; incorrect reverse order {:.6}",
        wrong_normal as f64 / (mask_pixels * 3) as f64,
        wrong_reverse as f64 / (mask_pixels * 3) as f64
    );
    // Source Canvas keeps8-bit layers; the runtime quantizes each layer to
    // RGB565 and uses quantized poses/straight-alpha filtering. Exact equality
    // is not claimed. The tight observed range still rejects blend/order bugs.
    assert!(mae < 2.25, "numeric source-composite mean RGB error{mae}");
    assert!(
        actual_error < wrong_normal && actual_error < wrong_reverse,
        "source blend/order must outperform deliberately incorrect references"
    );
}

#[test]
fn numeric_public_draw_rejects_unsupported_values_and_never_escapes_the_grid() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut body = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    assert!(
        NumericPlayer::open(
            SliceReader(&METADATA[..63]),
            SliceReader(GLYPHS),
            body.clips()
        )
        .is_err()
    );
    assert!(
        NumericPlayer::open(
            SliceReader(METADATA),
            SliceReader(&GLYPHS[..GLYPHS.len() - 1]),
            body.clips()
        )
        .is_err()
    );
    let mut numeric =
        NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), body.clips()).unwrap();
    let selection = body.at_index(clip(&body, 2), 131).unwrap();
    let mut compressed = vec![0; numeric::MAX_COMPRESSED_GLYPH_BYTES];
    let mut arena = vec![0; 4 * numeric::MAX_CACHED_GLYPH_BYTES];
    let mut cache = GlyphCache::<4>::new(&mut arena).unwrap();
    let mut pixels = vec![0x1248; 466 * 466];
    let mut params = DrawParams {
        winner_value: 17,
        opponent_value: 2,
        origin_x: 202,
        origin_y: 103,
        opacity: 255,
        clip: body::GRID,
    };
    assert!(matches!(
        numeric.draw(
            selection,
            params,
            &mut pixels,
            466,
            466,
            &mut compressed,
            &mut cache
        ),
        Err(numeric::Error::Format(
            numeric::FormatError::UnsupportedValue(17)
        ))
    ));
    assert!(pixels.iter().all(|&p| p == 0x1248));
    params.winner_value = 100;
    let stats = numeric
        .draw(
            selection,
            params,
            &mut pixels,
            466,
            466,
            &mut compressed,
            &mut cache,
        )
        .unwrap();
    assert!(stats.blended_pixels > 0);
    let mut crossed = 0;
    for y in 0..466 {
        for x in 0..466 {
            if x < 80 || x >= 385 || y < 103 || y >= 378 {
                assert_eq!(pixels[y * 466 + x], 0x1248);
            } else if (x < 202 || x >= 263) && pixels[y * 466 + x] != 0x1248 {
                crossed += 1;
            }
        }
    }
    assert!(
        crossed > 0,
        "numeric glow was incorrectly clipped to one column"
    );
}

#[test]
fn numeric_mask_filters_global_pixels_before_sampling_without_changing_other_pixels() {
    let mut dictionary = vec![0; body::DICTIONARY_BYTES];
    let mut body = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
    let mut numeric =
        NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), body.clips()).unwrap();
    let mut compressed = vec![0; numeric::MAX_COMPRESSED_GLYPH_BYTES];
    let mut arena = vec![0; 4 * numeric::MAX_CACHED_GLYPH_BYTES];
    let mut cache = GlyphCache::<4>::new(&mut arena).unwrap();
    let underlay: Vec<u16> = (0..466 * 466)
        .map(|i| ((i * 709) ^ (i >> 7)) as u16)
        .collect();
    for source_clip in 0..10 {
        for sample in [42, 120, 131, 163] {
            for opacity in [0, 128, 255] {
                let selection = body.at_index(clip(&body, source_clip), sample).unwrap();
                let params = DrawParams {
                    winner_value: 100,
                    opponent_value: 2,
                    origin_x: 202,
                    origin_y: 103,
                    opacity,
                    clip: body::GRID,
                };
                let mut full = underlay.clone();
                numeric
                    .draw(
                        selection,
                        params,
                        &mut full,
                        466,
                        466,
                        &mut compressed,
                        &mut cache,
                    )
                    .unwrap();
                let mut masked = underlay.clone();
                numeric
                    .draw_masked(
                        selection,
                        params,
                        &mut masked,
                        466,
                        466,
                        &mut compressed,
                        &mut cache,
                        |x, y| {
                            assert!((80..385).contains(&x) && (103..378).contains(&y));
                            (x + 3 * y) % 7 < 3
                        },
                    )
                    .unwrap();
                for at in 0..full.len() {
                    let expected = if (at % 466 + 3 * (at / 466)) % 7 < 3 {
                        full[at]
                    } else {
                        underlay[at]
                    };
                    assert_eq!(masked[at], expected);
                }
                let mut none = underlay.clone();
                let stats = numeric
                    .draw_masked(
                        selection,
                        params,
                        &mut none,
                        466,
                        466,
                        &mut compressed,
                        &mut cache,
                        |_, _| false,
                    )
                    .unwrap();
                assert_eq!(stats.blended_pixels, 0);
                assert_eq!(none, underlay);
            }
        }
    }
    let mut raw_only = vec![0; numeric::MAX_GLYPH_BYTES];
    assert!(matches!(
        GlyphCache::<1>::new(&mut raw_only),
        Err(numeric::CacheError::BufferTooSmall)
    ));
}

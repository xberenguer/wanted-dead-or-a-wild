//! Host-check the owning firmware constants without linking a hardware driver.
extern crate self as esp_storage;
use core::marker::PhantomData;
use wanted_round::{
    body_player::{self, Player, SliceReader},
    numeric_overlay::{self, DrawParams, GlyphCache, NumericPlayer},
    render::{PIXELS, W},
    vs_renderer,
};

// The production module's reader is typechecked but never invoked here. These
// stand-ins let its ACTUAL arena constants be imported on a host target.
pub struct FlashStorage<'a>(PhantomData<&'a ()>);
#[derive(Debug)]
pub enum FlashStorageError {
    OutOfBounds,
}
impl FlashStorage<'_> {
    pub fn read_cached_4b_sram(&mut self, _: u32, _: &mut [u8]) -> Result<(), FlashStorageError> {
        panic!("hardware reads are forbidden in the host alignment test")
    }
}
#[allow(dead_code)]
#[path = "../firmware/src/vs_assets.rs"]
mod firmware;

#[test]
fn actual_firmware_prefix_and_all_glyph_slots_have_the_required_word_alignment() {
    let prefix = vs_renderer::COMPOSITE_BYTES
        + vs_renderer::FINAL_CACHE_BYTES
        + firmware::METADATA_BYTES
        + firmware::GLYPHS_BYTES
        + body_player::DICTIONARY_BYTES
        + body_player::MAX_COMPRESSED_BYTES
        + body_player::MAX_RLE_BYTES;
    // Includes the9075 uncovered-background bytes inside FINAL_CACHE_BYTES.
    assert_eq!(prefix, 1_052_542);
    assert_eq!(firmware::GLYPH_CACHE_PADDING, 2);
    assert_eq!(prefix + firmware::GLYPH_CACHE_PADDING, 1_052_544);
    assert_eq!(
        firmware::MEMORY_BYTES,
        prefix + firmware::GLYPH_CACHE_PADDING + vs_renderer::GLYPH_CACHE_BYTES
    );
    assert_eq!(firmware::MEMORY_BYTES, 1_673_840);
    // Main supplies a64-aligned arena; validate real host addresses with the
    // same contract, as well as all26 slot strides and the final capacity.
    let mut storage = vec![0; firmware::MEMORY_BYTES + 63];
    let aligned = (64 - storage.as_ptr() as usize % 64) % 64;
    let arena = &mut storage[aligned..aligned + firmware::MEMORY_BYTES];
    let start = prefix + firmware::GLYPH_CACHE_PADDING;
    for slot in 0..26 {
        let address =
            arena.as_ptr() as usize + start + slot * numeric_overlay::MAX_CACHED_GLYPH_BYTES;
        assert_eq!(address % 4, 0);
    }
    let cache = &mut arena[start..];
    assert_eq!(cache.len(), vs_renderer::GLYPH_CACHE_BYTES);
    assert!(GlyphCache::<26>::new(cache).is_ok());
}

#[test]
fn unaligned_byte_fallback_matches_word_reads_at_authentic_live_and_final_poses() {
    const META: &[u8] = include_bytes!("../assets/vs/metadata.bin");
    const GLYPHS: &[u8] = include_bytes!("../assets/vs/glyphs.bin");
    let source = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/vs/body.bin")).unwrap();
    let mut dictionary = vec![0; body_player::DICTIONARY_BYTES];
    let mut body = Player::open(SliceReader(&source), &mut dictionary).unwrap();
    let background: Vec<u16> = (0..PIXELS)
        .map(|i| (i.wrapping_mul(709) ^ (i >> 7)) as u16)
        .collect();
    let mut expected = background.clone();
    let mut actual = background.clone();
    let size = vs_renderer::GLYPH_CACHE_BYTES;
    for alignment in 1..4 {
        let mut reference =
            NumericPlayer::open(SliceReader(META), SliceReader(GLYPHS), body.clips()).unwrap();
        let mut fallback =
            NumericPlayer::open(SliceReader(META), SliceReader(GLYPHS), body.clips()).unwrap();
        let mut first = vec![0; size + 3];
        let mut second = vec![0; size + 3];
        let a = (4 - first.as_ptr() as usize % 4) % 4;
        let b = (alignment + 4 - second.as_ptr() as usize % 4) % 4;
        assert_eq!((first.as_ptr() as usize + a) % 4, 0);
        assert_eq!((second.as_ptr() as usize + b) % 4, alignment);
        let mut aligned = GlyphCache::<26>::new(&mut first[a..a + size]).unwrap();
        let mut unaligned = GlyphCache::<26>::new(&mut second[b..b + size]).unwrap();
        let mut first_compressed = vec![0; numeric_overlay::MAX_COMPRESSED_GLYPH_BYTES];
        let mut second_compressed = first_compressed.clone();
        for clip in 0..10 {
            for sample in [0, 42, 120, 131, 132, 163] {
                for opacity in [0, 128, 255] {
                    let selection = body.at_index(clip, sample).unwrap();
                    let params = DrawParams {
                        winner_value: 25,
                        opponent_value: 100,
                        origin_x: 80 + i32::from(clip % 5) * 61,
                        origin_y: 103,
                        opacity,
                        clip: body_player::GRID,
                    };
                    expected.copy_from_slice(&background);
                    actual.copy_from_slice(&background);
                    let a = reference
                        .draw(
                            selection,
                            params,
                            &mut expected,
                            W,
                            W,
                            &mut first_compressed,
                            &mut aligned,
                        )
                        .unwrap();
                    let b = fallback
                        .draw(
                            selection,
                            params,
                            &mut actual,
                            W,
                            W,
                            &mut second_compressed,
                            &mut unaligned,
                        )
                        .unwrap();
                    assert_eq!(
                        actual, expected,
                        "alignment{alignment} clip{clip} sample{sample} opacity{opacity}"
                    );
                    assert_eq!(a.active_anchors, b.active_anchors);
                    assert_eq!(a.glyph_decodes, b.glyph_decodes);
                    assert_eq!(a.blended_pixels, b.blended_pixels);
                }
            }
        }
    }
}

//! Upper-flash assets use reversible four-byte cache reads into internal SRAM.
//! PSRAM writes happen only after caches/profile are restored by esp-storage.
use core::cell::RefCell;
use esp_storage::{FlashStorage, FlashStorageError};
use wanted_round::{
    body_player::{self, Player, ReadAt, SliceReader},
    numeric_overlay::{self, NumericPlayer},
    vs_renderer::{self, Renderer},
};
pub const BASE: u32 = 0x1000000;
pub const HEADER_BYTES: usize = 4096;
pub const BODY_BYTES: u32 = 13_138_568;
pub const BODY_OFFSET: u32 = BASE + 0x1000;
pub const METADATA_OFFSET: u32 = BASE + 0xc89000;
pub const METADATA_BYTES: usize = 72_932;
pub const GLYPHS_OFFSET: u32 = BASE + 0xc9b000;
pub const GLYPHS_BYTES: usize = 196_916;
// Main supplies a64-aligned arena. Include EVERY preceding region, including
// the uncovered-background rows inside FINAL_CACHE_BYTES, rather than assuming
// the expanded RGBA cache begins at a naturally aligned address.
pub const GLYPH_CACHE_PADDING: usize = (4
    - (METADATA_BYTES
        + GLYPHS_BYTES
        + body_player::DICTIONARY_BYTES
        + body_player::MAX_COMPRESSED_BYTES
        + body_player::MAX_RLE_BYTES
        + vs_renderer::FINAL_CACHE_BYTES
        + vs_renderer::COMPOSITE_BYTES)
        % 4)
    % 4;
pub const MEMORY_BYTES: usize = METADATA_BYTES
    + GLYPHS_BYTES
    + body_player::DICTIONARY_BYTES
    + body_player::MAX_COMPRESSED_BYTES
    + body_player::MAX_RLE_BYTES
    + vs_renderer::GLYPH_CACHE_BYTES
    + vs_renderer::FINAL_CACHE_BYTES
    + vs_renderer::COMPOSITE_BYTES
    + GLYPH_CACHE_PADDING;
pub struct FlashReader<'a, 'f> {
    pub flash: &'a RefCell<FlashStorage<'f>>,
    pub base: u32,
    pub bytes: u32,
}
#[repr(align(4))]
struct Staging([u8; 4096]);
impl ReadAt for FlashReader<'_, '_> {
    type Error = FlashStorageError;
    fn len(&self) -> u32 {
        self.bytes
    }
    fn read_exact_at(&mut self, offset: u32, destination: &mut [u8]) -> Result<(), Self::Error> {
        if offset
            .checked_add(destination.len() as u32)
            .is_none_or(|end| end > self.bytes)
        {
            return Err(FlashStorageError::OutOfBounds);
        }
        let mut staging = Staging([0; 4096]);
        let mut at = offset;
        let mut flash = self.flash.borrow_mut();
        for out in destination.chunks_mut(4096) {
            let n = out.len();
            flash.read_cached_4b_sram(self.base + at, &mut staging.0[..n])?;
            out.copy_from_slice(&staging.0[..n]);
            at += n as u32;
        }
        Ok(())
    }
}
pub type DeviceRenderer<'a, 'f> =
    Renderer<'a, FlashReader<'a, 'f>, SliceReader<'a>, SliceReader<'a>>;
/// The caller supplies a unique disjoint PSRAM arena, after the three display
/// buffers. All slices remain owned by the renderer or its immutable readers.
pub fn open<'a, 'f>(
    flash: &'a RefCell<FlashStorage<'f>>,
    arena: &'a mut [u8],
) -> Option<DeviceRenderer<'a, 'f>> {
    if arena.len() < MEMORY_BYTES {
        return None;
    }
    let mut header = [0u8; 64];
    FlashReader {
        flash,
        base: BASE,
        bytes: HEADER_BYTES as u32,
    }
    .read_exact_at(0, &mut header)
    .ok()?;
    if &header[..8] != b"WANTVS01" {
        return None;
    }
    let words = [
        BODY_OFFSET,
        BODY_BYTES,
        METADATA_OFFSET,
        METADATA_BYTES as u32,
        GLYPHS_OFFSET,
        GLYPHS_BYTES as u32,
        61,
        55,
    ];
    for (index, expected) in words.iter().enumerate() {
        if u32::from_le_bytes(header[8 + index * 4..12 + index * 4].try_into().ok()?) != *expected {
            return None;
        }
    }
    // Both the private u16 scratch and wide-cache rows start aligned. All
    // arenas remain disjoint from the immutable asset/audio data and display.
    let (scratch, rest) = arena.split_at_mut(vs_renderer::COMPOSITE_BYTES);
    if !(scratch.as_ptr() as usize).is_multiple_of(2) {
        return None;
    }
    let composite = unsafe {
        &mut *scratch
            .as_mut_ptr()
            .cast::<[u16; wanted_round::render::PIXELS]>()
    };
    let (finals, rest) = rest.split_at_mut(vs_renderer::FINAL_CACHE_BYTES);
    let (metadata, rest) = rest.split_at_mut(METADATA_BYTES);
    let (glyphs, rest) = rest.split_at_mut(GLYPHS_BYTES);
    let (dictionary, rest) = rest.split_at_mut(body_player::DICTIONARY_BYTES);
    let (compressed, rest) = rest.split_at_mut(body_player::MAX_COMPRESSED_BYTES);
    let (decoded, rest) = rest.split_at_mut(body_player::MAX_RLE_BYTES);
    let (_, rest) = rest.split_at_mut(GLYPH_CACHE_PADDING);
    let (glyph_cache, _) = rest.split_at_mut(vs_renderer::GLYPH_CACHE_BYTES);
    FlashReader {
        flash,
        base: METADATA_OFFSET,
        bytes: METADATA_BYTES as u32,
    }
    .read_exact_at(0, metadata)
    .ok()?;
    FlashReader {
        flash,
        base: GLYPHS_OFFSET,
        bytes: GLYPHS_BYTES as u32,
    }
    .read_exact_at(0, glyphs)
    .ok()?;
    let body = Player::open(
        FlashReader {
            flash,
            base: BODY_OFFSET,
            bytes: BODY_BYTES,
        },
        dictionary,
    )
    .ok()?;
    let numeric =
        NumericPlayer::open(SliceReader(metadata), SliceReader(glyphs), body.clips()).ok()?;
    Renderer::new(
        body,
        numeric,
        compressed,
        decoded,
        glyph_cache,
        finals,
        composite,
    )
}

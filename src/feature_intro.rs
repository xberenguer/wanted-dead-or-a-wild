//! Checked, opaque static feature plate. This does not advance an intro clock,
//! synthesize missing animation, or embed the art in the firmware image.
//!
//! WFSPL001 stores a64-byte header,59×16-byte entries and independent raw LZ4
//! blocks. Each block covers at most8 full466-pixel rows. The caller owns the
//! immutable packed bytes (for example in PSRAM) separately from both display
//! buffers. All layout, decoded block CRCs and the whole restored-frame CRC are
//! checked by open BEFORE any destination is supplied. Draw leaves circle
//! masking to the existing Canvas::mask_round_panel step.
use crate::{body_player::decode_raw_lz4, game::Mode, render::PIXELS};

pub const MAGIC: &[u8; 8] = b"WFSPL001";
pub const HEADER_BYTES: usize = 64;
pub const ENTRY_BYTES: usize = 16;
pub const WIDTH: usize = 466;
pub const HEIGHT: usize = 466;
pub const MAX_ROWS: usize = 8;
pub const BLOCK_COUNT: usize = HEIGHT.div_ceil(MAX_ROWS);
pub const PAYLOAD_OFFSET: usize = HEADER_BYTES + BLOCK_COUNT * ENTRY_BYTES;
pub const ROW_BYTES: usize = WIDTH * 2;
pub const MAX_DECODED_BYTES: usize = ROW_BYTES * MAX_ROWS;
/// One bounded internal SRAM temporary, used by open and draw separately.
pub const SCRATCH_BYTES: usize = 8192;
pub const DUEL_MODE: u8 = 2;
pub const FLASH_OFFSET: u32 = 0xd1b000;
pub const RESIDENT_OFFSET: usize =
    crate::feature_art::RESIDENT_OFFSET + crate::feature_art::PACK_BYTES;
pub const EXPECTED_HEADER: &[u8; 64] = include_bytes!("../assets/feature-intro/header.bin");
pub const PACK_BYTES: usize = u32::from_le_bytes([
    EXPECTED_HEADER[8],
    EXPECTED_HEADER[9],
    EXPECTED_HEADER[10],
    EXPECTED_HEADER[11],
]) as usize;
#[cfg(not(target_arch = "xtensa"))]
const DATA: &[u8] = include_bytes!("../assets/feature-intro/duel.bin");

pub fn draw_duel_plate(pixels: &mut [u16; PIXELS], assets: &[u8], mut poll: impl FnMut()) -> bool {
    let data = assets.get(RESIDENT_OFFSET..RESIDENT_OFFSET + PACK_BYTES);
    #[cfg(not(target_arch = "xtensa"))]
    let data = if assets.len() <= crate::assets::ASSET_BYTES {
        Some(DATA)
    } else {
        data
    };
    let Some(data) = data else {
        return false;
    };
    if data.get(..64) != Some(EXPECTED_HEADER.as_slice()) {
        return false;
    }
    Pack::open_with_poll(data, &mut poll)
        .and_then(|pack| pack.draw_with_poll(pixels, &mut poll))
        .is_ok()
}
const _: () = {
    assert!(PIXELS == WIDTH * HEIGHT);
    assert!(BLOCK_COUNT == 59 && PAYLOAD_OFFSET == 1008);
    assert!(MAX_DECODED_BYTES == 7456 && MAX_DECODED_BYTES <= SCRATCH_BYTES);
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Header,
    Magic,
    Length,
    Geometry,
    Mode,
    Reserved,
    Block,
    Bounds,
    FileCrc,
    Lz4,
    BlockCrc,
    FrameCrc,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub file_bytes: u32,
    pub width: u16,
    pub height: u16,
    pub block_count: u16,
    pub mode: Mode,
    pub max_rows: u8,
    pub payload_offset: u32,
    pub frame_crc32: u32,
    pub file_data_crc32: u32,
}
fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
/// Parse ONLY the fixed header. Firmware must also bound file_bytes against its
/// reserved flash/allocation region before loading it, then call Pack::open.
pub fn parse_header(bytes: &[u8]) -> Result<Header, Error> {
    parse_header_kind(bytes, MAGIC, DUEL_MODE, Mode::Duel)
}
fn parse_header_kind(bytes: &[u8], magic: &[u8; 8], kind: u8, mode: Mode) -> Result<Header, Error> {
    let bytes = bytes.get(..HEADER_BYTES).ok_or(Error::Header)?;
    if &bytes[..8] != magic {
        return Err(Error::Magic);
    }
    let file_bytes = u32_at(bytes, 8);
    if file_bytes as usize <= PAYLOAD_OFFSET {
        return Err(Error::Length);
    }
    if u16_at(bytes, 12) as usize != WIDTH
        || u16_at(bytes, 14) as usize != HEIGHT
        || u16_at(bytes, 16) as usize != BLOCK_COUNT
        || bytes[19] as usize != MAX_ROWS
        || u32_at(bytes, 20) as usize != PAYLOAD_OFFSET
    {
        return Err(Error::Geometry);
    }
    if bytes[18] != kind {
        return Err(Error::Mode);
    }
    if bytes[32..HEADER_BYTES].iter().any(|&byte| byte != 0) {
        return Err(Error::Reserved);
    }
    Ok(Header {
        file_bytes,
        width: WIDTH as u16,
        height: HEIGHT as u16,
        block_count: BLOCK_COUNT as u16,
        mode,
        max_rows: MAX_ROWS as u8,
        payload_offset: PAYLOAD_OFFSET as u32,
        frame_crc32: u32_at(bytes, 24),
        file_data_crc32: u32_at(bytes, 28),
    })
}
#[derive(Clone, Copy)]
struct Block {
    offset: usize,
    packed: usize,
    raw: usize,
    rows: usize,
    filter: u8,
    crc: u32,
}
fn block(bytes: &[u8], index: usize) -> Block {
    // Private callers use checked index0..BLOCK_COUNT and a validated table.
    let at = HEADER_BYTES + index * ENTRY_BYTES;
    Block {
        offset: u32_at(bytes, at) as usize,
        packed: u32_at(bytes, at + 4) as usize,
        raw: u16_at(bytes, at + 8) as usize,
        rows: bytes[at + 10] as usize,
        filter: bytes[at + 11],
        crc: u32_at(bytes, at + 12),
    }
}
const fn crc_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}
const CRC: [u32; 256] = crc_table();
#[derive(Clone, Copy)]
struct Crc(u32);
impl Crc {
    fn new() -> Self {
        Self(!0)
    }
    fn byte(&mut self, byte: u8) {
        self.0 = (self.0 >> 8) ^ CRC[((self.0 ^ u32::from(byte)) & 255) as usize];
    }
    fn word(&mut self, word: u16) {
        for byte in word.to_le_bytes() {
            self.byte(byte);
        }
    }
    fn finish(self) -> u32 {
        !self.0
    }
}
fn restored(block: Block, raw: &[u8], mut visit: impl FnMut(usize, u16)) {
    if block.filter == 0 {
        for (at, bytes) in raw.chunks_exact(2).enumerate() {
            visit(at, u16::from_le_bytes([bytes[0], bytes[1]]));
        }
    } else {
        let count = raw.len() / 2;
        for row in 0..block.rows {
            let mut previous = 0;
            for x in 0..WIDTH {
                let at = row * WIDTH + x;
                let mut word = u16::from_le_bytes([raw[at], raw[count + at]]);
                if block.filter == 2 {
                    previous ^= word;
                    word = previous;
                }
                visit(at, word);
            }
        }
    }
}
fn decode<'s>(
    bytes: &[u8],
    block: Block,
    scratch: &'s mut [u8; SCRATCH_BYTES],
) -> Result<&'s [u8], Error> {
    let output = &mut scratch[..block.raw];
    let input = &bytes[block.offset..block.offset + block.packed];
    if decode_raw_lz4(input, output, &[]).map_err(|_| Error::Lz4)? != block.raw {
        return Err(Error::Lz4);
    }
    Ok(output)
}

/// A validated immutable image, with no heap or retained decompression arena.
/// Safe Rust keeps its pack bytes immutable for this complete lifetime; a
/// firmware caller must likewise exclude flash/PSRAM mutation behind the view.
pub struct Pack<'a> {
    bytes: &'a [u8],
    header: Header,
}
impl<'a> Pack<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self, Error> {
        Self::open_with_poll(bytes, || {})
    }
    /// Poll only outside decompression/CRC operations, with flash/PSRAM caches
    /// available. Poll never supplies or advances source presentation time.
    pub fn open_with_poll(bytes: &'a [u8], mut poll: impl FnMut()) -> Result<Self, Error> {
        Self::open_kind(bytes, MAGIC, DUEL_MODE, Mode::Duel, &mut poll)
    }
    /// Startup images share the checked codec, with separate image identities.
    pub(crate) fn open_startup(bytes: &'a [u8], magic: &[u8; 8], poll: impl FnMut()) -> Result<Self, Error> {
        Self::open_kind(bytes, magic, 0, Mode::Base, poll)
    }
    fn open_kind(bytes: &'a [u8], magic: &[u8; 8], kind: u8, mode: Mode, mut poll: impl FnMut()) -> Result<Self, Error> {
        let header = parse_header_kind(bytes, magic, kind, mode)?;
        if header.file_bytes as usize != bytes.len() {
            return Err(Error::Length);
        }
        if bytes.len() < PAYLOAD_OFFSET {
            return Err(Error::Bounds);
        }
        let mut end = PAYLOAD_OFFSET;
        let mut rows = 0;
        for index in 0..BLOCK_COUNT {
            let item = block(bytes, index);
            let expected_rows = (HEIGHT - rows).min(MAX_ROWS);
            if item.rows != expected_rows
                || item.raw != expected_rows * ROW_BYTES
                || item.filter > 2
            {
                return Err(Error::Block);
            }
            // Canonical table-order payload is contiguous, with neither gaps,
            // overlaps nor trailing bytes. Standard LZ4 compressBound also
            // bounds validation work before scanning file_data_crc32.
            if item.offset != end
                || item.packed == 0
                || item.packed > item.raw + item.raw / 255 + 16
            {
                return Err(Error::Bounds);
            }
            end = item.offset.checked_add(item.packed).ok_or(Error::Bounds)?;
            if end > bytes.len() {
                return Err(Error::Bounds);
            }
            rows += item.rows;
        }
        if rows != HEIGHT || end != bytes.len() {
            return Err(Error::Bounds);
        }
        let mut data_crc = Crc::new();
        for chunk in bytes[HEADER_BYTES..].chunks(4096) {
            poll();
            for &byte in chunk {
                data_crc.byte(byte);
            }
        }
        if data_crc.finish() != header.file_data_crc32 {
            return Err(Error::FileCrc);
        }
        let mut scratch = [0; SCRATCH_BYTES];
        let mut frame_crc = Crc::new();
        for index in 0..BLOCK_COUNT {
            poll();
            let item = block(bytes, index);
            let raw = decode(bytes, item, &mut scratch)?;
            let mut block_crc = Crc::new();
            restored(item, raw, |_, word| {
                block_crc.word(word);
                frame_crc.word(word);
            });
            if block_crc.finish() != item.crc {
                return Err(Error::BlockCrc);
            }
        }
        if frame_crc.finish() != header.frame_crc32 {
            return Err(Error::FrameCrc);
        }
        Ok(Self { bytes, header })
    }
    pub fn header(&self) -> Header {
        self.header
    }
    pub fn header_bytes(&self) -> &'a [u8; HEADER_BYTES] {
        self.bytes[..HEADER_BYTES].try_into().unwrap()
    }
    pub fn file_len(&self) -> usize {
        self.bytes.len()
    }
    pub fn mode(&self) -> Mode {
        self.header.mode
    }
    /// Exact full-frame opaque copy. The caller applies its standard round
    /// mask afterward; no art is invented to fill corners and no time advances.
    pub fn draw(&self, pixels: &mut [u16; PIXELS]) -> Result<(), Error> {
        self.draw_with_poll(pixels, || {})
    }
    pub fn draw_with_poll(
        &self,
        pixels: &mut [u16; PIXELS],
        mut poll: impl FnMut(),
    ) -> Result<(), Error> {
        let mut scratch = [0; SCRATCH_BYTES];
        let mut y = 0;
        for index in 0..BLOCK_COUNT {
            poll();
            let item = block(self.bytes, index);
            let raw = decode(self.bytes, item, &mut scratch)?;
            let offset = y * WIDTH;
            restored(item, raw, |at, word| pixels[offset + at] = word);
            y += item.rows;
        }
        Ok(())
    }
}

//! Streamed original sticky-wild and green-payline assets above the VS packs.
//! Owns disjoint caller arenas; gameplay clocks and source draw order stay with
//! the caller. FlashReader stages high-address reads through internal SRAM.
use crate::vs_assets::FlashReader;
use core::cell::RefCell;
use esp_storage::{FlashStorage, FlashStorageError};
pub use wanted_round::win_assets::LinePose;
use wanted_round::{
    body_player::ReadAt,
    render::{PIXELS, W},
    sticky_cache,
    win_assets::{self as fx, Player, RowCache},
};

// BEGIN CHECKED MANIFEST: this pure block is also exercised by the work harness.
pub const HEADER_OFFSET: u32 = 0x1ccc000;
pub const HEADER_BYTES: usize = 4096;
pub const STICKY_OFFSET: u32 = 0x1ccd000;
pub const STICKY_BYTES: u32 = 245_864;
pub const LINE_OFFSET: u32 = 0x1d0a000;
pub const LINE_BYTES: u32 = 28_896;
pub const FLASH_END: u32 = 0x2000000;
pub const ARENA_ALIGNMENT: usize = 64;
pub const DICTIONARY_BYTES: usize = 13_479;
pub const COMPRESSED_BYTES: usize = 10_574;
pub const DECODED_BYTES: usize = 13_488;
pub const LINE_ROW_BYTES: usize = 2127;
pub const LINE_ROW_SLOTS: usize = 2;
const fn align4(bytes: usize) -> usize {
    (bytes + 3) & !3
}
const COMPRESSED_START: usize = align4(DICTIONARY_BYTES);
const DECODED_START: usize = align4(COMPRESSED_START + COMPRESSED_BYTES);
const ROWS_START: usize = align4(DECODED_START + DECODED_BYTES);
const RGBA_START: usize = align4(ROWS_START + LINE_ROW_BYTES * LINE_ROW_SLOTS);
pub const MEMORY_BYTES: usize = RGBA_START + sticky_cache::MEMORY_BYTES;
pub const RESIDENT_FRAMES: usize = 25;
pub const RESIDENT_EXTRA_BYTES: usize = (RESIDENT_FRAMES - 1) * sticky_cache::MEMORY_BYTES;
pub const RESIDENT_MEMORY_BYTES: usize = MEMORY_BYTES + RESIDENT_EXTRA_BYTES;
// Frozen full RGB565+A8 source-canvas CRCs; independent original-PNG fixture.
const RESIDENT_RAW_CRC: [u32; RESIDENT_FRAMES] = [
    1970203089, 3882990863, 735636296, 1601988140, 2515263614, 4018992078, 4221969446, 364486118,
    3687971830, 4226997443, 977211226, 1298842469, 3968673658, 2226126718, 375888678, 2324339064,
    2181444481, 3627225970, 4112877802, 244601914, 918723758, 1643218675, 321230908, 3659168200,
    2273720303,
];
const fn crc_table() -> [u32; 256] {
    let mut out = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut b = 0;
        while b < 8 {
            c = (c >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(c & 1));
            b += 1;
        }
        out[i] = c;
        i += 1;
    }
    out
}
const RESIDENT_CRC_TABLE: [u32; 256] = crc_table();
#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cold]
#[inline(never)]
fn original_frame_crc(frame: &fx::Frame<'_>, poll: &mut impl FnMut()) -> Option<u32> {
    let (mut crc, mut cursor, mut valid) = (!0u32, 0usize, true);
    let mut feed = |value: u8| {
        crc = (crc >> 8) ^ RESIDENT_CRC_TABLE[((crc ^ u32::from(value)) & 255) as usize];
        cursor += 1;
        if cursor % (96 * 3) == 0 {
            poll();
        }
    };
    // Feed row-major canonical transparent zeros exactly like copy_rgb565a8,
    // without retaining another 27,648-byte full RGBA565 canvas.
    let mut position = 0;
    frame.visit(|x, y, bytes| {
        let start = (y * 96 + x) * 3;
        if x >= 96
            || y >= 96
            || bytes.len() % 3 != 0
            || bytes.len() / 3 > 96 - x
            || start < position
        {
            valid = false;
            return;
        }
        while position < start {
            feed(0);
            position += 1;
        }
        for &b in bytes {
            feed(b);
            position += 1;
        }
    });
    while position < 96 * 96 * 3 {
        feed(0);
        position += 1;
    }
    valid.then_some(!crc)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OpenError {
    HeaderRead = 1,
    HeaderMagic = 2,
    HeaderFields = 3,
    HeaderIdentity = 4,
    HeaderCrc = 5,
    ArenaSize = 6,
    ArenaAlignment = 7,
    StickyPack = 8,
    LinePack = 9,
    RowCache = 10,
    PackLimits = 11,
    StickyCache = 12,
    ResidentFrame = 13,
    ResidentCrc = 14,
}
const STICKY_SHA256: [u8; 32] = [
    0xc6, 0x37, 0x12, 0x64, 0x98, 0x6a, 0x8d, 0xa5, 0x84, 0xb6, 0x1d, 0xfb, 0x5d, 0xa1, 0x46, 0x64,
    0xb3, 0xf1, 0xcb, 0xad, 0x1d, 0xfe, 0x02, 0xaf, 0xb3, 0x34, 0x7f, 0x7b, 0xf7, 0xfc, 0x06, 0xd5,
];
const LINE_SHA256: [u8; 32] = [
    0xa1, 0x15, 0x39, 0xb0, 0x4b, 0x60, 0x63, 0x20, 0x0a, 0x9d, 0x99, 0xb5, 0x3b, 0x37, 0xe8, 0xf4,
    0x05, 0xe6, 0x1a, 0x4f, 0xac, 0x35, 0x44, 0x69, 0x8b, 0x00, 0xa4, 0xb9, 0xd0, 0xe2, 0x64, 0xd5,
];
const LAYOUT_SHA256: [u8; 32] = [
    0x38, 0x1b, 0x2f, 0x31, 0x7a, 0xc7, 0xcb, 0xa0, 0xf0, 0xc5, 0x3c, 0x08, 0xf4, 0x76, 0x62, 0x33,
    0xa2, 0xe2, 0xca, 0xb5, 0x85, 0x8b, 0x10, 0xe6, 0x2a, 0x28, 0xf5, 0xda, 0x9e, 0xa3, 0x8d, 0x8f,
];
const SOURCE_METADATA_SHA256: [u8; 32] = [
    0x13, 0xec, 0x57, 0x75, 0xba, 0x7b, 0x7d, 0x92, 0xa4, 0x15, 0x49, 0xfd, 0x36, 0x8e, 0x74, 0x04,
    0x45, 0x84, 0x8c, 0x29, 0x18, 0xd6, 0x21, 0xc9, 0x30, 0x21, 0x18, 0x95, 0x4c, 0x82, 0x0b, 0x85,
];
const _: () = {
    assert!(HEADER_OFFSET + HEADER_BYTES as u32 == STICKY_OFFSET);
    assert!(STICKY_OFFSET + STICKY_BYTES <= LINE_OFFSET);
    assert!(LINE_OFFSET + LINE_BYTES <= FLASH_END);
    assert!(COMPRESSED_START == 13_480 && DECODED_START == 24_056);
    assert!(ROWS_START == 37_544);
    assert!(LINE_ROW_SLOTS == 2);
    assert!(RGBA_START == 41_800 && MEMORY_BYTES == 59_740);
};
fn dword(header: &[u8; HEADER_BYTES], at: usize) -> u32 {
    u32::from_le_bytes(header[at..at + 4].try_into().unwrap())
}
fn validate_header(header: &[u8; HEADER_BYTES], computed_crc: u32) -> Result<(), OpenError> {
    if &header[..8] != b"WANTFX01" {
        return Err(OpenError::HeaderMagic);
    }
    let fields = [
        1,
        HEADER_BYTES as u32,
        LINE_OFFSET + LINE_BYTES - HEADER_OFFSET,
        STICKY_OFFSET,
        STICKY_BYTES,
        LINE_OFFSET,
        LINE_BYTES,
    ];
    for (i, expected) in fields.into_iter().enumerate() {
        if dword(header, 8 + i * 4) != expected {
            return Err(OpenError::HeaderFields);
        }
    }
    // Immutable source-bank geometry identifies the frozen art, not live Reel
    // placement. Runtime transforms are applied to draw origins separately.
    for (i, expected) in [61u16, 55, 80, 103, 305, 275].into_iter().enumerate() {
        let at = 36 + i * 2;
        if u16::from_le_bytes([header[at], header[at + 1]]) != expected {
            return Err(OpenError::HeaderFields);
        }
    }
    for (i, expected) in [
        DICTIONARY_BYTES,
        COMPRESSED_BYTES,
        DECODED_BYTES,
        LINE_ROW_BYTES,
    ]
    .into_iter()
    .enumerate()
    {
        if dword(header, 48 + i * 4) != expected as u32 {
            return Err(OpenError::HeaderFields);
        }
    }
    if header[64..96] != STICKY_SHA256
        || header[96..128] != LINE_SHA256
        || header[128..160] != LAYOUT_SHA256
        || header[160..192] != SOURCE_METADATA_SHA256
        || !header[192..HEADER_BYTES - 4]
            .iter()
            .all(|&byte| byte == 0xff)
    {
        return Err(OpenError::HeaderIdentity);
    }
    if dword(header, HEADER_BYTES - 4) != computed_crc {
        return Err(OpenError::HeaderCrc);
    }
    Ok(())
}
fn validate_arena(address: usize, bytes: usize) -> Result<(), OpenError> {
    if bytes < MEMORY_BYTES {
        return Err(OpenError::ArenaSize);
    }
    if !address.is_multiple_of(ARENA_ALIGNMENT) {
        return Err(OpenError::ArenaAlignment);
    }
    Ok(())
}
// END CHECKED MANIFEST.

struct CountedReader<'a, 'f> {
    source: FlashReader<'a, 'f>,
    payload_offset: u32,
    payload_reads: u32,
}
impl ReadAt for CountedReader<'_, '_> {
    type Error = FlashStorageError;
    fn len(&self) -> u32 {
        self.source.len()
    }
    fn read_exact_at(&mut self, offset: u32, target: &mut [u8]) -> Result<(), Self::Error> {
        self.source.read_exact_at(offset, target)?;
        if !target.is_empty() && offset >= self.payload_offset {
            self.payload_reads = self.payload_reads.saturating_add(1);
        }
        Ok(())
    }
}
type DevicePlayer<'a, 'f> = Player<'a, CountedReader<'a, 'f>>;
/// Main-core SRAM view for the current consecutive frame run. The key and
/// validated cache remain private, so callers cannot mismatch pixels and IDs.
pub struct StickyStage<'s> {
    cache: sticky_cache::Cache<'s>,
    frame: Option<usize>,
}
impl<'s> StickyStage<'s> {
    pub fn new(words: &'s mut [u32]) -> Option<Self> {
        Some(Self {
            cache: sticky_cache::Cache::new(words)?,
            frame: None,
        })
    }
}
pub struct DeviceEffects<'a, 'f> {
    sticky: DevicePlayer<'a, 'f>,
    line: DevicePlayer<'a, 'f>,
    compressed: &'a mut [u8],
    decoded: &'a mut [u8],
    rows: RowCache<'a>,
    rgba: sticky_cache::Cache<'a>,
    // Slot0 is rgba above; these24 UNIQUE disjoint slices never alias it.
    resident: Option<[sticky_cache::Cache<'a>; RESIDENT_FRAMES - 1]>,
    decoded_sticky: Option<usize>,
    pub errors: u32,
    pub sticky_decodes: u32,
    pub sticky_draws: u32,
    pub resident_lookups: u32,
    pub line_segments: u32,
    pub line_pixels: u32,
    /// Successful packed-line payload reads; excludes startup header/table reads.
    pub line_row_reads: u32,
}
impl DeviceEffects<'_, '_> {
    fn rgba_for(&self, frame: usize) -> &sticky_cache::Cache<'_> {
        if frame == 0 || self.resident.is_none() {
            &self.rgba
        } else {
            &self.resident.as_ref().unwrap()[frame - 1]
        }
    }
    pub fn resident_ready(&self) -> bool {
        self.resident.is_some()
    }
    pub fn resident_frame_words(&self, frame: usize) -> Option<usize> {
        (self.resident_ready() && frame < RESIDENT_FRAMES)
            .then(|| self.rgba_for(frame).words_used())
    }

    fn prepare_sticky(&mut self, frame: usize) -> bool {
        if self.sticky.decoded_len(frame).is_none() {
            return self.failed();
        }
        if self.resident.is_some() {
            self.resident_lookups = self.resident_lookups.saturating_add(1);
            return self.rgba_for(frame).is_ready();
        }
        if self.decoded_sticky != Some(frame) {
            self.decoded_sticky = None;
            let view = match self.sticky.decode(frame, self.compressed, self.decoded) {
                Ok(view) => view,
                Err(_) => return self.failed(),
            };
            if self.rgba.populate(&view).is_err() {
                return self.failed();
            }
            self.decoded_sticky = Some(frame);
            self.sticky_decodes = self.sticky_decodes.saturating_add(1);
        }
        true
    }
    /// Draw an explicitly selected source frame. Repeated cells may reuse the
    /// last decoded RLE without changing their caller-selected order or clock.
    pub fn draw_sticky(
        &mut self,
        frame: usize,
        column: u8,
        row: u8,
        opacity: u8,
        pixels: &mut [u16; PIXELS],
    ) -> bool {
        let Some(origin) = fx::sticky_origin(column, row) else {
            return self.failed();
        };
        if self.sticky.decoded_len(frame).is_none() {
            return self.failed();
        }
        if opacity == 0 {
            return true;
        }
        if !self.prepare_sticky(frame) {
            return false;
        }
        let okay = self
            .rgba_for(frame)
            .draw(pixels, W, W, origin, fx::GRID, opacity)
            .is_ok();
        if okay {
            self.sticky_draws = self.sticky_draws.saturating_add(1);
            true
        } else {
            self.decoded_sticky = None;
            self.failed()
        }
    }
    pub fn draw_sticky_staged(
        &mut self,
        frame: usize,
        column: u8,
        row: u8,
        opacity: u8,
        pixels: &mut [u16; PIXELS],
        stage: &mut StickyStage<'_>,
    ) -> bool {
        self.draw_sticky_staged_placed(frame, column, row, opacity, pixels, stage, fx::GRID, false)
    }
    /// Source Train sticky tiles have no installed grid stencil. The caller
    /// supplies the appropriate target bounds and restores/transfers their
    /// complete extent; the legacy wrapper retains its explicit GRID contract.
    pub fn draw_sticky_staged_clipped(
        &mut self,
        frame: usize,
        column: u8,
        row: u8,
        opacity: u8,
        pixels: &mut [u16; PIXELS],
        stage: &mut StickyStage<'_>,
        clip: fx::Rect,
    ) -> bool {
        self.draw_sticky_staged_placed(frame, column, row, opacity, pixels, stage, clip, true)
    }
    fn draw_sticky_staged_placed(
        &mut self,
        frame: usize,
        column: u8,
        row: u8,
        opacity: u8,
        pixels: &mut [u16; PIXELS],
        stage: &mut StickyStage<'_>,
        clip: fx::Rect,
        runtime: bool,
    ) -> bool {
        let origin = if runtime {
            fx::runtime_sticky_origin(column, row)
        } else {
            fx::sticky_origin(column, row)
        };
        let Some(origin) = origin else {
            return self.failed();
        };
        if self.sticky.decoded_len(frame).is_none() {
            return self.failed();
        }
        if opacity == 0 {
            return true;
        }
        if stage.frame != Some(frame) {
            stage.frame = None;
            if !self.prepare_sticky(frame) {
                return false;
            }
            if stage.cache.copy_from(self.rgba_for(frame)).is_err() {
                return self.failed();
            }
            stage.frame = Some(frame);
        }
        if stage
            .cache
            .draw(pixels, W, W, origin, clip, opacity)
            .is_ok()
        {
            self.sticky_draws = self.sticky_draws.saturating_add(1);
            true
        } else {
            self.failed()
        }
    }
    /// Draw one source-ordered segment with an explicit reveal/end pose.
    pub fn draw_line_segment(
        &mut self,
        start: [f32; 2],
        end: [f32; 2],
        pose: LinePose,
        pixels: &mut [u16; PIXELS],
    ) -> bool {
        if !pose.progress.is_finite() || !matches!(pose.direction, -1 | 1) {
            return self.failed();
        }
        let result = self.line.draw_line_segment(
            start,
            end,
            pose,
            pixels,
            W,
            W,
            fx::RUNTIME_GRID,
            self.compressed,
            &mut self.rows,
        );
        self.line_row_reads = self.line.reader().payload_reads;
        match result {
            Ok(count) => {
                self.line_segments = self.line_segments.saturating_add(1);
                self.line_pixels = self.line_pixels.saturating_add(count as u32);
                true
            }
            Err(_) => self.failed(),
        }
    }
    pub fn line_row_slots(&self) -> usize {
        self.rows.slots()
    }
    fn failed(&mut self) -> bool {
        self.errors = self.errors.saturating_add(1);
        false
    }
}
/// Return None with a bounded diagnostic if this optional asset append is absent
/// or invalid. The caller decides how to present unavailable original effects.
pub fn open<'a, 'f>(
    flash: &'a RefCell<FlashStorage<'f>>,
    arena: &'a mut [u8],
) -> Option<DeviceEffects<'a, 'f>> {
    match try_open(flash, arena) {
        Ok(effects) => Some(effects),
        Err(error) => {
            esp_println::println!(
                "WANTED FX unavailable code={} effects_disabled=true",
                error as u8
            );
            None
        }
    }
}
pub fn try_open<'a, 'f>(
    flash: &'a RefCell<FlashStorage<'f>>,
    arena: &'a mut [u8],
) -> Result<DeviceEffects<'a, 'f>, OpenError> {
    validate_arena(arena.as_ptr() as usize, arena.len())?;
    let mut header = [0u8; HEADER_BYTES];
    FlashReader {
        flash,
        base: HEADER_OFFSET,
        bytes: HEADER_BYTES as u32,
    }
    .read_exact_at(0, &mut header)
    .map_err(|_| OpenError::HeaderRead)?;
    validate_header(
        &header,
        wanted_round::save::crc(&header[..HEADER_BYTES - 4]),
    )?;
    // Split once. Padding is discarded; no VS, framebuffer or audio range is
    // borrowed. The separate private RGBA word arena is4-aligned.
    let (dictionary_area, rest) = arena[..MEMORY_BYTES].split_at_mut(COMPRESSED_START);
    let (compressed_area, rest) = rest.split_at_mut(DECODED_START - COMPRESSED_START);
    let (decoded, rest) = rest.split_at_mut(DECODED_BYTES);
    let (rows, rest) = rest.split_at_mut(LINE_ROW_BYTES * LINE_ROW_SLOTS);
    let (_, rgba_bytes) = rest.split_at_mut(RGBA_START - ROWS_START - rows.len());
    // Every u32 bit pattern is valid. The caller's unique64-aligned arena and
    // RGBA_START give4-byte alignment; Cache never exposes mutable words.
    let rgba_words = unsafe {
        core::slice::from_raw_parts_mut(
            rgba_bytes.as_mut_ptr().cast::<u32>(),
            sticky_cache::MAX_WORDS,
        )
    };
    let rgba = sticky_cache::Cache::new(rgba_words).ok_or(OpenError::StickyCache)?;
    let compressed = &mut compressed_area[..COMPRESSED_BYTES];
    let sticky = Player::open(
        CountedReader {
            source: FlashReader {
                flash,
                base: STICKY_OFFSET,
                bytes: STICKY_BYTES,
            },
            payload_offset: (64 + 25 * 12 + DICTIONARY_BYTES) as u32,
            payload_reads: 0,
        },
        &mut dictionary_area[..DICTIONARY_BYTES],
    )
    .map_err(|_| OpenError::StickyPack)?;
    let line = Player::open(
        CountedReader {
            source: FlashReader {
                flash,
                base: LINE_OFFSET,
                bytes: LINE_BYTES,
            },
            payload_offset: 64 + 34 * 12,
            payload_reads: 0,
        },
        &mut [],
    )
    .map_err(|_| OpenError::LinePack)?;
    if (
        sticky.kind,
        sticky.count,
        sticky.width,
        sticky.height,
        sticky.fps,
        sticky.max_compressed,
        sticky.max_decoded,
    ) != (1, 25, 96, 96, 30, COMPRESSED_BYTES, DECODED_BYTES)
        || (
            line.kind,
            line.count,
            line.width,
            line.height,
            line.fps,
            line.max_compressed,
            line.max_decoded,
        ) != (2, 34, 709, 1, 0, 1590, LINE_ROW_BYTES)
    {
        return Err(OpenError::PackLimits);
    }
    let rows = RowCache::new(rows).ok_or(OpenError::RowCache)?;
    if rows.slots() != LINE_ROW_SLOTS {
        return Err(OpenError::RowCache);
    }
    Ok(DeviceEffects {
        sticky,
        line,
        compressed,
        decoded,
        rows,
        rgba,
        resident: None,
        decoded_sticky: None,
        errors: 0,
        sticky_decodes: 0,
        sticky_draws: 0,
        resident_lookups: 0,
        line_segments: 0,
        line_pixels: 0,
        line_row_reads: 0,
    })
}

/// Opt-in immutable all-frame bank. Any failed read, decode, CRC or populate
/// returns Err without exposing a partially ready bank. Existing Frame(None)
/// retains the original static sticky face; no fabricated blank frame is used.
#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cold]
#[inline(never)]
pub fn try_open_resident<'a, 'f>(
    flash: &'a RefCell<FlashStorage<'f>>,
    arena: &'a mut [u8],
    mut poll: impl FnMut(),
) -> Result<DeviceEffects<'a, 'f>, OpenError> {
    validate_arena(arena.as_ptr() as usize, arena.len())?;
    if arena.len() < RESIDENT_MEMORY_BYTES {
        return Err(OpenError::ArenaSize);
    }
    let (base, tail) = arena[..RESIDENT_MEMORY_BYTES].split_at_mut(MEMORY_BYTES);
    poll();
    let mut effects = try_open(flash, base)?;
    poll();
    // Both base and offsets are four-aligned. Each u32 bit pattern is valid;
    // split_at_mut gives one unique owner per slot, with no extra arena alias.
    let mut remaining = unsafe {
        core::slice::from_raw_parts_mut(tail.as_mut_ptr().cast::<u32>(), RESIDENT_EXTRA_BYTES / 4)
    };
    let slots = core::array::from_fn(|_| {
        let (words, rest) = core::mem::take(&mut remaining).split_at_mut(sticky_cache::MAX_WORDS);
        remaining = rest;
        sticky_cache::Cache::new(words).unwrap()
    });
    effects.resident = Some(slots);
    // RLE scratch ends on frame24, while rgba slot0 retains frame0. Never let a
    // streaming decode key claim that those two buffers describe the same frame.
    effects.decoded_sticky = None;
    for frame in 0..RESIDENT_FRAMES {
        poll();
        let view = effects
            .sticky
            .decode(frame, effects.compressed, effects.decoded)
            .map_err(|_| OpenError::ResidentFrame)?;
        poll();
        if original_frame_crc(&view, &mut poll) != Some(RESIDENT_RAW_CRC[frame]) {
            return Err(OpenError::ResidentCrc);
        }
        let cache = if frame == 0 {
            &mut effects.rgba
        } else {
            &mut effects.resident.as_mut().unwrap()[frame - 1]
        };
        let used = cache
            .populate(&view)
            .map_err(|_| OpenError::ResidentFrame)?;
        if used == 0 {
            return Err(OpenError::ResidentFrame);
        }
        effects.sticky_decodes = effects.sticky_decodes.saturating_add(1);
        poll();
    }
    Ok(effects)
}
#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cold]
#[inline(never)]
pub fn open_resident<'a, 'f>(
    flash: &'a RefCell<FlashStorage<'f>>,
    arena: &'a mut [u8],
    poll: impl FnMut(),
) -> Option<DeviceEffects<'a, 'f>> {
    match try_open_resident(flash, arena, poll) {
        Ok(effects) => Some(effects),
        Err(error) => {
            esp_println::println!(
                "WANTED FX resident unavailable code={} static_fallback=true",
                error as u8
            );
            None
        }
    }
}

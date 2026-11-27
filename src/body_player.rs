//! Allocation-free player for the canonical WVSL4D01 VS body pack.
//! The13MB payload stays in a ReadAt source; it is never embedded in the app.
//! Arenas may reside in PSRAM when ReadAt stages hardware reads through SRAM
//! and restores caches before copying to them. No arena is accessed with its
//! cache suspended; firmware owns that staging/restoration boundary.
//! Geometry/timing sources: round-layout.json and original1.75.1 vs_spine.json.

pub const WIDTH: u16 = 159;
pub const HEIGHT: u16 = 275;
pub const DICTIONARY_BYTES: usize = 32_768;
pub const MAX_COMPRESSED_BYTES: usize = 13_353;
pub const MAX_RLE_BYTES: usize = 16_616;
pub const CLIP_COUNT: usize = 10;
pub const SAMPLE_COUNT: u16 = 164;
pub const FPS: u16 = 35;
/// Last authored keyframe, rounded to the same microseconds as metadata.bin.
/// It is earlier than163/35s; the final sample must be selected at this time.
pub const DURATION_US: u32 = 4_633_300;
pub const BODY_X_OFFSET: i32 = -44;
/// Frozen pack/source-raster coordinates. Asset validation and source pixel
/// goldens retain this rectangle; it is not the runtime Reel transform.
pub const SOURCE_GRID: Rect = Rect {
    left: 80,
    top: 103,
    right: 385,
    bottom: 378,
};
/// Compatibility alias for callers drawing the immutable source fixture.
pub const GRID: Rect = SOURCE_GRID;
/// Source Reel(+.01,-.07) projected onto the local integer layout.
pub const RUNTIME_GRID: Rect = Rect {
    left: crate::layout::REEL_X,
    top: crate::layout::REEL_Y,
    right: crate::layout::REEL_X + crate::layout::REEL_WIDTH,
    bottom: crate::layout::REEL_Y + crate::layout::REEL_HEIGHT,
};

/// Offsets are relative to the beginning of the pack, not absolute flash.
/// Implementations handle high-flash addressing/alignment and must either fill
/// the entire destination or return an error. The destination may be unaligned.
pub trait ReadAt {
    type Error;
    fn len(&self) -> u32;
    fn read_exact_at(&mut self, offset: u32, destination: &mut [u8]) -> Result<(), Self::Error>;
}

pub struct SliceReader<'a>(pub &'a [u8]);
impl ReadAt for SliceReader<'_> {
    type Error = ();
    fn len(&self) -> u32 {
        self.0.len().min(u32::MAX as usize) as u32
    }
    fn read_exact_at(&mut self, offset: u32, destination: &mut [u8]) -> Result<(), ()> {
        let start = offset as usize;
        let end = start.checked_add(destination.len()).ok_or(())?;
        destination.copy_from_slice(self.0.get(start..end).ok_or(())?);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    Header,
    Bounds,
    Overflow,
    Clip,
    Frame,
    Rate,
    Lz4,
    Rle,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Read(E),
    Format(FormatError),
    BufferTooSmall { needed: usize, available: usize },
}
impl<E> From<FormatError> for Error<E> {
    fn from(e: FormatError) -> Self {
        Self::Format(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner {
    Bottom,
    Top,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    numerator: u32,
    denominator: u32,
}
impl Rate {
    pub const NORMAL: Self = Self {
        numerator: 1,
        denominator: 1,
    };
    pub const TURBO: Self = Self {
        numerator: 5,
        denominator: 1,
    };
    pub const SUPER_TURBO: Self = Self {
        numerator: 500,
        denominator: 1,
    };
    pub const fn new(numerator: u32, denominator: u32) -> Option<Self> {
        if numerator == 0 || denominator == 0 {
            None
        } else {
            Some(Self {
                numerator,
                denominator,
            })
        }
    }
    fn source_time(self, elapsed_us: u64) -> u32 {
        (elapsed_us.saturating_mul(u64::from(self.numerator)) / u64::from(self.denominator))
            .min(u64::from(DURATION_US)) as u32
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Clip {
    pub index: u8,
    pub source_row: u8,
    pub winner: Winner,
    pub fps: u16,
    pub sample_count: u16,
    pub duration_us: u32,
    first_sample: u32,
    name: [u8; 32],
    name_len: u8,
}
impl Clip {
    const EMPTY: Self = Self {
        index: 0,
        source_row: 0,
        winner: Winner::Bottom,
        fps: 0,
        sample_count: 0,
        duration_us: 0,
        first_sample: 0,
        name: [0; 32],
        name_len: 0,
    };
    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub clip_index: u8,
    pub sample_index: u16,
    pub frame_id: u16,
    pub source_time_us: u32,
    /// The final frame remains drawable after completion; there is no auto-hide.
    pub finished: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_compressed_bytes: usize,
    pub max_rle_bytes: usize,
}
#[derive(Clone, Copy)]
struct Header {
    total: u32,
    unique: u32,
    timeline: u32,
    frame_index: u32,
    clip_index: u32,
    timeline_index: u32,
    dictionary_index: u32,
    payload_index: u32,
}

pub struct Player<'d, R: ReadAt> {
    reader: R,
    header: Header,
    clips: [Clip; CLIP_COUNT],
    palette: [u16; 256],
    dictionary: &'d [u8],
    limits: Limits,
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
fn end(start: u32, count: u32, stride: u32) -> Result<u32, FormatError> {
    start
        .checked_add(count.checked_mul(stride).ok_or(FormatError::Overflow)?)
        .ok_or(FormatError::Overflow)
}
fn read<R: ReadAt>(
    reader: &mut R,
    total: u32,
    at: u32,
    destination: &mut [u8],
) -> Result<(), Error<R::Error>> {
    let n = u32::try_from(destination.len()).map_err(|_| FormatError::Overflow)?;
    if at.checked_add(n).ok_or(FormatError::Overflow)? > total {
        return Err(FormatError::Bounds.into());
    }
    reader.read_exact_at(at, destination).map_err(Error::Read)
}
fn name_identity(name: &[u8]) -> Option<(u8, Winner)> {
    const NAMES: [&[u8]; 10] = [
        b"expand_v_0_4_bottom",
        b"expand_v_0_4_top",
        b"expand_v_1_3_bottom",
        b"expand_v_1_3_top",
        b"expand_v_2_2_bottom",
        b"expand_v_2_2_top",
        b"expand_v_3_1_bottom",
        b"expand_v_3_1_top",
        b"expand_v_4_0_bottom",
        b"expand_v_4_0_top",
    ];
    NAMES.iter().position(|n| *n == name).map(|i| {
        (
            (i / 2) as u8,
            if i % 2 == 0 {
                Winner::Bottom
            } else {
                Winner::Top
            },
        )
    })
}

impl<'d, R: ReadAt> Player<'d, R> {
    /// Validates all directories/timeline IDs once, then loads only the32KB
    /// dictionary,512B palette and10clip descriptors into bounded memory.
    pub fn open(mut reader: R, dictionary: &'d mut [u8]) -> Result<Self, Error<R::Error>> {
        let mut bytes = [0; 64];
        let capacity = reader.len();
        read(&mut reader, capacity, 0, &mut bytes)?;
        if &bytes[..8] != b"WVSL4D01"
            || u32_at(&bytes, 8) != u32::from(WIDTH)
            || u32_at(&bytes, 12) != u32::from(HEIGHT)
            || u32_at(&bytes, 16) != u32::from(FPS)
            || u32_at(&bytes, 20) != CLIP_COUNT as u32
            || u32_at(&bytes, 44) != 64
            || u32_at(&bytes, 60) != DICTIONARY_BYTES as u32
        {
            return Err(FormatError::Header.into());
        }
        let h = Header {
            total: u32_at(&bytes, 52),
            unique: u32_at(&bytes, 24),
            timeline: u32_at(&bytes, 28),
            frame_index: u32_at(&bytes, 32),
            clip_index: u32_at(&bytes, 36),
            timeline_index: u32_at(&bytes, 40),
            dictionary_index: u32_at(&bytes, 56),
            payload_index: u32_at(&bytes, 48),
        };
        if h.total > capacity
            || h.unique == 0
            || h.unique > CLIP_COUNT as u32 * u32::from(SAMPLE_COUNT)
            || h.timeline != CLIP_COUNT as u32 * u32::from(SAMPLE_COUNT)
            || h.frame_index != 576
            || h.clip_index != end(h.frame_index, h.unique, 12)?
            || h.timeline_index != end(h.clip_index, CLIP_COUNT as u32, 44)?
            || h.dictionary_index != end(h.timeline_index, h.timeline, 2)?
            || h.payload_index != end(h.dictionary_index, DICTIONARY_BYTES as u32, 1)?
            || h.payload_index >= h.total
        {
            return Err(FormatError::Header.into());
        }
        if dictionary.len() < DICTIONARY_BYTES {
            return Err(Error::BufferTooSmall {
                needed: DICTIONARY_BYTES,
                available: dictionary.len(),
            });
        }
        let mut palette_bytes = [0; 512];
        read(&mut reader, h.total, 64, &mut palette_bytes)?;
        let mut palette = [0; 256];
        for (i, p) in palette.iter_mut().enumerate() {
            *p = u16_at(&palette_bytes, i * 2);
        }
        let mut clips = [Clip::EMPTY; CLIP_COUNT];
        let mut seen = 0u16;
        let mut first = 0;
        for (i, clip) in clips.iter_mut().enumerate() {
            let mut b = [0; 44];
            read(
                &mut reader,
                h.total,
                end(h.clip_index, i as u32, 44)?,
                &mut b,
            )?;
            let len = b[..32].iter().position(|&x| x == 0).unwrap_or(32);
            if b[len..32].iter().any(|&x| x != 0) {
                return Err(FormatError::Clip.into());
            }
            let (row, winner) = name_identity(&b[..len]).ok_or(FormatError::Clip)?;
            let bit = 1u16 << (usize::from(row) * 2 + usize::from(winner == Winner::Top));
            if seen & bit != 0
                || u16_at(&b, 32) != FPS
                || u16_at(&b, 34) != u16::from(row)
                || u32_at(&b, 36) != first
                || u32_at(&b, 40) != u32::from(SAMPLE_COUNT)
            {
                return Err(FormatError::Clip.into());
            }
            seen |= bit;
            let mut name = [0; 32];
            name.copy_from_slice(&b[..32]);
            *clip = Clip {
                index: i as u8,
                source_row: row,
                winner,
                fps: FPS,
                sample_count: SAMPLE_COUNT,
                duration_us: DURATION_US,
                first_sample: first,
                name,
                name_len: len as u8,
            };
            first = end(first, u32::from(SAMPLE_COUNT), 1)?;
        }
        if seen != 0x03ff || first != h.timeline {
            return Err(FormatError::Clip.into());
        }
        let mut limits = Limits {
            max_compressed_bytes: 0,
            max_rle_bytes: 0,
        };
        let mut index_bytes = [0; 192];
        let mut next_payload = h.payload_index;
        let mut at = 0;
        while at < h.unique {
            let entries = (h.unique - at).min(16);
            let n = entries as usize * 12;
            read(
                &mut reader,
                h.total,
                end(h.frame_index, at, 12)?,
                &mut index_bytes[..n],
            )?;
            for e in index_bytes[..n].chunks_exact(12) {
                let off = u32_at(e, 0);
                let packed = u32_at(e, 4) as usize;
                let decoded = u32_at(e, 8) as usize;
                if off != next_payload
                    || packed == 0
                    || packed > MAX_COMPRESSED_BYTES
                    || decoded == 0
                    || decoded > MAX_RLE_BYTES
                {
                    return Err(FormatError::Frame.into());
                }
                next_payload = end(off, packed as u32, 1)?;
                if next_payload > h.total {
                    return Err(FormatError::Bounds.into());
                }
                limits.max_compressed_bytes = limits.max_compressed_bytes.max(packed);
                limits.max_rle_bytes = limits.max_rle_bytes.max(decoded);
            }
            at += entries;
        }
        if h.total - next_payload > 3 {
            return Err(FormatError::Frame.into());
        }
        let mut timeline = [0; 64];
        at = 0;
        while at < h.timeline {
            let n = (h.timeline - at).min(32);
            read(
                &mut reader,
                h.total,
                end(h.timeline_index, at, 2)?,
                &mut timeline[..n as usize * 2],
            )?;
            for b in timeline[..n as usize * 2].chunks_exact(2) {
                if u32::from(u16_at(b, 0)) >= h.unique {
                    return Err(FormatError::Frame.into());
                }
            }
            at += n;
        }
        read(
            &mut reader,
            h.total,
            h.dictionary_index,
            &mut dictionary[..DICTIONARY_BYTES],
        )?;
        Ok(Self {
            reader,
            header: h,
            clips,
            palette,
            dictionary: &dictionary[..DICTIONARY_BYTES],
            limits,
        })
    }
    pub fn clips(&self) -> &[Clip; CLIP_COUNT] {
        &self.clips
    }
    pub fn limits(&self) -> Limits {
        self.limits
    }
    pub fn unique_frames(&self) -> u16 {
        self.header.unique as u16
    }
    pub fn pack_bytes(&self) -> u32 {
        self.header.total
    }
    pub fn clip_for(&self, row: u8, winner: Winner) -> Option<u8> {
        self.clips
            .iter()
            .find(|c| c.source_row == row && c.winner == winner)
            .map(|c| c.index)
    }
    pub fn into_reader(self) -> R {
        self.reader
    }
    /// Reconstitute a validated caller-owned decoded-frame cache. The palette
    /// remains owned by this player; no cache may supply unchecked RLE spans.
    pub fn cached_frame<'a>(
        &'a self,
        frame_id: u16,
        rle: &'a [u8],
    ) -> Result<Frame<'a>, FormatError> {
        if u32::from(frame_id) >= self.header.unique {
            return Err(FormatError::Frame);
        }
        validate_rle(rle)?;
        Ok(Frame {
            frame_id,
            rle,
            palette: &self.palette,
        })
    }

    pub fn at_time(
        &mut self,
        clip_index: u8,
        elapsed_us: u64,
        rate: Rate,
    ) -> Result<Selection, Error<R::Error>> {
        let clip = *self
            .clips
            .get(clip_index as usize)
            .ok_or(FormatError::Clip)?;
        let source_time_us = rate.source_time(elapsed_us);
        let sample_index = if source_time_us >= DURATION_US {
            SAMPLE_COUNT - 1
        } else {
            (u64::from(source_time_us) * u64::from(clip.fps) / 1_000_000)
                .min(u64::from(SAMPLE_COUNT - 2)) as u16
        };
        let mut selection = self.at_index(clip_index, sample_index)?;
        selection.source_time_us = source_time_us;
        selection.finished = source_time_us >= DURATION_US;
        Ok(selection)
    }
    /// Retains timeline indices even when adjacent samples reference one image.
    pub fn at_index(
        &mut self,
        clip_index: u8,
        sample_index: u16,
    ) -> Result<Selection, Error<R::Error>> {
        let clip = *self
            .clips
            .get(clip_index as usize)
            .ok_or(FormatError::Clip)?;
        if sample_index >= clip.sample_count {
            return Err(FormatError::Frame.into());
        }
        let mut b = [0; 2];
        read(
            &mut self.reader,
            self.header.total,
            end(
                self.header.timeline_index,
                clip.first_sample + u32::from(sample_index),
                2,
            )?,
            &mut b,
        )?;
        let frame_id = u16_at(&b, 0);
        if u32::from(frame_id) >= self.header.unique {
            return Err(FormatError::Frame.into());
        }
        let finished = sample_index == SAMPLE_COUNT - 1;
        let source_time_us = if finished {
            DURATION_US
        } else {
            (u64::from(sample_index) * 1_000_000).div_ceil(u64::from(FPS)) as u32
        };
        Ok(Selection {
            clip_index,
            sample_index,
            frame_id,
            source_time_us,
            finished,
        })
    }
    pub fn decode<'a>(
        &'a mut self,
        selection: Selection,
        compressed: &mut [u8],
        rle: &'a mut [u8],
    ) -> Result<Frame<'a>, Error<R::Error>> {
        // A Selection may be constructed externally; validate it against its
        // timeline before trusting its frame ID.
        let expected = self.at_index(selection.clip_index, selection.sample_index)?;
        if expected.frame_id != selection.frame_id {
            return Err(FormatError::Frame.into());
        }
        self.decode_id(selection.frame_id, compressed, rle)
    }
    pub fn decode_id<'a>(
        &'a mut self,
        frame_id: u16,
        compressed: &mut [u8],
        rle: &'a mut [u8],
    ) -> Result<Frame<'a>, Error<R::Error>> {
        if u32::from(frame_id) >= self.header.unique {
            return Err(FormatError::Frame.into());
        }
        let mut b = [0; 12];
        read(
            &mut self.reader,
            self.header.total,
            end(self.header.frame_index, u32::from(frame_id), 12)?,
            &mut b,
        )?;
        let off = u32_at(&b, 0);
        let n = u32_at(&b, 4) as usize;
        let decoded = u32_at(&b, 8) as usize;
        // Recheck after startup: readers may represent mutable external flash.
        if off < self.header.payload_index
            || n == 0
            || n > MAX_COMPRESSED_BYTES
            || decoded == 0
            || decoded > MAX_RLE_BYTES
        {
            return Err(FormatError::Frame.into());
        }
        if n > compressed.len() {
            return Err(Error::BufferTooSmall {
                needed: n,
                available: compressed.len(),
            });
        }
        if decoded > rle.len() {
            return Err(Error::BufferTooSmall {
                needed: decoded,
                available: rle.len(),
            });
        }
        read(
            &mut self.reader,
            self.header.total,
            off,
            &mut compressed[..n],
        )?;
        let got = lz4(&compressed[..n], &mut rle[..decoded], self.dictionary)?;
        if got != decoded {
            return Err(FormatError::Lz4.into());
        }
        validate_rle(&rle[..decoded])?;
        Ok(Frame {
            frame_id,
            rle: &rle[..decoded],
            palette: &self.palette,
        })
    }
}

fn lz4_length(input: &[u8], at: &mut usize, initial: usize) -> Result<usize, FormatError> {
    let mut n = initial;
    if initial == 15 {
        loop {
            let b = *input.get(*at).ok_or(FormatError::Lz4)?;
            *at += 1;
            n = n.checked_add(b as usize).ok_or(FormatError::Overflow)?;
            if b != 255 {
                break;
            }
        }
    }
    Ok(n)
}
fn lz4(input: &[u8], output: &mut [u8], dictionary: &[u8]) -> Result<usize, FormatError> {
    let mut ip = 0;
    let mut op = 0usize;
    while ip < input.len() {
        let token = input[ip];
        ip += 1;
        let n = lz4_length(input, &mut ip, (token >> 4) as usize)?;
        let src_end = ip.checked_add(n).ok_or(FormatError::Overflow)?;
        let dst_end = op.checked_add(n).ok_or(FormatError::Overflow)?;
        output
            .get_mut(op..dst_end)
            .ok_or(FormatError::Lz4)?
            .copy_from_slice(input.get(ip..src_end).ok_or(FormatError::Lz4)?);
        ip = src_end;
        op = dst_end;
        if ip == input.len() {
            return Ok(op);
        }
        let bytes = input.get(ip..ip + 2).ok_or(FormatError::Lz4)?;
        let offset = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]));
        ip += 2;
        if offset == 0 || offset > dictionary.len() + op {
            return Err(FormatError::Lz4);
        }
        let n = lz4_length(input, &mut ip, (token & 15) as usize)?
            .checked_add(4)
            .ok_or(FormatError::Overflow)?;
        let finish = op.checked_add(n).ok_or(FormatError::Overflow)?;
        if finish > output.len() {
            return Err(FormatError::Lz4);
        }
        let source = dictionary.len() + op - offset;
        if source < dictionary.len() {
            let n = n.min(dictionary.len() - source);
            output[op..op + n].copy_from_slice(&dictionary[source..source + n]);
            op += n;
        }
        let rest = finish - op;
        if rest > 0 {
            if offset == 1 {
                let byte = output[op - 1];
                output[op..finish].fill(byte);
                op = finish;
            } else if rest <= offset {
                output.copy_within(op - offset..op - offset + rest, op);
                op = finish;
            } else {
                while op < finish {
                    output[op] = output[op - offset];
                    op += 1;
                }
            }
        }
    }
    Ok(op)
}
/// Shared checked decoder for the separate original numeric glyph pack.
pub(crate) fn decode_raw_lz4(
    input: &[u8],
    output: &mut [u8],
    dictionary: &[u8],
) -> Result<usize, FormatError> {
    lz4(input, output, dictionary)
}
fn validate_rle(bytes: &[u8]) -> Result<(), FormatError> {
    let mut at = 0;
    for _ in 0..HEIGHT {
        let mut x = 0usize;
        while x < usize::from(WIDTH) {
            let op = *bytes.get(at).ok_or(FormatError::Rle)?;
            at += 1;
            let n = usize::from(op & 127) + 1;
            x = x.checked_add(n).ok_or(FormatError::Overflow)?;
            if x > usize::from(WIDTH) {
                return Err(FormatError::Rle);
            }
            if op & 128 == 0 {
                let finish = at.checked_add(n).ok_or(FormatError::Overflow)?;
                let p = bytes.get(at..finish).ok_or(FormatError::Rle)?;
                if p.contains(&0) {
                    return Err(FormatError::Rle);
                }
                at = finish;
            }
        }
    }
    if at != bytes.len() {
        return Err(FormatError::Rle);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlitError {
    Destination,
    Clip,
}
pub struct Span<'a> {
    pub x: u16,
    pub y: u16,
    pub indices: &'a [u8],
}
pub struct Frame<'a> {
    pub frame_id: u16,
    rle: &'a [u8],
    palette: &'a [u16; 256],
}
impl Frame<'_> {
    pub fn rle(&self) -> &[u8] {
        self.rle
    }
    pub fn palette(&self) -> &[u16; 256] {
        self.palette
    }
    /// No allocations and no159x275intermediate image. Skipped pixels remain
    /// untouched; every emitted index is nonzero after validation.
    pub fn spans(&self, mut paint: impl FnMut(Span<'_>)) {
        let mut at = 0;
        for y in 0..HEIGHT {
            let mut x = 0u16;
            while x < WIDTH {
                let op = self.rle[at];
                at += 1;
                let n = u16::from(op & 127) + 1;
                if op & 128 == 0 {
                    paint(Span {
                        x,
                        y,
                        indices: &self.rle[at..at + usize::from(n)],
                    });
                    at += usize::from(n);
                }
                x += n;
            }
        }
    }
    /// The clip is the overall grid/display, NEVER the current reel column.
    /// Supply x=gridX+column*61-44,y=gridY for the canonical body placement.
    pub fn blit_rgb565(
        &self,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        x: i32,
        y: i32,
        clip: Rect,
    ) -> Result<usize, BlitError> {
        self.blit_rgb565_alpha(dst, stride, height, x, y, clip, 255)
    }
    /// Original cleanup fades overlay opacity, leaving underlying reels live.
    pub fn blit_rgb565_alpha(
        &self,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        x: i32,
        y: i32,
        clip: Rect,
        alpha: u8,
    ) -> Result<usize, BlitError> {
        if stride == 0
            || height == 0
            || stride.checked_mul(height).ok_or(BlitError::Destination)? > dst.len()
            || stride > i32::MAX as usize
            || height > i32::MAX as usize
        {
            return Err(BlitError::Destination);
        }
        if clip.right < clip.left || clip.bottom < clip.top {
            return Err(BlitError::Clip);
        }
        let left = i64::from(clip.left).max(0);
        let right = i64::from(clip.right).min(stride as i64);
        let top = i64::from(clip.top).max(0);
        let bottom = i64::from(clip.bottom).min(height as i64);
        let mut painted = 0;
        if right <= left || bottom <= top {
            return Ok(0);
        }
        self.spans(|span| {
            let yy = i64::from(y) + i64::from(span.y);
            if yy < top || yy >= bottom {
                return;
            }
            let xx = i64::from(x) + i64::from(span.x);
            let start = left.max(xx);
            let finish = right.min(xx + span.indices.len() as i64);
            if finish <= start {
                return;
            }
            let skip = (start - xx) as usize;
            let n = (finish - start) as usize;
            let out = yy as usize * stride + start as usize;
            for i in 0..n {
                let color = self.palette[span.indices[skip + i] as usize];
                if alpha == 255 {
                    dst[out + i] = color;
                } else if alpha != 0 {
                    let previous = dst[out + i];
                    let a = u32::from(alpha);
                    let mix = |shift: u32, mask: u32| {
                        ((((u32::from(color) >> shift) & mask) * a
                            + ((u32::from(previous) >> shift) & mask) * (255 - a)
                            + 127)
                            / 255)
                            << shift
                    };
                    dst[out + i] = (mix(11, 31) | mix(5, 63) | mix(0, 31)) as u16;
                }
            }
            painted += n;
        });
        Ok(painted)
    }
}

//! Numeric overlay for the original WVSMET02/WVSGFX02 assets.
//! Uses original slot offsets, bone affine matrices,RGBA and source draw order.
//! No font or numeral is synthesized; unsupported multiplier values are errors.
use crate::body_player::{
    self, CLIP_COUNT, Clip, DURATION_US, FPS, ReadAt, Rect, SAMPLE_COUNT, Selection, Winner,
};
pub const VALUES: [u16; 13] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 25, 50, 100];
pub const GLYPH_COUNT: usize = 26;
pub const MAX_GLYPH_BYTES: usize = 17_922;
/// Raw WVSGFX02 glyphs remain RGB565A8; the private cache expands them once.
pub const MAX_CACHED_GLYPH_BYTES: usize = MAX_GLYPH_BYTES / 3 * 4;
pub const MAX_COMPRESSED_GLYPH_BYTES: usize = 10_860;
pub const MAX_ANCHORS: usize = 10;
const FRAME_COUNT: u32 = 1640;
const ANCHOR_COUNT: u32 = 2655;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    Header,
    Bounds,
    Overflow,
    Clip,
    Frame,
    Anchor,
    Binding,
    Glyph,
    Blend,
    UnsupportedValue(u16),
    Lz4,
    Destination,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<M, G> {
    MetadataRead(M),
    GlyphRead(G),
    Format(FormatError),
    BufferTooSmall { needed: usize, available: usize },
}
impl<M, G> From<FormatError> for Error<M, G> {
    fn from(e: FormatError) -> Self {
        Self::Format(e)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheError {
    Slots,
    BufferTooSmall,
}

/// Own the arena exclusively while the cache is live. It may reside in PSRAM.
/// One slot is minimal; four slots retain both values' regular/light textures.
/// Up to26slots can cache all original glyphs when PSRAM permits.
/// Clear the keys before using the arena for any other purpose or asset pack.
pub struct GlyphCache<'a, const N: usize> {
    arena: &'a mut [u8],
    keys: [u16; N],
    sizes: [usize; N],
    next: usize,
}
impl<'a, const N: usize> GlyphCache<'a, N> {
    pub fn new(arena: &'a mut [u8]) -> Result<Self, CacheError> {
        if N == 0 || N > GLYPH_COUNT {
            return Err(CacheError::Slots);
        }
        if arena.len() < N * MAX_CACHED_GLYPH_BYTES {
            return Err(CacheError::BufferTooSmall);
        }
        Ok(Self {
            arena,
            keys: [u16::MAX; N],
            sizes: [0; N],
            next: 0,
        })
    }
    pub fn clear(&mut self) {
        self.keys.fill(u16::MAX);
        self.sizes.fill(0);
        self.next = 0;
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub value: u16,
    pub light: bool,
    pub width: u16,
    pub height: u16,
    pub native_width: u16,
    pub native_height: u16,
    offset: u32,
    packed: u32,
    decoded: u32,
}
impl Glyph {
    const EMPTY: Self = Self {
        value: 0,
        light: false,
        width: 0,
        height: 0,
        native_width: 0,
        native_height: 0,
        offset: 0,
        packed: 0,
        decoded: 0,
    };
}
#[derive(Clone, Copy, Debug)]
struct Binding {
    x: i32,
    y: i32,
    width: u16,
    height: u16,
    glyph: u16,
}
impl Binding {
    const EMPTY: Self = Self {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
        glyph: 0,
    };
}
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub x_q10: i32,
    pub y_q10: i32,
    pub basis_q12: [i16; 4],
    pub rgba: [u8; 4],
    pub slot: u8,
    pub draw_order: u8,
    pub blend: u8,
}
impl Anchor {
    const EMPTY: Self = Self {
        x_q10: 0,
        y_q10: 0,
        basis_q12: [0; 4],
        rgba: [0; 4],
        slot: 0,
        draw_order: 0,
        blend: 0,
    };
}
pub struct NumericFrame {
    pub anchors: [Anchor; MAX_ANCHORS],
    pub count: u8,
}
#[derive(Clone, Copy)]
struct NumericClip {
    first_frame: u32,
    winner: Winner,
}
impl NumericClip {
    const EMPTY: Self = Self {
        first_frame: 0,
        winner: Winner::Bottom,
    };
}
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub top_left: [f32; 2],
    pub x_axis: [f32; 2],
    pub y_axis: [f32; 2],
}
impl Quad {
    pub fn corners(self) -> [[f32; 2]; 4] {
        let p = self.top_left;
        let x = self.x_axis;
        let y = self.y_axis;
        [
            p,
            [p[0] + x[0], p[1] + x[1]],
            [p[0] + x[0] + y[0], p[1] + x[1] + y[1]],
            [p[0] + y[0], p[1] + y[1]],
        ]
    }
}
#[derive(Clone, Copy, Debug)]
pub struct DrawParams {
    pub winner_value: u16,
    pub opponent_value: u16,
    /// Column left, NOT body canvas left.
    pub origin_x: i32,
    pub origin_y: i32,
    pub opacity: u8,
    pub clip: Rect,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawStats {
    pub active_anchors: usize,
    pub blended_pixels: usize,
    pub glyph_decodes: usize,
}

pub struct NumericPlayer<M: ReadAt, G: ReadAt> {
    metadata: M,
    glyph_reader: G,
    metadata_total: u32,
    glyph_total: u32,
    frame_index: u32,
    anchor_index: u32,
    clips: [NumericClip; CLIP_COUNT],
    bindings: [Binding; 130],
    glyphs: [Glyph; GLYPH_COUNT],
    projection: [f32; 2],
}
fn u16at(b: &[u8], p: usize) -> u16 {
    u16::from_le_bytes([b[p], b[p + 1]])
}
fn u32at(b: &[u8], p: usize) -> u32 {
    u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
}
fn i32at(b: &[u8], p: usize) -> i32 {
    u32at(b, p) as i32
}
fn bounds(at: u32, n: usize, total: u32) -> Result<(), FormatError> {
    let n = u32::try_from(n).map_err(|_| FormatError::Overflow)?;
    if at.checked_add(n).ok_or(FormatError::Overflow)? > total {
        return Err(FormatError::Bounds);
    }
    Ok(())
}
fn value_index(value: u16) -> Result<usize, FormatError> {
    VALUES
        .iter()
        .position(|&v| v == value)
        .ok_or(FormatError::UnsupportedValue(value))
}
fn anchor(b: &[u8]) -> Result<Anchor, FormatError> {
    if b[20] >= 10 || b[21] > 1 || b[23] != 0 || b[19] == 0 {
        return Err(if b[21] > 1 {
            FormatError::Blend
        } else {
            FormatError::Anchor
        });
    }
    Ok(Anchor {
        x_q10: i32at(b, 0),
        y_q10: i32at(b, 4),
        basis_q12: [
            u16at(b, 8) as i16,
            u16at(b, 10) as i16,
            u16at(b, 12) as i16,
            u16at(b, 14) as i16,
        ],
        rgba: [b[16], b[17], b[18], b[19]],
        slot: b[20],
        draw_order: b[22],
        blend: b[21],
    })
}
impl<M: ReadAt, G: ReadAt> NumericPlayer<M, G> {
    pub fn open(
        mut metadata: M,
        mut glyph_reader: G,
        body_clips: &[Clip; CLIP_COUNT],
    ) -> Result<Self, Error<M::Error, G::Error>> {
        let (mut m, mut g) = ([0u8; 64], [0u8; 64]);
        if metadata.len() < 64 || glyph_reader.len() < 64 {
            return Err(FormatError::Header.into());
        }
        metadata
            .read_exact_at(0, &mut m)
            .map_err(Error::MetadataRead)?;
        glyph_reader
            .read_exact_at(0, &mut g)
            .map_err(Error::GlyphRead)?;
        let (mt, gt) = (u32at(&m, 8), u32at(&g, 32));
        if &m[..8] != b"WVSMET02"
            || u32at(&m, 12) != 2
            || u32at(&m, 16) != 10
            || u32at(&m, 20) != FRAME_COUNT
            || u32at(&m, 24) != ANCHOR_COUNT
            || u32at(&m, 28) != 64
            || u32at(&m, 32) != 544
            || u32at(&m, 36) != 7104
            || u32at(&m, 40) != 70824
            || u32at(&m, 44) != 72904
            || u32at(&m, 48) != 10
            || u32at(&m, 52) != 13
            || mt != 72932
            || mt > metadata.len()
            || &g[..8] != b"WVSGFX02"
            || u32at(&g, 8) != 1
            || u32at(&g, 12) != 26
            || u32at(&g, 16) != 64
            || u32at(&g, 20) != 688
            || gt > glyph_reader.len()
            || gt < 688
            || u32at(&m, 56) == 0
            || u32at(&m, 60) == 0
            || u32at(&m, 56) != u32at(&g, 24)
            || u32at(&m, 60) != u32at(&g, 28)
        {
            return Err(FormatError::Header.into());
        }
        let mut result = Self {
            metadata,
            glyph_reader,
            metadata_total: mt,
            glyph_total: gt,
            frame_index: 544,
            anchor_index: 7104,
            clips: [NumericClip::EMPTY; CLIP_COUNT],
            bindings: [Binding::EMPTY; 130],
            glyphs: [Glyph::EMPTY; GLYPH_COUNT],
            projection: [
                u32at(&m, 56) as f32 / 16_777_216.0,
                u32at(&m, 60) as f32 / 16_777_216.0,
            ],
        };
        for (i, clip) in body_clips.iter().enumerate() {
            let mut b = [0u8; 48];
            result.mread(64 + i as u32 * 48, &mut b)?;
            let len = b[..32].iter().position(|&v| v == 0).unwrap_or(32);
            if &b[..len] != clip.name().as_bytes()
                || b[len..32].iter().any(|&x| x != 0)
                || u16at(&b, 32) != FPS
                || u16at(&b, 34) != u16::from(clip.source_row)
                || u32at(&b, 36) != i as u32 * u32::from(SAMPLE_COUNT)
                || u32at(&b, 40) != u32::from(SAMPLE_COUNT)
                || u32at(&b, 44) != DURATION_US
            {
                return Err(FormatError::Clip.into());
            }
            result.clips[i] = NumericClip {
                first_frame: u32at(&b, 36),
                winner: clip.winner,
            };
        }
        let mut next_payload = 688;
        for i in 0..GLYPH_COUNT {
            let mut b = [0; 24];
            result.gread(64 + i as u32 * 24, &mut b)?;
            let info = Glyph {
                value: u16at(&b, 0),
                light: u16at(&b, 2) != 0,
                width: u16at(&b, 4),
                height: u16at(&b, 6),
                native_width: u16at(&b, 8),
                native_height: u16at(&b, 10),
                offset: u32at(&b, 12),
                packed: u32at(&b, 16),
                decoded: u32at(&b, 20),
            };
            let decoded = u32::from(info.width)
                .checked_mul(u32::from(info.height))
                .and_then(|v| v.checked_mul(3))
                .ok_or(FormatError::Overflow)?;
            if info.value != VALUES[i % 13]
                || u16at(&b, 2) != u16::from(i >= 13)
                || info.width == 0
                || info.height == 0
                || info.native_width == 0
                || info.native_height == 0
                || info.offset != next_payload
                || info.packed == 0
                || info.packed as usize > MAX_COMPRESSED_GLYPH_BYTES
                || info.decoded != decoded
                || decoded as usize > MAX_GLYPH_BYTES
            {
                return Err(FormatError::Glyph.into());
            }
            bounds(info.offset, info.packed as usize, gt)?;
            next_payload = info
                .offset
                .checked_add(info.packed)
                .ok_or(FormatError::Overflow)?;
            result.glyphs[i] = info;
        }
        if gt - next_payload > 3 {
            return Err(FormatError::Glyph.into());
        }
        for slot in 0..10 {
            for vi in 0..13 {
                let mut b = [0; 16];
                let i = slot * 13 + vi;
                result.mread(70824 + i as u32 * 16, &mut b)?;
                let bind = Binding {
                    x: i32at(&b, 0),
                    y: i32at(&b, 4),
                    width: u16at(&b, 8),
                    height: u16at(&b, 10),
                    glyph: u16at(&b, 12),
                };
                let expected = vi + if slot % 5 == 4 { 13 } else { 0 };
                if usize::from(bind.glyph) != expected
                    || usize::from(b[14]) != slot
                    || usize::from(b[15]) != vi
                    || bind.width != result.glyphs[expected].native_width
                    || bind.height != result.glyphs[expected].native_height
                {
                    return Err(FormatError::Binding.into());
                }
                result.bindings[i] = bind;
            }
        }
        let mut values = [0; 26];
        result.mread(72904, &mut values)?;
        for (i, &v) in VALUES.iter().enumerate() {
            if u16at(&values, i * 2) != v {
                return Err(FormatError::Binding.into());
            }
        }
        let mut next = 0;
        for i in 0..FRAME_COUNT {
            let frame = result.frame(i)?;
            let mut f = [0; 4];
            result.mread(544 + i * 4, &mut f)?;
            if u32::from(u16at(&f, 0)) != next {
                return Err(FormatError::Frame.into());
            }
            next += u32::from(frame.count);
        }
        if next != ANCHOR_COUNT {
            return Err(FormatError::Frame.into());
        }
        Ok(result)
    }
    fn mread(&mut self, at: u32, b: &mut [u8]) -> Result<(), Error<M::Error, G::Error>> {
        bounds(at, b.len(), self.metadata_total)?;
        self.metadata
            .read_exact_at(at, b)
            .map_err(Error::MetadataRead)
    }
    fn gread(&mut self, at: u32, b: &mut [u8]) -> Result<(), Error<M::Error, G::Error>> {
        bounds(at, b.len(), self.glyph_total)?;
        self.glyph_reader
            .read_exact_at(at, b)
            .map_err(Error::GlyphRead)
    }
    pub fn glyphs(&self) -> &[Glyph; GLYPH_COUNT] {
        &self.glyphs
    }
    fn frame(&mut self, index: u32) -> Result<NumericFrame, Error<M::Error, G::Error>> {
        if index >= FRAME_COUNT {
            return Err(FormatError::Frame.into());
        }
        let mut f = [0; 4];
        self.mread(self.frame_index + index * 4, &mut f)?;
        let first = u32::from(u16at(&f, 0));
        let count = f[2];
        if usize::from(count) > MAX_ANCHORS || f[3] != 0 || first + u32::from(count) > ANCHOR_COUNT
        {
            return Err(FormatError::Frame.into());
        }
        let mut bytes = [0u8; MAX_ANCHORS * 24];
        self.mread(
            self.anchor_index + first * 24,
            &mut bytes[..usize::from(count) * 24],
        )?;
        let mut frame = NumericFrame {
            anchors: [Anchor::EMPTY; MAX_ANCHORS],
            count,
        };
        let mut seen = 0u16;
        let mut previous = None;
        for i in 0..usize::from(count) {
            let a = anchor(&bytes[i * 24..i * 24 + 24])?;
            let bit = 1u16 << a.slot;
            if seen & bit != 0 || previous.is_some_and(|p| a.draw_order <= p) {
                return Err(FormatError::Anchor.into());
            }
            seen |= bit;
            previous = Some(a.draw_order);
            frame.anchors[i] = a;
        }
        Ok(frame)
    }
    pub fn read_frame(
        &mut self,
        selection: Selection,
    ) -> Result<NumericFrame, Error<M::Error, G::Error>> {
        let c = self
            .clips
            .get(usize::from(selection.clip_index))
            .ok_or(FormatError::Clip)?;
        if selection.sample_index >= SAMPLE_COUNT {
            return Err(FormatError::Frame.into());
        }
        self.frame(c.first_frame + u32::from(selection.sample_index))
    }
    fn quad(&self, a: Anchor, b: Binding, origin: [i32; 2]) -> Quad {
        let [x, y] = [
            a.x_q10 as f32 / 1024.0 + origin[0] as f32,
            a.y_q10 as f32 / 1024.0 + origin[1] as f32,
        ];
        let [aa, bb, cc, dd] = a.basis_q12.map(|v| f32::from(v) / 4096.0);
        let [sx, sy] = self.projection;
        let lx = b.x as f32 / 1024.0 - f32::from(b.width) / 2.0;
        let ly = b.y as f32 / 1024.0 + f32::from(b.height) / 2.0;
        Quad {
            top_left: [x + sx * (aa * lx + bb * ly), y - sy * (cc * lx + dd * ly)],
            x_axis: [sx * aa * f32::from(b.width), -sy * cc * f32::from(b.width)],
            y_axis: [
                -sx * bb * f32::from(b.height),
                sy * dd * f32::from(b.height),
            ],
        }
    }
    fn texture<'a, const N: usize>(
        &mut self,
        id: u16,
        compressed: &mut [u8],
        cache: &'a mut GlyphCache<'_, N>,
    ) -> Result<(&'a [u8], bool), Error<M::Error, G::Error>> {
        let info = *self.glyphs.get(usize::from(id)).ok_or(FormatError::Glyph)?;
        if let Some(slot) = cache.keys.iter().position(|&k| k == id) {
            let start = slot * MAX_CACHED_GLYPH_BYTES;
            return Ok((&cache.arena[start..start + cache.sizes[slot]], false));
        }
        if compressed.len() < info.packed as usize {
            return Err(Error::BufferTooSmall {
                needed: info.packed as usize,
                available: compressed.len(),
            });
        }
        self.gread(info.offset, &mut compressed[..info.packed as usize])?;
        let slot = cache.next;
        let start = slot * MAX_CACHED_GLYPH_BYTES;
        let got = body_player::decode_raw_lz4(
            &compressed[..info.packed as usize],
            &mut cache.arena[start..start + info.decoded as usize],
            &[],
        )
        .map_err(|_| FormatError::Lz4)?;
        if got != info.decoded as usize {
            return Err(FormatError::Lz4.into());
        }
        let cached = got / 3 * 4;
        expand_rgba_in_place(&mut cache.arena[start..start + cached], got);
        cache.keys[slot] = id;
        cache.sizes[slot] = cached;
        cache.next = (slot + 1) % N;
        Ok((&cache.arena[start..start + cached], true))
    }
    pub fn draw<const N: usize>(
        &mut self,
        selection: Selection,
        params: DrawParams,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        compressed: &mut [u8],
        cache: &mut GlyphCache<'_, N>,
    ) -> Result<DrawStats, Error<M::Error, G::Error>> {
        self.draw_masked(
            selection,
            params,
            dst,
            stride,
            height,
            compressed,
            cache,
            |_, _| true,
        )
    }
    /// Draw only accepted destination pixels. Coordinates are global x/y in
    /// `dst`, after destination/clip/UV bounds, before bilinear texture sampling.
    /// Skipped pixels retain their underlay and the original float progression
    /// and anchor order are unchanged. Glyphs still populate the same cache.
    pub fn draw_masked<const N: usize>(
        &mut self,
        selection: Selection,
        params: DrawParams,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        compressed: &mut [u8],
        cache: &mut GlyphCache<'_, N>,
        mut accept: impl FnMut(usize, usize) -> bool,
    ) -> Result<DrawStats, Error<M::Error, G::Error>> {
        if stride == 0
            || height == 0
            || stride.checked_mul(height).ok_or(FormatError::Destination)? > dst.len()
            || stride > i32::MAX as usize
            || height > i32::MAX as usize
            || params.clip.right < params.clip.left
            || params.clip.bottom < params.clip.top
        {
            return Err(FormatError::Destination.into());
        }
        let win = value_index(params.winner_value)?;
        let lose = value_index(params.opponent_value)?;
        let frame = self.read_frame(selection)?;
        let winner = self.clips[usize::from(selection.clip_index)].winner;
        let mut stats = DrawStats {
            active_anchors: usize::from(frame.count),
            ..DrawStats::default()
        };
        if params.opacity == 0 {
            return Ok(stats);
        }
        for a in &frame.anchors[..usize::from(frame.count)] {
            let side = if a.slot < 5 {
                Winner::Bottom
            } else {
                Winner::Top
            };
            let vi = if side == winner { win } else { lose };
            let binding = self.bindings[usize::from(a.slot) * 13 + vi];
            let glyph = self.glyphs[usize::from(binding.glyph)];
            let quad = self.quad(*a, binding, [params.origin_x, params.origin_y]);
            let (texture, loaded) = self.texture(binding.glyph, compressed, cache)?;
            stats.glyph_decodes += usize::from(loaded);
            stats.blended_pixels += paint(
                dst,
                stride,
                height,
                params.clip,
                quad,
                texture,
                glyph.width,
                glyph.height,
                a.rgba,
                params.opacity,
                a.blend,
                &mut accept,
            );
        }
        Ok(stats)
    }
}

fn floor_i32(x: f32) -> i32 {
    let n = x as i32;
    if x < n as f32 { n.saturating_sub(1) } else { n }
}
fn ceil_i32(x: f32) -> i32 {
    let n = x as i32;
    if x > n as f32 { n.saturating_add(1) } else { n }
}
const fn channel_table<const N: usize>(maximum: u32) -> [u8; N] {
    let mut result = [0; N];
    let mut i = 0;
    while i < N {
        result[i] = (i as u32 * 255 / maximum) as u8;
        i += 1;
    }
    result
}
const RGB5: [u8; 32] = channel_table::<32>(31);
const RGB6: [u8; 64] = channel_table::<64>(63);

/// Expand backwards so the existing three-byte source never needs another
/// arena. The original floor(c*255/max) conversion and straight alpha remain
/// exact; only their execution time moves from every sample to cache insertion.
fn expand_rgba_in_place(texture: &mut [u8], raw_bytes: usize) {
    for pixel in (0..raw_bytes / 3).rev() {
        let at = pixel * 3;
        let color = u16at(texture, at);
        let alpha = texture[at + 2];
        let to = pixel * 4;
        texture[to] = RGB5[usize::from(color >> 11)];
        texture[to + 1] = RGB6[usize::from((color >> 5) & 63)];
        texture[to + 2] = RGB5[usize::from(color & 31)];
        texture[to + 3] = alpha;
    }
}

#[inline(always)]
fn rgba(texture: impl Texels, width: u16, height: u16, x: i32, y: i32) -> [u32; 4] {
    let x = x.clamp(0, i32::from(width) - 1) as usize;
    let y = y.clamp(0, i32::from(height) - 1) as usize;
    texture.pixel(y * usize::from(width) + x)
}
trait Texels: Copy {
    fn pixel(self, index: usize) -> [u32; 4];
}
#[derive(Clone, Copy)]
struct ByteTexels<'a>(&'a [u8]);
impl Texels for ByteTexels<'_> {
    #[inline(always)]
    fn pixel(self, index: usize) -> [u32; 4] {
        let at = index * 4;
        let c = &self.0[at..at + 4];
        [
            u32::from(c[0]),
            u32::from(c[1]),
            u32::from(c[2]),
            u32::from(c[3]),
        ]
    }
}
#[cfg(target_endian = "little")]
#[derive(Clone, Copy)]
struct AlignedTexels<'a>(&'a [u32]);
#[cfg(target_endian = "little")]
impl Texels for AlignedTexels<'_> {
    #[inline(always)]
    fn pixel(self, index: usize) -> [u32; 4] {
        let c = self.0[index];
        [c & 255, (c >> 8) & 255, (c >> 16) & 255, c >> 24]
    }
}
fn sample(texture: impl Texels, w: u16, h: u16, u: f32, v: f32) -> [u32; 4] {
    let tx = u * f32::from(w) - 0.5;
    let ty = v * f32::from(h) - 0.5;
    let x = floor_i32(tx);
    let y = floor_i32(ty);
    let fx = ((tx - x as f32) * 256.0).clamp(0.0, 256.0) as u32;
    let fy = ((ty - y as f32) * 256.0).clamp(0.0, 256.0) as u32;
    let c = [
        rgba(texture, w, h, x, y),
        rgba(texture, w, h, x + 1, y),
        rgba(texture, w, h, x, y + 1),
        rgba(texture, w, h, x + 1, y + 1),
    ];
    let weights = [
        (256 - fx) * (256 - fy),
        fx * (256 - fy),
        (256 - fx) * fy,
        fx * fy,
    ];
    let mut out = [0; 4];
    for k in 0..4 {
        out[k] = (c[0][k] * weights[0]
            + c[1][k] * weights[1]
            + c[2][k] * weights[2]
            + c[3][k] * weights[3]
            + 32768)
            >> 16;
    }
    out
}
/// Exact round(value/255) for the complete blend numerator range0..=65025.
#[inline(always)]
fn rounded_255(value: u32) -> u32 {
    let biased = value + 128;
    (biased + (biased >> 8)) >> 8
}
#[inline(always)]
fn pack_rgb(color: [u32; 3]) -> u16 {
    (((color[0] >> 3) as u16) << 11) | (((color[1] >> 2) as u16) << 5) | ((color[2] >> 3) as u16)
}
#[inline(always)]
fn over(dst: u16, src: [u32; 4], color: [u8; 4], opacity: u8, blend: u8) -> u16 {
    if src[3] == 0 || color[3] == 0 || opacity == 0 {
        return dst;
    }
    let alpha = if color[3] == 255 {
        src[3]
    } else {
        rounded_255(src[3] * u32::from(color[3]))
    };
    let alpha = if opacity == 255 {
        alpha
    } else {
        rounded_255(alpha * u32::from(opacity))
    };
    if alpha == 0 {
        return dst;
    }
    let white = color[0] == 255 && color[1] == 255 && color[2] == 255;
    let rgb = if white {
        [src[0], src[1], src[2]]
    } else {
        [
            rounded_255(src[0] * u32::from(color[0])),
            rounded_255(src[1] * u32::from(color[1])),
            rounded_255(src[2] * u32::from(color[2])),
        ]
    };
    // Normal opaque pixels do not depend on dst. Preserve the existing
    // per-layer RGB565 quantization; additive pixels still need dst.
    if blend != 1 && alpha == 255 {
        return pack_rgb(rgb);
    }
    let old = [
        u32::from(RGB5[usize::from(dst >> 11)]),
        u32::from(RGB6[usize::from((dst >> 5) & 63)]),
        u32::from(RGB5[usize::from(dst & 31)]),
    ];
    let mut out = [0; 3];
    for i in 0..3 {
        let c = rgb[i];
        out[i] = if blend == 1 {
            (old[i] + rounded_255(c * alpha)).min(255)
        } else {
            rounded_255(c * alpha + old[i] * (255 - alpha))
        };
    }
    pack_rgb(out)
}
fn paint(
    dst: &mut [u16],
    stride: usize,
    height: usize,
    clip: Rect,
    q: Quad,
    texture: &[u8],
    w: u16,
    h: u16,
    color: [u8; 4],
    opacity: u8,
    blend: u8,
    accept: &mut impl FnMut(usize, usize) -> bool,
) -> usize {
    #[cfg(target_endian = "little")]
    {
        // SAFETY: all u32 patterns are valid. The aligned immutable view is
        // bounded by texture and shares its lifetime. Require the complete
        // image to be aligned once, outside every raster/sample/texel loop.
        let (prefix, words, suffix) = unsafe { texture.align_to::<u32>() };
        if prefix.is_empty() && suffix.is_empty() {
            return paint_texels(
                dst,
                stride,
                height,
                clip,
                q,
                AlignedTexels(words),
                w,
                h,
                color,
                opacity,
                blend,
                accept,
            );
        }
    }
    paint_texels(
        dst,
        stride,
        height,
        clip,
        q,
        ByteTexels(texture),
        w,
        h,
        color,
        opacity,
        blend,
        accept,
    )
}
fn paint_texels(
    dst: &mut [u16],
    stride: usize,
    height: usize,
    clip: Rect,
    q: Quad,
    texture: impl Texels,
    w: u16,
    h: u16,
    color: [u8; 4],
    opacity: u8,
    blend: u8,
    accept: &mut impl FnMut(usize, usize) -> bool,
) -> usize {
    let corners = q.corners();
    let mut left = i32::MAX;
    let mut top = i32::MAX;
    let mut right = i32::MIN;
    let mut bottom = i32::MIN;
    for p in corners {
        left = left.min(floor_i32(p[0]));
        top = top.min(floor_i32(p[1]));
        right = right.max(ceil_i32(p[0]));
        bottom = bottom.max(ceil_i32(p[1]));
    }
    left = left.max(clip.left).max(0);
    top = top.max(clip.top).max(0);
    right = right.min(clip.right).min(stride as i32);
    bottom = bottom.min(clip.bottom).min(height as i32);
    if right <= left || bottom <= top {
        return 0;
    }
    let [a, c] = q.x_axis;
    let [b, d] = q.y_axis;
    let determinant = a * d - b * c;
    if determinant == 0.0 || !determinant.is_finite() {
        return 0;
    }
    let inv = 1.0 / determinant;
    let mut count = 0;
    for yy in top..bottom {
        let py = yy as f32 + 0.5 - q.top_left[1];
        let px = left as f32 + 0.5 - q.top_left[0];
        let mut u = (d * px - b * py) * inv;
        let mut v = (-c * px + a * py) * inv;
        for xx in left..right {
            if u >= 0.0 && u < 1.0 && v >= 0.0 && v < 1.0 && accept(xx as usize, yy as usize) {
                let src = sample(texture, w, h, u, v);
                if src[3] != 0 {
                    let at = yy as usize * stride + xx as usize;
                    dst[at] = over(dst[at], src, color, opacity, blend);
                    count += 1;
                }
            }
            u += d * inv;
            v -= c * inv;
        }
    }
    count
}

#[cfg(test)]
mod optimization_tests {
    extern crate std;
    use super::*;
    use std::vec;
    #[test]
    fn rounded_255_matches_every_possible_blend_numerator() {
        for value in 0..=65025 {
            assert_eq!(rounded_255(value), (value + 127) / 255);
        }
    }
    #[test]
    fn backward_rgba_expansion_preserves_every_rgb565_color_and_alpha() {
        let mut bytes = vec![0xa5; 65536 * 4 + 8];
        for c in 0..65536usize {
            bytes[c * 3] = c as u8;
            bytes[c * 3 + 1] = (c >> 8) as u8;
            bytes[c * 3 + 2] = c.wrapping_mul(17) as u8;
        }
        expand_rgba_in_place(&mut bytes[..65536 * 4], 65536 * 3);
        for c in 0..65536usize {
            let p = &bytes[c * 4..c * 4 + 4];
            assert_eq!(
                p,
                &[
                    ((c as u32 >> 11) * 255 / 31) as u8,
                    (((c as u32 >> 5) & 63) * 255 / 63) as u8,
                    ((c as u32 & 31) * 255 / 31) as u8,
                    c.wrapping_mul(17) as u8
                ]
            );
        }
        assert!(bytes[65536 * 4..].iter().all(|&v| v == 0xa5));
    }
    fn old_over(dst: u16, src: [u32; 4], color: [u8; 4], opacity: u8, blend: u8) -> u16 {
        let alpha = (src[3] * u32::from(color[3]) + 127) / 255;
        let alpha = (alpha * u32::from(opacity) + 127) / 255;
        if alpha == 0 {
            return dst;
        }
        let old = [
            u32::from(dst >> 11) * 255 / 31,
            u32::from((dst >> 5) & 63) * 255 / 63,
            u32::from(dst & 31) * 255 / 31,
        ];
        let mut out = [0; 3];
        for i in 0..3 {
            let c = (src[i] * u32::from(color[i]) + 127) / 255;
            out[i] = if blend == 1 {
                (old[i] + (c * alpha + 127) / 255).min(255)
            } else {
                (c * alpha + old[i] * (255 - alpha) + 127) / 255
            };
        }
        (((out[0] >> 3) as u16) << 11) | (((out[1] >> 2) as u16) << 5) | ((out[2] >> 3) as u16)
    }
    #[test]
    fn exact_blend_short_paths_and_randomized_inputs_match_old_integer_math() {
        for dst in 0..=u16::MAX {
            for (src, color, opacity, blend) in [
                ([201, 129, 55, 0], [255; 4], 255, 0),
                ([201, 129, 55, 255], [255; 4], 255, 0),
                ([201, 129, 55, 255], [255; 4], 255, 1),
                ([201, 129, 55, 127], [255; 4], 255, 0),
                ([201, 129, 55, 255], [151, 1, 254, 255], 128, 1),
                ([201, 129, 55, 255], [151, 1, 254, 128], 254, 0),
            ] {
                assert_eq!(
                    over(dst, src, color, opacity, blend),
                    old_over(dst, src, color, opacity, blend)
                );
            }
        }
        let mut random = 0x581213a7u32;
        for _ in 0..500000 {
            let mut next = || {
                random ^= random << 13;
                random ^= random >> 17;
                random ^= random << 5;
                random
            };
            let dst = next() as u16;
            let src = core::array::from_fn(|_| next() & 255);
            let color = core::array::from_fn(|_| next() as u8);
            let opacity = next() as u8;
            let blend = (next() & 1) as u8;
            assert_eq!(
                over(dst, src, color, opacity, blend),
                old_over(dst, src, color, opacity, blend)
            );
        }
    }
}

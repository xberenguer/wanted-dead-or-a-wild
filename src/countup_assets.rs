//! Original1.75.1 grid countup atlas resources, streamed without PSRAM caches.
//! Payload is assets/countup/fonts.bin, not embedded into the app. Source
//! TileCharacters geometry is exact; the CPU bilinear RGB565 compositor is a
//! tested adaptation, not a claim of original GPU framebuffer identity.
use crate::body_player::ReadAt;
pub const PACK_BYTES: u32 = 2_844_714;
pub const MAX_WIDTH: usize = 233;
pub const MAX_ROW_BYTES: usize = 932;
pub const MAX_ENCODED_ROW_BYTES: usize = 856;
pub const SCRATCH_BYTES: usize = 2 * MAX_ROW_BYTES + MAX_ENCODED_ROW_BYTES;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Digits,
    Winline,
}
impl Font {
    pub const fn spacing(self) -> f64 {
        match self {
            Self::Digits => -0.08,
            Self::Winline => -0.02,
        }
    }
    pub fn space(self) -> f64 {
        let avg = match self {
            Self::Digits => 2825.0 / 13.0,
            Self::Winline => 1104.0 / 13.0,
        };
        0.33 * avg / 512.0
    }
    pub const fn index(self) -> u8 {
        match self {
            Self::Digits => 0,
            Self::Winline => 1,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub font: u8,
    pub ch: u8,
    pub width: u16,
    pub height: u16,
    pub left: u16,
    pub top: u16,
    pub trim_width: u16,
    pub trim_height: u16,
    pub row_index: u32,
    pub data_end: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    Header,
    Bounds,
    Row,
    Glyph,
    Text,
    Geometry,
    Scratch,
    Destination,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Read(E),
    Format(FormatError),
}
impl<E> From<FormatError> for Error<E> {
    fn from(e: FormatError) -> Self {
        Self::Format(e)
    }
}
pub fn glyph(font: Font, ch: u8) -> Option<&'static Glyph> {
    GLYPHS.iter().find(|g| g.font == font.index() && g.ch == ch)
}
/// Local plane bounds in world units before the countup object's transforms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub font: Font,
    pub width: f64,
    pub height: f64,
    pub left: f64,
    pub centered_width: f64,
    pub bound_left: f64,
    pub bound_right: f64,
}
/// Source showChars _lastW persists across clear(); reset clears it at both ends.
#[derive(Clone, Copy, Debug, Default)]
pub struct Measure {
    last_width: f64,
}
impl Measure {
    pub const fn new() -> Self {
        Self { last_width: 0. }
    }
    pub fn last_width(&self) -> f64 {
        self.last_width
    }
    pub fn show(&mut self, font: Font, text: &str, reset: bool) -> Result<Layout, FormatError> {
        if text.is_empty() || text.len() > 64 {
            return Err(FormatError::Text);
        }
        let mut end = 0.;
        let mut height: f64 = 0.;
        let mut minx = f64::INFINITY;
        let mut maxx = f64::NEG_INFINITY;
        for ch in text.bytes() {
            if ch == b' ' {
                end += font.space();
                continue;
            }
            let g = glyph(font, ch).ok_or(FormatError::Glyph)?;
            let w = g.width as f64 / 512. * 0.7;
            minx = minx.min(end);
            maxx = maxx.max(end + w);
            end += w + font.spacing();
            height = height.max(g.height as f64 / 512. * 0.7);
        }
        let width = maxx - minx;
        let advance_width = end - font.spacing();
        if width <= 0. || height <= 0. {
            return Err(FormatError::Geometry);
        }
        let centered_width = advance_width.max(if reset { 0. } else { self.last_width });
        self.last_width = if reset { 0. } else { centered_width };
        Ok(Layout {
            font,
            width,
            height,
            left: -0.5 * centered_width,
            centered_width,
            bound_left: -0.5 * centered_width + minx,
            bound_right: -0.5 * centered_width + maxx,
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct DrawParams {
    pub center_x: f32,
    pub center_y: f32,
    pub pixels_per_world: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub opacity: u8,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawStats {
    pub decoded_rows: u32,
    pub read_bytes: u32,
    pub blended_pixels: u32,
}
/// ReadAt must restore both caches before returning. Caller scratch must be
/// internal SRAM on hardware; the framebuffer may remain exclusively owned
/// PSRAM because draw only touches it after each guarded read returns.
pub struct Player<R> {
    reader: R,
}
impl<R: ReadAt> Player<R> {
    pub fn new(mut reader: R) -> Result<Self, Error<R::Error>> {
        let mut h = [0u8; 64];
        reader.read_exact_at(0, &mut h).map_err(Error::Read)?;
        if &h[..8] != b"WCOUNT01"
            || u16::from_le_bytes([h[8], h[9]]) != 1
            || u16::from_le_bytes([h[10], h[11]]) != 26
            || u32::from_le_bytes(h[12..16].try_into().unwrap()) != PACK_BYTES
            || reader.len() != PACK_BYTES
        {
            return Err(FormatError::Header.into());
        }
        Ok(Self { reader })
    }
    pub fn into_reader(self) -> R {
        self.reader
    }
    pub fn read_row(
        &mut self,
        font: Font,
        ch: u8,
        y: u16,
        out: &mut [u8],
        encoded: &mut [u8],
    ) -> Result<DrawStats, Error<R::Error>> {
        let g = glyph(font, ch).ok_or(FormatError::Glyph)?;
        let size = g.width as usize * 4;
        if y >= g.height {
            return Err(FormatError::Bounds.into());
        }
        let out = out.get_mut(..size).ok_or(FormatError::Scratch)?;
        out.fill(0);
        if y < g.top || y >= g.top + g.trim_height {
            return Ok(DrawStats::default());
        }
        let index = g.row_index + (y - g.top) as u32 * 4;
        let mut b = [0u8; 8];
        self.reader
            .read_exact_at(index, &mut b)
            .map_err(Error::Read)?;
        let a = u32::from_le_bytes(b[..4].try_into().unwrap());
        let z = u32::from_le_bytes(b[4..].try_into().unwrap());
        let first = g.row_index + (g.trim_height as u32 + 1) * 4;
        if a < first || z < a || z > g.data_end {
            return Err(FormatError::Bounds.into());
        }
        let n = (z - a) as usize;
        let e = encoded.get_mut(..n).ok_or(FormatError::Scratch)?;
        self.reader.read_exact_at(a, e).map_err(Error::Read)?;
        let mut at = 0;
        let mut x = 0usize;
        while at < e.len() {
            let t = e[at];
            at += 1;
            let run = (t & 127) as usize;
            if run == 0 || x + run > g.trim_width as usize {
                return Err(FormatError::Row.into());
            }
            if t & 128 != 0 {
                let p = e.get(at..at + run * 4).ok_or(FormatError::Row)?;
                let dest = (g.left as usize + x) * 4;
                out[dest..dest + run * 4].copy_from_slice(p);
                at += run * 4;
            }
            x += run;
        }
        if x != g.trim_width as usize {
            return Err(FormatError::Row.into());
        }
        Ok(DrawStats {
            decoded_rows: 1,
            read_bytes: 8 + n as u32,
            blended_pixels: 0,
        })
    }
    /// Draw in source left-to-right child order, retaining overlap from spacing.
    pub fn draw(
        &mut self,
        text: &str,
        layout: Layout,
        p: DrawParams,
        pixels: &mut [u16],
        width: usize,
        height: usize,
        scratch: &mut [u8],
    ) -> Result<DrawStats, Error<R::Error>> {
        self.draw_with_poll(text, layout, p, pixels, width, height, scratch, || {})
    }
    /// Identical rendering/read selection to draw(), with one callback before
    /// each glyph output row's source-row fetches. The callback runs outside
    /// ReadAt, after any prior read has restored caches, and may pump audio.
    /// It must not advance the caller's presentation clocks. Validation errors,
    /// zero opacity and vertically clipped glyphs have no row work/callbacks.
    pub fn draw_with_poll(
        &mut self,
        text: &str,
        layout: Layout,
        p: DrawParams,
        pixels: &mut [u16],
        width: usize,
        height: usize,
        scratch: &mut [u8],
        poll: impl FnMut(),
    ) -> Result<DrawStats, Error<R::Error>> {
        self.draw_with_color_and_poll(
            text, layout, p, [1.; 4], pixels, width, height, scratch, poll,
        )
    }
    /// Source outer F color, including authored RGB values above one. Preserve
    /// float alpha and clamp only after blending, so the original bright pulse
    /// does not become a prematurely clamped white sprite. White keeps the
    /// existing raster path and its frozen pixels.
    pub fn draw_with_color_and_poll(
        &mut self,
        text: &str,
        layout: Layout,
        p: DrawParams,
        color: [f32; 4],
        pixels: &mut [u16],
        width: usize,
        height: usize,
        scratch: &mut [u8],
        mut poll: impl FnMut(),
    ) -> Result<DrawStats, Error<R::Error>> {
        if width == 0
            || height == 0
            || width > 4096
            || height > 4096
            || pixels.len() < width.checked_mul(height).ok_or(FormatError::Destination)?
        {
            return Err(FormatError::Destination.into());
        }
        let mut check = Measure::default();
        let measured = check.show(layout.font, text, false)?;
        if measured.width != layout.width || measured.height != layout.height {
            return Err(FormatError::Text.into());
        }
        if !p.center_x.is_finite()
            || !p.center_y.is_finite()
            || !p.pixels_per_world.is_finite()
            || !p.scale_x.is_finite()
            || !p.scale_y.is_finite()
            || p.pixels_per_world <= 0.
            || p.scale_x == 0.
            || p.scale_y == 0.
            || color.iter().any(|v| !v.is_finite() || *v < 0.)
            || color[3] > 1.
        {
            return Err(FormatError::Geometry.into());
        }
        if scratch.len() < SCRATCH_BYTES {
            return Err(FormatError::Scratch.into());
        }
        let (a, rest) = scratch.split_at_mut(MAX_ROW_BYTES);
        let (b, e) = rest.split_at_mut(MAX_ROW_BYTES);
        let mut stats = DrawStats::default();
        if p.opacity == 0 || color[3] == 0. {
            return Ok(stats);
        }
        let mut advance = layout.left;
        for ch in text.bytes() {
            if ch == b' ' {
                advance += layout.font.space();
                continue;
            }
            let g = glyph(layout.font, ch).ok_or(FormatError::Glyph)?;
            let gw = g.width as f64 / 512. * 0.7;
            let gh = g.height as f64 / 512. * 0.7;
            let cx = p.center_x + (advance + gw * 0.5) as f32 * p.pixels_per_world * p.scale_x;
            let cy = p.center_y;
            if !cx.is_finite() || !cy.is_finite() || cx.abs() > 1e8 || cy.abs() > 1e8 {
                return Err(FormatError::Geometry.into());
            }
            let sx = gw as f32 * p.pixels_per_world * p.scale_x / g.width as f32;
            let sy = gh as f32 * p.pixels_per_world * p.scale_y / g.height as f32;
            if !sx.is_finite() || !sy.is_finite() || sx.abs() < 1e-6 || sy.abs() < 1e-6 {
                return Err(FormatError::Geometry.into());
            }
            let halfw = (sx * g.width as f32).abs() * 0.5;
            let halfh = (sy * g.height as f32).abs() * 0.5;
            if !halfw.is_finite() || !halfh.is_finite() || halfw > 1e6 || halfh > 1e6 {
                return Err(FormatError::Geometry.into());
            }
            let x0 = floor(cx - halfw).max(0).min(width as i32);
            let x1 = ceil(cx + halfw).max(0).min(width as i32);
            let y0 = floor(cy - halfh).max(0).min(height as i32);
            let y1 = ceil(cy + halfh).max(0).min(height as i32);
            let mut cached = (None, None);
            for y in y0..y1 {
                // Keep the complete read pair unchanged and never call user
                // code inside a hardware ReadAt/cache-off guard.
                poll();
                let v = (y as f32 + 0.5 - cy) / sy + g.height as f32 * 0.5 - 0.5;
                let iy = floor(v);
                let fy = v - iy as f32;
                if cached.0 != Some(iy) {
                    read_or_zero(self, layout.font, ch, iy, g.height, a, e, &mut stats)?;
                    cached.0 = Some(iy);
                }
                if cached.1 != Some(iy + 1) {
                    read_or_zero(self, layout.font, ch, iy + 1, g.height, b, e, &mut stats)?;
                    cached.1 = Some(iy + 1);
                }
                for x in x0..x1 {
                    let u = (x as f32 + 0.5 - cx) / sx + g.width as f32 * 0.5 - 0.5;
                    let ix = floor(u);
                    let fx = u - ix as f32;
                    let mut rgba = [0f32; 4];
                    for c in 0..4 {
                        let aa = texel(a, g.width, ix, c);
                        let ab = texel(a, g.width, ix + 1, c);
                        let ba = texel(b, g.width, ix, c);
                        let bb = texel(b, g.width, ix + 1, c);
                        let top = aa * (1. - fx) + ab * fx;
                        let bottom = ba * (1. - fx) + bb * fx;
                        rgba[c] = top * (1. - fy) + bottom * fy;
                    }
                    let alpha = rgba[3] * p.opacity as f32 / (255. * 255.) * color[3];
                    if alpha <= 0. {
                        continue;
                    }
                    if color[..3] != [1.; 3] {
                        for c in 0..3 {
                            rgba[c] *= color[c];
                        }
                    }
                    let dest = &mut pixels[y as usize * width + x as usize];
                    *dest = over(*dest, rgba, alpha);
                    stats.blended_pixels += 1;
                }
            }
            advance += gw + layout.font.spacing();
        }
        Ok(stats)
    }
}
fn read_or_zero<R: ReadAt>(
    p: &mut Player<R>,
    font: Font,
    ch: u8,
    y: i32,
    h: u16,
    out: &mut [u8],
    encoded: &mut [u8],
    stats: &mut DrawStats,
) -> Result<(), Error<R::Error>> {
    if y < 0 || y >= h as i32 {
        out.fill(0);
        return Ok(());
    }
    let s = p.read_row(font, ch, y as u16, out, encoded)?;
    stats.decoded_rows += s.decoded_rows;
    stats.read_bytes += s.read_bytes;
    Ok(())
}
fn texel(row: &[u8], width: u16, x: i32, c: usize) -> f32 {
    if x < 0 || x >= width as i32 {
        0.
    } else {
        row[x as usize * 4 + c] as f32
    }
}
fn floor(x: f32) -> i32 {
    let n = x as i32;
    if x < n as f32 { n - 1 } else { n }
}
fn ceil(x: f32) -> i32 {
    let n = x as i32;
    if x > n as f32 { n + 1 } else { n }
}
fn over(dst: u16, rgba: [f32; 4], alpha: f32) -> u16 {
    let r = ((dst >> 11) & 31) as u32 * 255 / 31;
    let g = ((dst >> 5) & 63) as u32 * 255 / 63;
    let b = (dst & 31) as u32 * 255 / 31;
    let inv = 1. - alpha;
    let r = (rgba[0] * alpha + r as f32 * inv).clamp(0., 255.) as u16;
    let g = (rgba[1] * alpha + g as f32 * inv).clamp(0., 255.) as u16;
    let b = (rgba[2] * alpha + b as f32 * inv).clamp(0., 255.) as u16;
    (r >> 3) << 11 | (g >> 2) << 5 | (b >> 3)
}

pub const GLYPHS: [Glyph; 26] = [
    Glyph {
        font: 0,
        ch: b'0',
        width: 233,
        height: 417,
        left: 11,
        top: 16,
        trim_width: 201,
        trim_height: 341,
        row_index: 64,
        data_end: 234060,
    },
    Glyph {
        font: 0,
        ch: b'1',
        width: 233,
        height: 417,
        left: 34,
        top: 19,
        trim_width: 156,
        trim_height: 341,
        row_index: 234060,
        data_end: 393848,
    },
    Glyph {
        font: 0,
        ch: b'2',
        width: 233,
        height: 417,
        left: 12,
        top: 18,
        trim_width: 199,
        trim_height: 344,
        row_index: 393848,
        data_end: 619503,
    },
    Glyph {
        font: 0,
        ch: b'3',
        width: 233,
        height: 417,
        left: 17,
        top: 17,
        trim_width: 190,
        trim_height: 341,
        row_index: 619503,
        data_end: 849891,
    },
    Glyph {
        font: 0,
        ch: b'4',
        width: 233,
        height: 417,
        left: 4,
        top: 16,
        trim_width: 215,
        trim_height: 342,
        row_index: 849891,
        data_end: 1065285,
    },
    Glyph {
        font: 0,
        ch: b'5',
        width: 233,
        height: 417,
        left: 21,
        top: 20,
        trim_width: 183,
        trim_height: 339,
        row_index: 1065285,
        data_end: 1283753,
    },
    Glyph {
        font: 0,
        ch: b'6',
        width: 233,
        height: 417,
        left: 12,
        top: 19,
        trim_width: 200,
        trim_height: 339,
        row_index: 1283753,
        data_end: 1512316,
    },
    Glyph {
        font: 0,
        ch: b'7',
        width: 233,
        height: 417,
        left: 5,
        top: 16,
        trim_width: 214,
        trim_height: 342,
        row_index: 1512316,
        data_end: 1704103,
    },
    Glyph {
        font: 0,
        ch: b'8',
        width: 233,
        height: 417,
        left: 8,
        top: 17,
        trim_width: 209,
        trim_height: 341,
        row_index: 1704103,
        data_end: 1935667,
    },
    Glyph {
        font: 0,
        ch: b'9',
        width: 233,
        height: 417,
        left: 12,
        top: 21,
        trim_width: 200,
        trim_height: 337,
        row_index: 1935667,
        data_end: 2164151,
    },
    Glyph {
        font: 0,
        ch: b',',
        width: 131,
        height: 417,
        left: 9,
        top: 252,
        trim_width: 105,
        trim_height: 144,
        row_index: 2164151,
        data_end: 2211041,
    },
    Glyph {
        font: 0,
        ch: b'.',
        width: 131,
        height: 417,
        left: 14,
        top: 250,
        trim_width: 94,
        trim_height: 108,
        row_index: 2211041,
        data_end: 2246641,
    },
    Glyph {
        font: 0,
        ch: b'x',
        width: 233,
        height: 417,
        left: 14,
        top: 58,
        trim_width: 203,
        trim_height: 258,
        row_index: 2246641,
        data_end: 2413674,
    },
    Glyph {
        font: 1,
        ch: b'0',
        width: 94,
        height: 157,
        left: 7,
        top: 6,
        trim_width: 81,
        trim_height: 145,
        row_index: 2413674,
        data_end: 2453355,
    },
    Glyph {
        font: 1,
        ch: b'1',
        width: 68,
        height: 157,
        left: 1,
        top: 7,
        trim_width: 65,
        trim_height: 145,
        row_index: 2453355,
        data_end: 2483286,
    },
    Glyph {
        font: 1,
        ch: b'2',
        width: 94,
        height: 157,
        left: 7,
        top: 6,
        trim_width: 80,
        trim_height: 146,
        row_index: 2483286,
        data_end: 2523690,
    },
    Glyph {
        font: 1,
        ch: b'3',
        width: 94,
        height: 157,
        left: 9,
        top: 6,
        trim_width: 77,
        trim_height: 146,
        row_index: 2523690,
        data_end: 2563744,
    },
    Glyph {
        font: 1,
        ch: b'4',
        width: 94,
        height: 157,
        left: 4,
        top: 6,
        trim_width: 86,
        trim_height: 146,
        row_index: 2563744,
        data_end: 2601818,
    },
    Glyph {
        font: 1,
        ch: b'5',
        width: 94,
        height: 157,
        left: 10,
        top: 7,
        trim_width: 75,
        trim_height: 145,
        row_index: 2601818,
        data_end: 2640653,
    },
    Glyph {
        font: 1,
        ch: b'6',
        width: 94,
        height: 157,
        left: 7,
        top: 7,
        trim_width: 80,
        trim_height: 145,
        row_index: 2640653,
        data_end: 2679684,
    },
    Glyph {
        font: 1,
        ch: b'7',
        width: 94,
        height: 157,
        left: 4,
        top: 6,
        trim_width: 86,
        trim_height: 145,
        row_index: 2679684,
        data_end: 2714571,
    },
    Glyph {
        font: 1,
        ch: b'8',
        width: 94,
        height: 157,
        left: 5,
        top: 6,
        trim_width: 84,
        trim_height: 146,
        row_index: 2714571,
        data_end: 2754269,
    },
    Glyph {
        font: 1,
        ch: b'9',
        width: 94,
        height: 157,
        left: 7,
        top: 8,
        trim_width: 81,
        trim_height: 144,
        row_index: 2754269,
        data_end: 2793453,
    },
    Glyph {
        font: 1,
        ch: b',',
        width: 51,
        height: 157,
        left: 2,
        top: 86,
        trim_width: 46,
        trim_height: 71,
        row_index: 2793453,
        data_end: 2803858,
    },
    Glyph {
        font: 1,
        ch: b'.',
        width: 45,
        height: 157,
        left: 1,
        top: 92,
        trim_width: 42,
        trim_height: 60,
        row_index: 2803858,
        data_end: 2812408,
    },
    Glyph {
        font: 1,
        ch: b'x',
        width: 94,
        height: 157,
        left: 6,
        top: 21,
        trim_width: 82,
        trim_height: 116,
        row_index: 2812408,
        data_end: 2844714,
    },
];

pub mod formatting {
    // Bounded ASCII port of original eu.set_value/update formatting.
    // Source SHA2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Error {
        Input,
        Unsupported,
        Capacity,
    }
    #[derive(Clone, Copy, Debug)]
    pub struct Config<'a> {
        pub show_decimals: bool,
        pub show_minimum_decimals: bool,
        pub decimal_digits: u8,
        pub decimal_separator: Option<&'a str>,
        pub thousand_separator: Option<&'a str>,
        pub prefix: Option<&'a str>,
        pub suffix: Option<&'a str>,
    }
    impl Default for Config<'_> {
        fn default() -> Self {
            Self {
                show_decimals: false,
                show_minimum_decimals: false,
                decimal_digits: 2,
                decimal_separator: Some("."),
                thousand_separator: None,
                prefix: None,
                suffix: None,
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Formatted<'a> {
        pub text: &'a str,
        pub body: &'a str,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Update<'a> {
        pub formatted: Formatted<'a>,
        pub changed: bool,
        pub center_reset: bool,
    }
    const MAX_EXACT: f64 = 9_007_199_254_740_991.;
    const POWERS: [f64; 10] = [
        1.,
        10.,
        100.,
        1000.,
        10000.,
        100000.,
        1000000.,
        10000000.,
        100000000.,
        1000000000.,
    ];
    fn valid_number(n: f64) -> bool {
        n.is_finite() && n >= 0. && n <= MAX_EXACT
    }
    fn integer(n: f64) -> bool {
        n as u64 as f64 == n
    }
    fn effective_digits(start: f64, end: f64, c: Config<'_>) -> usize {
        if !c.show_decimals || c.show_minimum_decimals && integer(start) && integer(end) {
            0
        } else {
            c.decimal_digits as usize
        }
    }
    fn rounded(n: f64, digits: usize) -> Result<u64, Error> {
        let scaled = n * POWERS[digits];
        if !scaled.is_finite() || scaled > MAX_EXACT {
            return Err(Error::Unsupported);
        }
        // Math.round is ties toward +infinity. Avoid (x+.5).floor(), whose
        // addition can itself round a just-below-half input upward.
        let floor = scaled as u64;
        Ok(floor + u64::from(scaled - floor as f64 >= 0.5))
    }
    struct Writer<'a> {
        out: &'a mut [u8],
        len: usize,
    }
    impl Writer<'_> {
        fn push(&mut self, s: &[u8]) -> Result<(), Error> {
            let end = self.len.checked_add(s.len()).ok_or(Error::Capacity)?;
            let dest = self.out.get_mut(self.len..end).ok_or(Error::Capacity)?;
            dest.copy_from_slice(s);
            self.len = end;
            Ok(())
        }
        fn trim(&mut self, start: usize, set: &[u8]) {
            while self.len > start && set.contains(&self.out[self.len - 1]) {
                self.len -= 1;
            }
        }
    }
    fn ascii(s: &str) -> bool {
        s.bytes().all(|b| (32..=126).contains(&b))
    }
    fn format_mode<'a>(
        value: f64,
        start: f64,
        end: f64,
        c: Config<'_>,
        out: &'a mut [u8],
        before: bool,
    ) -> Result<Formatted<'a>, Error> {
        if !valid_number(value) || !valid_number(start) || !valid_number(end) {
            return Err(Error::Input);
        }
        if c.decimal_digits > 9 {
            return Err(Error::Unsupported);
        }
        for s in [
            c.decimal_separator,
            c.thousand_separator,
            c.prefix,
            c.suffix,
        ]
        .into_iter()
        .flatten()
        {
            if !ascii(s) {
                return Err(Error::Unsupported);
            }
        }
        let digits = effective_digits(start, end, c);
        let mut n = rounded(value, digits)?;
        let mut reverse = [0u8; 20];
        let mut count = 0;
        loop {
            reverse[count] = b'0' + (n % 10) as u8;
            count += 1;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let mut w = Writer { out, len: 0 };
        w.push(c.prefix.unwrap_or("").as_bytes())?;
        let body_start = w.len;
        let decimal = c.decimal_separator.unwrap_or(".").as_bytes();
        let trim = if before {
            c.show_minimum_decimals
        } else {
            c.show_decimals
                && c.show_minimum_decimals
                && c.decimal_digits > 0
                && !(integer(start) && integer(end))
        };
        if count <= digits {
            w.push(b"0")?;
            w.push(decimal)?;
            for _ in 0..digits - count {
                w.push(b"0")?;
            }
            for i in (0..count).rev() {
                w.push(&reverse[i..i + 1])?;
            }
            if trim {
                w.trim(body_start, b"0");
                w.trim(body_start, decimal);
            }
        } else {
            let integer_count = count - digits;
            for p in 0..integer_count {
                if p > 0 && (integer_count - p) % 3 == 0 {
                    w.push(c.thousand_separator.unwrap_or("").as_bytes())?;
                }
                let i = count - p - 1;
                w.push(&reverse[i..i + 1])?;
            }
            if digits > 0 {
                w.push(decimal)?;
                for i in (0..digits).rev() {
                    w.push(&reverse[i..i + 1])?;
                }
                if trim {
                    w.trim(body_start, b"0");
                    w.trim(body_start, decimal);
                }
            }
        }
        let body_end = w.len;
        w.push(c.suffix.unwrap_or("").as_bytes())?;
        let len = w.len;
        let text = core::str::from_utf8(&w.out[..len]).map_err(|_| Error::Unsupported)?;
        Ok(Formatted {
            text,
            body: &text[body_start..body_end],
        })
    }
    /// Exact set_value text. Inputs are source currency-unit numbers; separators are
    /// runtime config, not assumed from a currency. Negative/nonfinite, non-ASCII,
    /// >9 decimals and scaled values beyond exact JS integers explicitly reject.
    pub fn format_to<'a>(
        value: f64,
        start: f64,
        end: f64,
        c: Config<'_>,
        out: &'a mut [u8],
    ) -> Result<Formatted<'a>, Error> {
        format_mode(value, start, end, c, out, false)
    }
    /// One NumberElement update's visible-text decision. The owner still updates
    /// text tween objects and emits its ordinary update trigger every update.
    /// Source emits showText/updateTextTrigger only when changed=true; center_reset
    /// may be false even while glyphs change. `before` is the number before Nt.update.
    pub fn update_to<'a>(
        before: f64,
        after: f64,
        start: f64,
        end: f64,
        c: Config<'_>,
        center_reset: bool,
        before_out: &mut [u8],
        after_out: &'a mut [u8],
    ) -> Result<Update<'a>, Error> {
        let previous = format_mode(before, start, end, c, before_out, true)?;
        let formatted = format_to(after, start, end, c, after_out)?;
        let changed = previous.body != formatted.body;
        let digits = effective_digits(start, end, c);
        let at_end = c.show_decimals
            && c.show_minimum_decimals
            && !(c.show_minimum_decimals && integer(start) && integer(end))
            && rounded(after, digits)? == rounded(end, digits)?;
        Ok(Update {
            formatted,
            changed,
            center_reset: changed
                && center_reset
                && (at_end || previous.body.len() != formatted.body.len()),
        })
    }
}

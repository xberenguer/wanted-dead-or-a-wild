//! Private RGBA-word spans for one validated original sticky frame. Populate
//! once when the encountered source frame changes; keep caller cell draw order.
//! All 25 frozen frames fit 4,485 words (frame 1 is the measured maximum).
use crate::win_assets::{Frame, Rect, SIDE};
pub const MAX_WORDS: usize = 4_485;
pub const MEMORY_BYTES: usize = MAX_WORDS * 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Frame,
    Capacity,
    NotReady,
    Destination,
}
pub struct Cache<'a> {
    words: &'a mut [u32],
    used: usize,
    ready: bool,
}
const fn rgb5() -> [u8; 32] {
    let mut t = [0; 32];
    let mut i = 0;
    while i < 32 {
        t[i] = (i * 255 / 31) as u8;
        i += 1;
    }
    t
}
const fn rgb6() -> [u8; 64] {
    let mut t = [0; 64];
    let mut i = 0;
    while i < 64 {
        t[i] = (i * 255 / 63) as u8;
        i += 1;
    }
    t
}
const RGB5: [u8; 32] = rgb5();
const RGB6: [u8; 64] = rgb6();
#[inline(always)]
fn round255(value: u32) -> u32 {
    let value = value + 128;
    (value + (value >> 8)) >> 8
}
#[inline(always)]
fn pack(word: u32) -> u16 {
    (((word & 0xf8) << 8) | ((word >> 5) & 0x7e0) | ((word >> 19) & 31)) as u16
}
#[inline(always)]
fn rgba(bytes: &[u8]) -> u32 {
    let color = u16::from_le_bytes([bytes[0], bytes[1]]);
    u32::from(RGB5[usize::from(color >> 11)])
        | (u32::from(RGB6[usize::from((color >> 5) & 63)]) << 8)
        | (u32::from(RGB5[usize::from(color & 31)]) << 16)
        | (u32::from(bytes[2]) << 24)
}
#[inline(always)]
fn blend(dst: u16, word: u32, alpha: u32) -> u16 {
    let inv = 255 - alpha;
    let old_rb =
        u32::from(RGB5[usize::from(dst >> 11)]) | (u32::from(RGB5[usize::from(dst & 31)]) << 16);
    // Each 16-bit lane is bounded by 65025 before rounding. Both additions
    // remain below 65536 per lane, so neither can carry into its neighbor.
    let mut rb = (word & 0x00ff00ff) * alpha + old_rb * inv;
    rb += 0x00800080;
    rb += (rb >> 8) & 0x00ff00ff;
    rb = (rb >> 8) & 0x00ff00ff;
    let g =
        round255(((word >> 8) & 255) * alpha + u32::from(RGB6[usize::from((dst >> 5) & 63)]) * inv);
    (((rb & 0xf8) << 8) | ((g >> 2) << 5) | ((rb >> 19) & 31)) as u16
}
fn spans(frame: &Frame<'_>, mut visit: impl FnMut(usize, usize, &[u8])) {
    frame.visit(|x, y, bytes| {
        let mut at = 0;
        let pixels = bytes.len() / 3;
        while at < pixels {
            while at < pixels && bytes[at * 3 + 2] == 0 {
                at += 1;
            }
            let start = at;
            while at < pixels && bytes[at * 3 + 2] != 0 {
                at += 1;
            }
            if at > start {
                visit(x + start, y, &bytes[start * 3..at * 3]);
            }
        }
    });
}
impl<'a> Cache<'a> {
    /// A unique typed word arena supplies alignment and exclusive ownership.
    /// No mutable view of its validated commands is exposed after construction.
    pub fn new(words: &'a mut [u32]) -> Option<Self> {
        (words.len() >= MAX_WORDS).then(|| Self {
            words: &mut words[..MAX_WORDS],
            used: 0,
            ready: false,
        })
    }
    pub fn is_ready(&self) -> bool {
        self.ready
    }
    pub fn words_used(&self) -> usize {
        self.used
    }
    /// Copy one validated frame into a separately owned staging arena. Use this
    /// once per consecutive same-frame run, retaining the caller's cell order.
    /// Failed sources invalidate the destination rather than exposing stale art.
    pub fn copy_from(&mut self, source: &Cache<'_>) -> Result<usize, Error> {
        self.ready = false;
        self.used = 0;
        if !source.ready {
            return Err(Error::NotReady);
        }
        if source.used > self.words.len() {
            return Err(Error::Capacity);
        }
        self.words[..source.used].copy_from_slice(&source.words[..source.used]);
        self.used = source.used;
        self.ready = true;
        Ok(self.used)
    }
    pub fn populate(&mut self, frame: &Frame<'_>) -> Result<usize, Error> {
        self.ready = false;
        self.used = 0;
        if frame.width != SIDE || frame.height != SIDE {
            return Err(Error::Frame);
        }
        let (mut required, mut valid) = (0usize, true);
        spans(frame, |x, y, bytes| {
            let n = bytes.len() / 3;
            valid &=
                bytes.len() % 3 == 0 && n > 0 && n <= 255 && x < SIDE && y < SIDE && n <= SIDE - x;
            required = required.saturating_add(1 + n);
        });
        if !valid {
            return Err(Error::Frame);
        }
        if required > self.words.len() {
            return Err(Error::Capacity);
        }
        let mut at = 0;
        spans(frame, |x, y, bytes| {
            let n = bytes.len() / 3;
            self.words[at] = ((y as u32) << 16) | ((x as u32) << 8) | n as u32;
            at += 1;
            for pixel in bytes.chunks_exact(3) {
                self.words[at] = rgba(pixel);
                at += 1;
            }
        });
        self.used = at;
        self.ready = true;
        Ok(at)
    }
    /// Clip each span once, then sample aligned RGBA words. Opaque full-opacity
    /// pixels write their exact RGB565 color without reading the destination.
    pub fn draw(
        &self,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        origin: [i32; 2],
        clip: Rect,
        opacity: u8,
    ) -> Result<usize, Error> {
        self.draw_inner(dst, stride, height, origin, clip, opacity, None)
    }
    /// Exact span-local destination staging for native A/B measurement. The
    /// caller supplies internal-memory scratch; cell and span order are unchanged.
    pub fn draw_staged_rows(
        &self,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        origin: [i32; 2],
        clip: Rect,
        opacity: u8,
        scratch: &mut [u16; SIDE],
    ) -> Result<usize, Error> {
        self.draw_inner(dst, stride, height, origin, clip, opacity, Some(scratch))
    }
    #[inline(always)]
    fn draw_inner(
        &self,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        origin: [i32; 2],
        clip: Rect,
        opacity: u8,
        mut scratch: Option<&mut [u16; SIDE]>,
    ) -> Result<usize, Error> {
        if !self.ready {
            return Err(Error::NotReady);
        }
        if stride == 0
            || height == 0
            || stride.checked_mul(height).is_none_or(|n| n > dst.len())
            || clip.right < clip.left
            || clip.bottom < clip.top
        {
            return Err(Error::Destination);
        }
        if opacity == 0 {
            return Ok(0);
        }
        let left = i64::from(clip.left).max(0);
        let right = i64::from(clip.right).min(stride as i64);
        let top = i64::from(clip.top).max(0);
        let bottom = i64::from(clip.bottom).min(height as i64);
        if left >= right || top >= bottom {
            return Ok(0);
        }
        let (mut at, mut changed) = (0, 0);
        while at < self.used {
            let header = self.words[at];
            at += 1;
            let n = (header & 255) as usize;
            let x = i64::from(origin[0]) + i64::from((header >> 8) & 255);
            let y = i64::from(origin[1]) + i64::from(header >> 16);
            let colors = &self.words[at..at + n];
            at += n;
            if y < top || y >= bottom {
                continue;
            }
            let begin = x.max(left);
            let end = (x + n as i64).min(right);
            if begin >= end {
                continue;
            }
            let colors = &colors[(begin - x) as usize..(end - x) as usize];
            let dest =
                &mut dst[y as usize * stride + begin as usize..y as usize * stride + end as usize];
            if let Some(scratch) = scratch.as_deref_mut() {
                let n = dest.len();
                scratch[..n].copy_from_slice(dest);
                changed += paint(&mut scratch[..n], colors, opacity);
                dest.copy_from_slice(&scratch[..n]);
            } else {
                changed += paint(dest, colors, opacity);
            }
        }
        Ok(changed)
    }
}

#[inline(always)]
fn paint(dest: &mut [u16], colors: &[u32], opacity: u8) -> usize {
    let mut changed = 0;
    if opacity == 255 {
        for (dst, &word) in dest.iter_mut().zip(colors) {
            let alpha = word >> 24;
            if alpha == 255 {
                *dst = pack(word);
                changed += 1;
            } else if alpha != 0 {
                *dst = blend(*dst, word, alpha);
                changed += 1;
            }
        }
    } else {
        for (dst, &word) in dest.iter_mut().zip(colors) {
            let alpha = round255((word >> 24) * u32::from(opacity));
            if alpha != 0 {
                *dst = blend(*dst, word, alpha);
                changed += 1;
            }
        }
    }
    changed
}

//! IDs0..3 have a provider, never an invented resident offset. Both providers
//! support local rects and one-row restoration into the existing exchange FB.
use crate::{
    asset_bank::{self as bank, BackgroundMode},
    body_player::ReadAt,
};
pub const ACTIVE_565_BYTES: usize = 466 * 466 * 2;
#[derive(Clone, Copy)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    Bounds,
    Arena,
    Integrity,
    Mode,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Read(E),
    Format(FormatError),
}
pub trait BackgroundProvider {
    fn mode(&self) -> BackgroundMode;
    /// Destination rows start at0; rect coordinates remain screen coordinates.
    fn render_rect(&self, dst: &mut [u16], stride: usize, rect: Rect) -> Result<(), FormatError>;
    fn restore_span(&self, x: usize, y: usize, dst: &mut [u16]) -> Result<(), FormatError> {
        self.render_rect(
            dst,
            dst.len(),
            Rect {
                x,
                y,
                width: dst.len(),
                height: 1,
            },
        )
    }
}
fn valid(dst: usize, stride: usize, r: Rect) -> Result<(), FormatError> {
    if r.x.checked_add(r.width).is_none_or(|v| v > 466)
        || r.y.checked_add(r.height).is_none_or(|v| v > 466)
        || stride < r.width
        || stride.checked_mul(r.height).is_none_or(|v| v > dst)
    {
        return Err(FormatError::Bounds);
    }
    Ok(())
}
/// Smallest migration: one unmodified original565 background lives in a
/// distinct arena; the other three stay in the UNCHANGED physical base bank.
pub struct Original565<'a> {
    mode: BackgroundMode,
    pixels: &'a [u8],
}
/// Own the mutable mode cache; only lend a ready immutable provider per frame.
/// Failed reload invalidates readiness BEFORE touching the old bytes.
pub struct Original565Cache<'a> {
    data: &'a mut [u8],
    mode: Option<BackgroundMode>,
}
impl<'a> Original565Cache<'a> {
    pub fn new(data: &'a mut [u8]) -> Result<Self, FormatError> {
        if data.len() < ACTIVE_565_BYTES {
            return Err(FormatError::Arena);
        }
        Ok(Self {
            data: &mut data[..ACTIVE_565_BYTES],
            mode: None,
        })
    }
    pub fn ready_mode(&self) -> Option<BackgroundMode> {
        self.mode
    }
    pub fn load<R: ReadAt>(
        &mut self,
        r: &mut R,
        mode: BackgroundMode,
        staging: &mut [u8],
        poll: impl FnMut(),
    ) -> Result<(), Error<R::Error>> {
        self.mode = None;
        Original565::load(r, mode, self.data, staging, poll)?;
        self.mode = Some(mode);
        Ok(())
    }
    pub fn view(&self) -> Option<Original565<'_>> {
        self.mode.map(|mode| Original565 {
            mode,
            pixels: self.data,
        })
    }
}
impl<'a> Original565<'a> {
    pub fn load<R: ReadAt>(
        r: &mut R,
        mode: BackgroundMode,
        arena: &'a mut [u8],
        staging: &mut [u8],
        mut poll: impl FnMut(),
    ) -> Result<Self, Error<R::Error>> {
        if r.len() as usize != bank::FILE_BYTES
            || arena.len() < ACTIVE_565_BYTES
            || staging.is_empty()
            || staging.len() > bank::STAGING_BYTES
        {
            return Err(Error::Format(FormatError::Arena));
        }
        let pixels = &mut arena[..ACTIVE_565_BYTES];
        let source = 64 + mode.index() * ACTIVE_565_BYTES;
        let mut running = !0;
        for (i, chunk) in pixels.chunks_mut(staging.len()).enumerate() {
            let n = chunk.len();
            r.read_exact_at((source + i * staging.len()) as u32, &mut staging[..n])
                .map_err(Error::Read)?;
            chunk.copy_from_slice(&staging[..n]);
            running = bank::crc_update(running, chunk);
            poll();
        }
        if !running != [411_511_253, 1_932_693_318, 1_762_837_425, 4_230_306_814][mode.index()] {
            return Err(Error::Format(FormatError::Integrity));
        }
        Ok(Self { mode, pixels })
    }
}
impl BackgroundProvider for Original565<'_> {
    fn mode(&self) -> BackgroundMode {
        self.mode
    }
    fn render_rect(&self, dst: &mut [u16], stride: usize, r: Rect) -> Result<(), FormatError> {
        valid(dst.len(), stride, r)?;
        for y in 0..r.height {
            let at = ((r.y + y) * 466 + r.x) * 2;
            crate::render::copy_rgb565_le(
                &mut dst[y * stride..y * stride + r.width],
                &self.pixels[at..at + r.width * 2],
            );
        }
        Ok(())
    }
}

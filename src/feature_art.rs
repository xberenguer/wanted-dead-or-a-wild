//! Original public bonus-buy PNGs, projected for the round selection card.
//! The packed target conversion retains8-bit alpha and exactRGB565 colors.
use crate::{
    body_player::decode_raw_lz4,
    game::Mode,
    render::{PIXELS, W},
    save::crc,
};
// The immutable base bank keeps its original offsets. Native firmware appends
// this independently checked upper-flash pack to its resident PSRAM copy.
pub const RESIDENT_OFFSET: usize = crate::assets::ASSET_BYTES;
pub const FLASH_OFFSET: u32 = 0x1fc9000;
pub const EXPECTED_HEADER: &[u8; 80] = include_bytes!("../assets/feature-buy/header.bin");
pub const PACK_BYTES: usize = u32::from_le_bytes([
    EXPECTED_HEADER[12],
    EXPECTED_HEADER[13],
    EXPECTED_HEADER[14],
    EXPECTED_HEADER[15],
]) as usize;
#[cfg(not(target_arch = "xtensa"))]
const DATA: &[u8] = include_bytes!("../assets/feature-buy/art.bin");
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Header,
    Entry,
    Rows,
    Decode,
}
pub struct Pack<'a> {
    data: &'a [u8],
}
fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
impl<'a> Pack<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self, Error> {
        Self::open_with_poll(data, || {})
    }
    pub fn open_with_poll(data: &'a [u8], mut poll: impl FnMut()) -> Result<Self, Error> {
        poll();
        if data.len() < 80
            || &data[..8] != b"WFBUY003"
            || u32_at(data, 8) != 3
            || u32_at(data, 12) as usize != data.len()
            || crc(&data[32..]) != u32_at(data, 16)
            || data[20..32].iter().any(|&x| x != 0)
        {
            return Err(Error::Header);
        }
        let pack = Self { data };
        let mut next = 80;
        for index in 0..3 {
            poll();
            let (width, height, offset, body) = pack.entry(index)?;
            if width == 0 || width > W || height == 0 || height > W || offset != next {
                return Err(Error::Entry);
            }
            next = next.checked_add(body.len()).ok_or(Error::Entry)?;
            visit_spans(body, width, height, |_, _, _, _, _| {}, &mut poll)?;
        }
        if next != data.len() {
            return Err(Error::Entry);
        }
        Ok(pack)
    }
    fn entry(&self, index: usize) -> Result<(usize, usize, usize, &[u8]), Error> {
        if index >= 3 {
            return Err(Error::Entry);
        }
        let p = 32 + index * 16;
        let offset = u32_at(self.data, p + 4) as usize;
        let len = u32_at(self.data, p + 8) as usize;
        let end = offset.checked_add(len).ok_or(Error::Entry)?;
        let body = self.data.get(offset..end).ok_or(Error::Entry)?;
        if crc(body) != u32_at(self.data, p + 12) {
            return Err(Error::Entry);
        }
        Ok((
            usize::from(u16_at(self.data, p)),
            usize::from(u16_at(self.data, p + 2)),
            offset,
            body,
        ))
    }
    pub fn size(&self, index: usize) -> Result<(usize, usize), Error> {
        let (w, h, _, _) = self.entry(index)?;
        Ok((w, h))
    }
    pub fn draw(
        &self,
        index: usize,
        pixels: &mut [u16; PIXELS],
        x: i32,
        y: i32,
    ) -> Result<usize, Error> {
        self.draw_with_poll(index, pixels, x, y, || {})
    }
    pub fn draw_with_poll(
        &self,
        index: usize,
        pixels: &mut [u16; PIXELS],
        x: i32,
        y: i32,
        mut poll: impl FnMut(),
    ) -> Result<usize, Error> {
        poll();
        let (width, height, _, body) = self.entry(index)?;
        let mut changed = 0;
        visit_spans(
            body,
            width,
            height,
            |row, start, lows, highs, alphas| {
                let begin = start as i64 + i64::from(x);
                let yy = i64::from(y) + row as i64;
                for (i, ((&low, &high), &alpha)) in lows.iter().zip(highs).zip(alphas).enumerate() {
                    let xx = begin + i as i64;
                    let color = u16::from_le_bytes([low, high]);
                    let alpha = u32::from(alpha);
                    if xx < 0 || xx >= W as i64 || yy < 0 || yy >= W as i64 {
                        continue;
                    }
                    let dst = &mut pixels[yy as usize * W + xx as usize];
                    *dst = if alpha == 255 {
                        color
                    } else {
                        blend(*dst, color, alpha)
                    };
                    changed += 1;
                }
            },
            &mut poll,
        )?;
        Ok(changed)
    }
}
/// At most8 source rows are decoded into internal scratch at once. Validate
/// every selected span before Pack::open exposes any drawing operation.
#[inline(never)]
fn visit_spans(
    body: &[u8],
    width: usize,
    height: usize,
    mut visit: impl FnMut(usize, usize, &[u8], &[u8], &[u8]),
    mut poll: impl FnMut(),
) -> Result<(), Error> {
    let mut scratch = [0u8; 8192];
    let mut at = 0;
    let mut row = 0;
    while row < height {
        poll();
        if at + 12 > body.len() {
            return Err(Error::Rows);
        }
        let rows = usize::from(u16_at(body, at));
        let raw_len = usize::from(u16_at(body, at + 2));
        let packed_len = u32_at(body, at + 4) as usize;
        let expected = u32_at(body, at + 8);
        at += 12;
        if rows == 0 || rows > 8 || row + rows > height || raw_len == 0 || raw_len > scratch.len() {
            return Err(Error::Rows);
        }
        let end = at.checked_add(packed_len).ok_or(Error::Rows)?;
        let packed = body.get(at..end).ok_or(Error::Rows)?;
        at = end;
        let raw = &mut scratch[..raw_len];
        if decode_raw_lz4(packed, raw, &[]).map_err(|_| Error::Decode)? != raw_len
            || crc(raw) != expected
        {
            return Err(Error::Decode);
        }
        let mut p = 0;
        for _ in 0..rows {
            if p + 2 > raw.len() {
                return Err(Error::Rows);
            }
            let spans = usize::from(u16_at(raw, p));
            p += 2;
            let mut previous = 0;
            for _ in 0..spans {
                if p + 4 > raw.len() {
                    return Err(Error::Rows);
                }
                let x = usize::from(u16_at(raw, p));
                let n = usize::from(u16_at(raw, p + 2));
                p += 4;
                if n == 0
                    || x < previous
                    || x.checked_add(n).is_none_or(|v| v > width)
                    || n.checked_mul(3)
                        .and_then(|v| p.checked_add(v))
                        .is_none_or(|v| v > raw.len())
                {
                    return Err(Error::Rows);
                }
                let alphas = &raw[p + n * 2..p + n * 3];
                if alphas.contains(&0) {
                    return Err(Error::Rows);
                }
                visit(row, x, &raw[p..p + n], &raw[p + n..p + n * 2], alphas);
                p += n * 3;
                previous = x + n;
            }
            row += 1;
        }
        if p != raw.len() {
            return Err(Error::Rows);
        }
    }
    if at != body.len() {
        return Err(Error::Rows);
    }
    Ok(())
}
fn blend(dst: u16, src: u16, a: u32) -> u16 {
    let inv = 255 - a;
    let r = ((u32::from(src >> 11) * 255 / 31) * a + (u32::from(dst >> 11) * 255 / 31) * inv + 127)
        / 255;
    let g = ((u32::from((src >> 5) & 63) * 255 / 63) * a
        + (u32::from((dst >> 5) & 63) * 255 / 63) * inv
        + 127)
        / 255;
    let b =
        ((u32::from(src & 31) * 255 / 31) * a + (u32::from(dst & 31) * 255 / 31) * inv + 127) / 255;
    ((r >> 3) << 11 | (g >> 2) << 5 | b >> 3) as u16
}
fn index(mode: Mode) -> Option<usize> {
    match mode {
        Mode::Train => Some(0),
        Mode::Duel => Some(1),
        Mode::Collect => Some(2),
        _ => None,
    }
}
pub fn buy_icon_size(mode: Mode) -> Option<(usize, usize)> {
    let p = 32 + index(mode)? * 16;
    Some((
        usize::from(u16_at(EXPECTED_HEADER, p)),
        usize::from(u16_at(EXPECTED_HEADER, p + 2)),
    ))
}
pub fn draw_buy_icon(pixels: &mut [u16; PIXELS], mode: Mode, x: i32, y: i32) -> bool {
    draw_buy_icon_with_assets(pixels, &[], mode, x, y)
}
pub fn draw_buy_icon_with_assets(
    pixels: &mut [u16; PIXELS],
    assets: &[u8],
    mode: Mode,
    x: i32,
    y: i32,
) -> bool {
    draw_buy_icon_with_assets_and_poll(pixels, assets, mode, x, y, || {})
}
pub fn draw_buy_icon_with_assets_and_poll(
    pixels: &mut [u16; PIXELS],
    assets: &[u8],
    mode: Mode,
    x: i32,
    y: i32,
    mut poll: impl FnMut(),
) -> bool {
    let Some(index) = index(mode) else {
        return false;
    };
    let data = assets.get(RESIDENT_OFFSET..RESIDENT_OFFSET + PACK_BYTES);
    #[cfg(not(target_arch = "xtensa"))]
    let data = if assets.len() <= RESIDENT_OFFSET {
        Some(DATA)
    } else {
        data
    };
    let Some(data) = data else {
        return false;
    };
    if data.get(..80) != Some(EXPECTED_HEADER.as_slice()) {
        return false;
    }
    Pack::open_with_poll(data, &mut poll)
        .and_then(|pack| pack.draw_with_poll(index, pixels, x, y, &mut poll))
        .is_ok()
}

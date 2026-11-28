//! Real packed-art binding for original atlas addresses. The declared existing
//! round projection/pre-filter/RGB565 conversions are not original GPU filtering.
use super::{
    Texture, static_tile, texture,
    uv::{self, Region},
};
use crate::{
    asset_view::RenderAssets, assets, symbol_animation::Name, symbol_catalog, tile_animation::Tile,
    win_assets::Frame,
};
pub mod bounded;
pub const SIDE: usize = 96;
pub const PIXELS: usize = SIDE * SIDE;
const EXTRA: &[u8] = include_bytes!("../../assets/static-extra.bin");
const KEY: u16 = 0xf81f;
pub const SOURCE_SCALE: [f64; 2] = [
    crate::layout::REEL_PITCH_X as f64 / (512. * 0.55),
    crate::layout::REEL_PITCH_Y as f64 / (512. * 0.5),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Texture,
    Asset,
    Frame,
    Coordinates,
}
/// The real stored native pixel, before normalization or color modification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Packed {
    pub rgb565: u16,
    pub alpha: u8,
}
impl Packed {
    pub const TRANSPARENT: Self = Self {
        rgb565: 0,
        alpha: 0,
    };
    pub fn rgba(self) -> [f64; 4] {
        [
            f64::from(self.rgb565 >> 11) / 31.,
            f64::from((self.rgb565 >> 5) & 63) / 63.,
            f64::from(self.rgb565 & 31) / 31.,
            f64::from(self.alpha) / 255.,
        ]
    }
}
enum Pixels<'a> {
    Words(&'a [u16]),
    Bytes(&'a [u8]),
    Alpha(&'a [u8]),
}
pub struct Image<'a> {
    tile: Tile,
    region: Region,
    side: usize,
    pixels: Pixels<'a>,
}
impl<'a> Image<'a> {
    pub fn static_image(name: Name, data: &'a impl RenderAssets) -> Result<Self, Error> {
        let tile = static_tile(name).ok_or(Error::Texture)?;
        let bytes = if name.0 <= 16 {
            let im = assets::IMAGES[5 + usize::from(name.0)];
            if im.w != 64 || im.h != 64 {
                return Err(Error::Asset);
            }
            data.range(im.offset, im.w * im.h * 2).ok_or(Error::Asset)?
        } else {
            let start = usize::from(name.0 - 17) * 64 * 64 * 2;
            EXTRA.get(start..start + 64 * 64 * 2).ok_or(Error::Asset)?
        };
        if bytes.len() != 64 * 64 * 2 {
            return Err(Error::Asset);
        }
        Ok(Self {
            tile,
            region: uv::region(tile).ok_or(Error::Texture)?,
            side: 64,
            pixels: Pixels::Bytes(bytes),
        })
    }
    /// Decode the exact catalog-selected frame. No elapsed-time index or clock.
    pub fn regular(tile: Tile, scratch: &'a mut [u16; PIXELS]) -> Result<Self, Error> {
        let Some(Texture::Animation(symbol_catalog::Texture::Regular { symbol, index })) =
            texture(tile)
        else {
            return Err(Error::Texture);
        };
        if !crate::animation::decode_frame(symbol, usize::from(index), scratch) {
            return Err(Error::Frame);
        }
        Ok(Self {
            tile,
            region: uv::region(tile).ok_or(Error::Texture)?,
            side: SIDE,
            pixels: Pixels::Words(scratch),
        })
    }
    /// A checked Player frame carries its real ordinal; reject a mismatched
    /// selected tile rather than relabeling cached/other art as the desired one.
    pub fn sticky(
        tile: Tile,
        frame: &Frame<'_>,
        scratch: &'a mut [u8; PIXELS * 3],
    ) -> Result<Self, Error> {
        let Some(Texture::Animation(symbol_catalog::Texture::Sticky { index })) = texture(tile)
        else {
            return Err(Error::Texture);
        };
        if !frame.is_sticky()
            || frame.index() != usize::from(index)
            || !frame.copy_rgb565a8(scratch)
        {
            return Err(Error::Frame);
        }
        Ok(Self {
            tile,
            region: uv::region(tile).ok_or(Error::Texture)?,
            side: SIDE,
            pixels: Pixels::Alpha(scratch),
        })
    }
    pub fn tile(&self) -> Tile {
        self.tile
    }
    pub fn side(&self) -> usize {
        self.side
    }
    /// Source atlas UV -> original untrimmed canvas -> existing native pack.
    /// Native static64 is the center crop of the same projection as animation96.
    pub fn coordinate(&self, atlas_uv: [f64; 2]) -> Result<[f64; 2], Error> {
        if atlas_uv.into_iter().any(|v| !v.is_finite()) {
            return Err(Error::Coordinates);
        }
        let r = self.region;
        let out = core::array::from_fn(|i| {
            let original =
                atlas_uv[i] * f64::from(r.atlas[i]) - f64::from(r.xy[i]) + f64::from(r.offset[i]);
            (original - f64::from(r.original[i]) * 0.5) * SOURCE_SCALE[i] + self.side as f64 * 0.5
        });
        if out.into_iter().any(|v| !v.is_finite()) {
            return Err(Error::Coordinates);
        }
        Ok(out)
    }
    /// Nearest lookup of the already pre-filtered pack. Binary-key art cannot
    /// recover its original alpha/RGB; real sticky RGB565A8 keeps stored alpha.
    pub fn sample(&self, atlas_uv: [f64; 2]) -> Result<[f64; 4], Error> {
        self.sample_packed(atlas_uv).map(Packed::rgba)
    }
    /// Same address/nearest lookup as sample(), retaining the actual native
    /// channel and alpha bits. No shader tint, multi-texture mix or pass state
    /// is applied here; callers must retain those operations when applicable.
    pub fn sample_packed(&self, atlas_uv: [f64; 2]) -> Result<Packed, Error> {
        let p = self.coordinate(atlas_uv)?;
        if p.into_iter().any(|v| v < 0. || v >= self.side as f64) {
            return Ok(Packed::TRANSPARENT);
        }
        Ok(self.pixel([p[0] as usize, p[1] as usize]))
    }
    /// Checked native pixel access for a separately certified address plan.
    /// No shader address calculation, tint or pass operation is implied.
    #[inline]
    pub fn texel(&self, p: [usize; 2]) -> Option<Packed> {
        p.into_iter().all(|v| v < self.side).then(|| self.pixel(p))
    }
    /// Blend a fully checked contiguous native row. Binding/geometry/shader and
    /// real pass eligibility belong to the compositor, not this pixel storage.
    pub(crate) fn blend_row(&self, source: [usize; 2], target: &mut [u16]) -> Result<(), Error> {
        let [x, y] = source;
        if y >= self.side || x > self.side || target.len() > self.side - x {
            return Err(Error::Coordinates);
        }
        let start = y * self.side + x;
        match self.pixels {
            Pixels::Words(words) => {
                for (&word, dst) in words[start..start + target.len()].iter().zip(target) {
                    if word != KEY {
                        *dst = word;
                    }
                }
            }
            Pixels::Bytes(bytes) => {
                let row = &bytes[start * 2..(start + target.len()) * 2];
                for (pixel, dst) in row.chunks_exact(2).zip(target) {
                    let word = u16::from_le_bytes([pixel[0], pixel[1]]);
                    if word != KEY {
                        *dst = word;
                    }
                }
            }
            Pixels::Alpha(bytes) => {
                let row = &bytes[start * 3..(start + target.len()) * 3];
                for (pixel, dst) in row.chunks_exact(3).zip(target) {
                    if pixel[2] == 255 {
                        *dst = u16::from_le_bytes([pixel[0], pixel[1]]);
                    } else if pixel[2] != 0 {
                        *dst = super::raster::blend_word(
                            *dst,
                            Packed {
                                rgb565: u16::from_le_bytes([pixel[0], pixel[1]]),
                                alpha: pixel[2],
                            },
                        );
                    }
                }
            }
        }
        Ok(())
    }
    fn pixel(&self, p: [usize; 2]) -> Packed {
        let i = p[1] * self.side + p[0];
        let (color, alpha) = match self.pixels {
            Pixels::Words(p) => {
                let v = p[i];
                if v == KEY {
                    return Packed::TRANSPARENT;
                }
                (v, 255)
            }
            Pixels::Bytes(p) => {
                let v = u16::from_le_bytes([p[i * 2], p[i * 2 + 1]]);
                if v == KEY {
                    return Packed::TRANSPARENT;
                }
                (v, 255)
            }
            Pixels::Alpha(p) => (u16::from_le_bytes([p[i * 3], p[i * 3 + 1]]), p[i * 3 + 2]),
        };
        Packed {
            rgb565: color,
            alpha,
        }
    }
}

#[cfg(test)]
mod row_tests {
    use super::*;
    #[test]
    fn native_rows_keep_key_semantics_and_reject_bad_ranges_before_writing() {
        let tile = static_tile(Name(0)).unwrap();
        let region = uv::region(tile).unwrap();
        let words = [KEY, 0x1234, 0xabcd, 0, 0, 0, 0, 0, 0];
        let mut bytes = [0; 18];
        for (i, w) in words.iter().enumerate() {
            bytes[i * 2..i * 2 + 2].copy_from_slice(&w.to_le_bytes());
        }
        for pixels in [Pixels::Words(&words), Pixels::Bytes(&bytes)] {
            let image = Image {
                tile,
                region,
                side: 3,
                pixels,
            };
            let mut target = [0x7654; 3];
            image.blend_row([0, 0], &mut target).unwrap();
            assert_eq!(target, [0x7654, 0x1234, 0xabcd]);
            for origin in [[2, 0], [usize::MAX, 0], [0, 3], [0, usize::MAX]] {
                let mut target = [0x7654; 3];
                assert_eq!(
                    image.blend_row(origin, &mut target),
                    Err(Error::Coordinates)
                );
                assert_eq!(target, [0x7654; 3]);
            }
        }
        let mut alpha = [0; 27];
        alpha[..9].copy_from_slice(&[0x1f, 0xf8, 255, 0x22, 0x22, 0, 0x34, 0x12, 128]);
        let image = Image {
            tile,
            region,
            side: 3,
            pixels: Pixels::Alpha(&alpha),
        };
        let mut target = [0x7654; 3];
        image.blend_row([0, 0], &mut target).unwrap();
        let mut expected = [0x7654; 3];
        let mut canvas = super::super::raster::Rgb565::new(&mut expected, [3, 1]).unwrap();
        for x in 0..3 {
            canvas
                .blend(x, 0, image.texel([x, 0]).unwrap().rgba())
                .unwrap();
        }
        assert_eq!(target, expected);
        assert_eq!(target[0], KEY);
        assert_eq!(target[1], 0x7654);
    }
}

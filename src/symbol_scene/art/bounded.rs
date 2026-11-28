//! Outward-rounded f32 coordinate bounds. A texel is used only when its identity
//! is certain; all ambiguous/nonfinite/unsupported decisions retain the f64 path.
use super::{Error, Image, Packed, SOURCE_SCALE};

const SIGN: u32 = 0x8000_0000;
const MIN_NORMAL: u32 = 0x0080_0000;

#[derive(Clone, Copy, Debug)]
struct Interval {
    lo: f32,
    hi: f32,
}

// Bounds are normal values or signed zero. Widening around underflow also
// contains a result flushed to zero, without relying on subnormal arithmetic.
#[inline(always)]
fn down(v: f32) -> f32 {
    let bits = v.to_bits();
    if bits & !SIGN < MIN_NORMAL {
        return -f32::MIN_POSITIVE;
    }
    let bits = if bits & SIGN == 0 { bits - 1 } else { bits + 1 };
    if bits & !SIGN < MIN_NORMAL {
        0.
    } else {
        f32::from_bits(bits)
    }
}
#[inline(always)]
fn up(v: f32) -> f32 {
    let bits = v.to_bits();
    if bits & !SIGN < MIN_NORMAL {
        return f32::MIN_POSITIVE;
    }
    let bits = if bits & SIGN == 0 { bits + 1 } else { bits - 1 };
    if bits & !SIGN < MIN_NORMAL {
        -0.
    } else {
        f32::from_bits(bits)
    }
}
impl Interval {
    #[inline(always)]
    fn valid(lo: f32, hi: f32) -> Option<Self> {
        (lo.is_finite() && hi.is_finite() && lo <= hi).then_some(Self { lo, hi })
    }
    #[inline(always)]
    fn rounded(lo: f32, hi: f32) -> Option<Self> {
        if !lo.is_finite() || !hi.is_finite() {
            return None;
        }
        Self::valid(down(lo), up(hi))
    }
    #[inline(always)]
    fn point(v: f64) -> Option<Self> {
        let r = v as f32;
        Self::rounded(r, r)
    }
    fn constant(v: f64) -> Option<Self> {
        let r = v as f32;
        if !v.is_finite() || !r.is_finite() {
            return None;
        }
        if r.to_bits() & !SIGN < MIN_NORMAL {
            return Self::point(v);
        }
        let exact = f64::from(r);
        if exact == v {
            Self::valid(r, r)
        } else if exact < v {
            Self::valid(r, up(r))
        } else {
            Self::valid(down(r), r)
        }
    }
    #[inline(always)]
    fn add(self, v: f32) -> Option<Self> {
        Self::rounded(self.lo + v, self.hi + v)
    }
    #[inline(always)]
    fn sub(self, v: f32) -> Option<Self> {
        Self::rounded(self.lo - v, self.hi - v)
    }
    #[inline(always)]
    fn positive_scale(self, scale: Self) -> Option<Self> {
        if scale.lo < 0. {
            return None;
        }
        let lo = self.lo * if self.lo < 0. { scale.hi } else { scale.lo };
        let hi = self.hi * if self.hi < 0. { scale.lo } else { scale.hi };
        Self::rounded(lo, hi)
    }
}

#[derive(Clone, Copy)]
struct Axis {
    atlas: f32,
    xy: f32,
    offset: f32,
    half_original: f32,
    scale: Interval,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Address {
    Transparent,
    Pixel([usize; 2]),
}

/// Borrowed image and current fixed projection constants; no texture/clock state
/// is advanced. Constants are prepared once per binding, not per sampled pixel.
pub struct Sampler<'image, 'pixels> {
    image: &'image Image<'pixels>,
    axes: [Axis; 2],
    half_side: f32,
}
impl<'image, 'pixels> Sampler<'image, 'pixels> {
    pub fn new(image: &'image Image<'pixels>) -> Option<Self> {
        let r = image.region;
        let axis = |i: usize| {
            Some(Axis {
                atlas: f32::from(r.atlas[i]),
                xy: f32::from(r.xy[i]),
                offset: f32::from(r.offset[i]),
                half_original: f32::from(r.original[i]) * 0.5,
                scale: Interval::constant(SOURCE_SCALE[i])?,
            })
        };
        Some(Self {
            image,
            axes: [axis(0)?, axis(1)?],
            half_side: image.side as f32 * 0.5,
        })
    }
    #[inline(always)]
    fn coordinate(&self, uv: [f64; 2]) -> Option<[Interval; 2]> {
        let axis = |i: usize| {
            let a = self.axes[i];
            // Exactly the reference operation order. The integer/half-integer
            // constants are represented exactly; each rounded bound encloses
            // the corresponding f64-rounded result, not just the real formula.
            Interval::point(uv[i])?
                .positive_scale(Interval {
                    lo: a.atlas,
                    hi: a.atlas,
                })?
                .sub(a.xy)?
                .add(a.offset)?
                .sub(a.half_original)?
                .positive_scale(a.scale)?
                .add(self.half_side)
        };
        Some([axis(0)?, axis(1)?])
    }
    /// None means uncertain: callers must retain the original sample, rather
    /// than choosing a side of a boundary or inventing transparency.
    #[inline(always)]
    pub fn classify(&self, uv: [f64; 2]) -> Option<Address> {
        let p = self.coordinate(uv)?;
        let side = self.half_side * 2.;
        if p.iter().any(|v| v.hi < 0. || v.lo >= side) {
            return Some(Address::Transparent);
        }
        let mut pixel = [0; 2];
        for i in 0..2 {
            let v = p[i];
            if v.lo < 0. || v.hi >= side {
                return None;
            }
            let lo = v.lo as usize;
            let hi = v.hi as usize;
            if lo != hi {
                return None;
            }
            pixel[i] = lo;
        }
        Some(Address::Pixel(pixel))
    }
    pub fn sample_packed(&self, uv: [f64; 2]) -> Result<Packed, Error> {
        match self.classify(uv) {
            Some(Address::Transparent) => Ok(Packed::TRANSPARENT),
            Some(Address::Pixel(p)) => Ok(self.image.pixel(p)),
            None => self.image.sample_packed(uv),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn contains(i: Interval, value: f64) {
        assert!(
            f64::from(i.lo) <= value && value <= f64::from(i.hi),
            "{i:?} misses {value:e}"
        );
        for v in [i.lo, i.hi] {
            let magnitude = v.to_bits() & !SIGN;
            assert!(magnitude == 0 || magnitude >= MIN_NORMAL);
        }
    }
    #[test]
    fn outward_bounds_enclose_f64_operations_and_flushed_underflow_without_subnormal_endpoints() {
        for a in [
            f32::MIN_POSITIVE,
            2. * f32::MIN_POSITIVE,
            -f32::MIN_POSITIVE,
            -2. * f32::MIN_POSITIVE,
        ] {
            for b in [0., 0.25, 0.5, 1., 2., f32::MIN_POSITIVE] {
                let reference = f64::from(a) * f64::from(b);
                let product = a * b;
                for observed in [
                    product,
                    if product.to_bits() & !SIGN < MIN_NORMAL {
                        0.
                    } else {
                        product
                    },
                ] {
                    if let Some(i) = Interval::rounded(observed, observed) {
                        contains(i, reference);
                    }
                }
            }
        }
        let mut seed = 0x175c_u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as u32
        };
        let mut checked = 0;
        for _ in 0..200000 {
            let exponent = (next() % 281) as i32 - 140;
            let a =
                (next() as i32) as f64 / 8192. * f64::from_bits(((1023 + exponent) as u64) << 52);
            let Some(i) = Interval::point(a) else {
                continue;
            };
            contains(i, a);
            let constant = (next() % 65536) as f32;
            if let Some(r) = i.add(constant) {
                contains(r, a + f64::from(constant));
                checked += 1;
            }
            if let Some(r) = i.sub(constant) {
                contains(r, a - f64::from(constant));
                checked += 1;
            }
            let scale = f64::from((next() % 65536) as u16) / 65536.;
            let s = Interval::constant(scale).unwrap();
            if let Some(r) = i.positive_scale(s) {
                contains(r, a * scale);
                checked += 1;
            }
        }
        assert!(checked > 300000);
    }
}

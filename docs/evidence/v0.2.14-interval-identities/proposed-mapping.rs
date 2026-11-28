//! Whole-region native address certificates. Uncertain regions keep the exact
//! fragment/shader/art path; no rounded transform or guessed sample is admitted.
use super::Prepared;
use crate::symbol_scene::{
    art::{self, Image, Packed},
    uv::Uniforms,
};

// Enclose each operation explicitly; no fast-math, FMA or reassociation. The
// conservative MIN_POSITIVE term covers underflow (including a flushed result).
#[inline(always)]
fn up(v: f64) -> f64 {
    crate::symbol_scene::float_bits::up(v)
}
fn down(v: f64) -> f64 {
    -up(-v)
}
fn plus(a: f64, b: f64) -> f64 {
    up(a + b)
}
fn times(a: f64, b: f64) -> f64 {
    up(a * b)
}
fn rounding(m: f64) -> f64 {
    plus(times(m, f64::EPSILON), f64::MIN_POSITIVE)
}
#[derive(Clone, Copy, Debug)]
struct Interval {
    lo: f64,
    hi: f64,
}
impl Interval {
    fn point(v: f64) -> Self {
        Self { lo: v, hi: v }
    }
    fn add(self, b: Self) -> Self {
        // These are exact-real enclosure identities, not reference shader
        // operations. The latter retain their own rounding/noise allowance.
        if b.lo == 0. && b.hi == 0. {
            return self;
        }
        if self.lo == 0. && self.hi == 0. {
            return b;
        }
        Self {
            lo: down(self.lo + b.lo),
            hi: up(self.hi + b.hi),
        }
    }
    fn sub(self, b: Self) -> Self {
        self.add(Self {
            lo: -b.hi,
            hi: -b.lo,
        })
    }
    fn mul(self, b: Self) -> Self {
        if self.lo.to_bits() == self.hi.to_bits() && b.lo.to_bits() == b.hi.to_bits() {
            let p = self.lo * b.lo;
            // Identical finite point products need one multiplication, not
            // four. Keep the old NaN/extrema route for invalid products.
            if p.is_finite() {
                return Self {
                    lo: down(p),
                    hi: up(p),
                };
            }
        }
        if b.lo == 1. && b.hi == 1. {
            return self;
        }
        if self.lo == 1. && self.hi == 1. {
            return b;
        }
        if ((self.lo == 0. && self.hi == 0.) && b.finite())
            || ((b.lo == 0. && b.hi == 0.) && self.finite())
        {
            return Self::point(0.);
        }
        let p = [
            self.lo * b.lo,
            self.lo * b.hi,
            self.hi * b.lo,
            self.hi * b.hi,
        ];
        let [lo, hi] = crate::symbol_scene::float_bits::minmax4(p);
        Self {
            lo: down(lo),
            hi: up(hi),
        }
    }
    fn div_positive(self, value: f64) -> Self {
        if value == 1. {
            return self;
        }
        Self {
            lo: down(self.lo / value),
            hi: up(self.hi / value),
        }
    }
    fn magnitude(self) -> f64 {
        crate::symbol_scene::float_bits::abs_max(self.lo, self.hi)
    }
    fn finite(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite() && self.lo <= self.hi
    }
}
/// c + x*u + y*v + [-e,e], for independent u,v in [-1,1]. Each step bounds
/// the rounded reference operation, as well as rounding of stored coefficients.
#[derive(Clone, Copy, Debug)]
struct Affine {
    c: f64,
    x: f64,
    y: f64,
    e: f64,
}
impl Affine {
    fn point(c: f64) -> Self {
        Self {
            c,
            x: 0.,
            y: 0.,
            e: 0.,
        }
    }
    fn exact_zero(self) -> bool {
        [self.c, self.x, self.y, self.e]
            .into_iter()
            .fold(0, |bits, v| bits | (v.to_bits() & 0x7fff_ffff_ffff_ffff))
            == 0
    }
    fn identity(self, negate: bool) -> Option<Self> {
        // No stored coefficient is recomputed. A reference operation by0/1
        // can at most flush a subnormal result; retain that existing policy.
        if self.e < 0. {
            return None;
        }
        Self {
            c: if negate { -self.c } else { self.c },
            x: if negate { -self.x } else { self.x },
            y: if negate { -self.y } else { self.y },
            e: plus(self.e, f64::MIN_POSITIVE),
        }
        .valid()
    }
    fn radius(self) -> f64 {
        plus(plus(self.x.abs(), self.y.abs()), self.e)
    }
    fn magnitude(self) -> f64 {
        plus(self.c.abs(), self.radius())
    }
    fn range(self) -> Interval {
        let r = self.radius();
        Interval {
            lo: down(self.c - r),
            hi: up(self.c + r),
        }
    }
    fn valid(self) -> Option<Self> {
        ([self.c, self.x, self.y, self.e]
            .into_iter()
            .all(f64::is_finite)
            && self.e >= 0.
            && self.range().finite())
        .then_some(self)
    }
    fn add(self, b: Self) -> Option<Self> {
        if b.exact_zero() {
            return self.identity(false);
        }
        if self.exact_zero() {
            return b.identity(false);
        }
        let out = Self {
            c: self.c + b.c,
            x: self.x + b.x,
            y: self.y + b.y,
            e: 0.,
        };
        // Bounds on coefficient rounding plus the separately rounded operation
        // that the reference executes for every point in the rectangle.
        let coeff = plus(
            plus(
                rounding(plus(self.c.abs(), b.c.abs())),
                rounding(plus(self.x.abs(), b.x.abs())),
            ),
            rounding(plus(self.y.abs(), b.y.abs())),
        );
        Self {
            e: plus(
                plus(self.e, b.e),
                plus(coeff, rounding(plus(self.magnitude(), b.magnitude()))),
            ),
            ..out
        }
        .valid()
    }
    fn sub(self, b: Self) -> Option<Self> {
        self.add(Self {
            c: -b.c,
            x: -b.x,
            y: -b.y,
            e: b.e,
        })
    }
    fn scalar(self, k: f64, divide: bool) -> Option<Self> {
        if !k.is_finite() || (divide && k == 0.) {
            return None;
        }
        if self.exact_zero() {
            return Some(Self::point(0.));
        }
        if k == 0. {
            // Multiplication only: a finite reference value times zero is
            // exactly numeric zero. An invalid/unbounded operand must fail.
            self.valid()?;
            return Some(Self::point(0.));
        }
        if k == 1. || k == -1. {
            return self.identity(k < 0.);
        }
        let op = |v: f64| if divide { v / k } else { v * k };
        let upper = |v: f64| {
            if divide {
                up(v / k.abs())
            } else {
                times(v, k.abs())
            }
        };
        let c = op(self.c);
        let x = op(self.x);
        let y = op(self.y);
        let coeff = plus(
            plus(rounding(upper(self.c.abs())), rounding(upper(self.x.abs()))),
            rounding(upper(self.y.abs())),
        );
        Self {
            c,
            x,
            y,
            e: plus(
                upper(self.e),
                plus(coeff, rounding(upper(self.magnitude()))),
            ),
        }
        .valid()
    }
    fn ratio(self, b: Self) -> Option<Self> {
        let bounds = b.range();
        if bounds.lo <= 0. && bounds.hi >= 0. {
            return None;
        }
        let min = bounds.lo.abs().min(bounds.hi.abs());
        let c = self.c / b.c;
        let x = (self.x - c * b.x) / b.c;
        let y = (self.y - c * b.y) / b.c;
        let p = Interval::point;
        // Exact-real residual of the stored affine approximation. Interval
        // arithmetic also encloses all coefficient-computation rounding.
        let constant = p(self.c).sub(p(c).mul(p(b.c))).magnitude();
        let linear_x = p(self.x)
            .sub(p(c).mul(p(b.x)))
            .sub(p(x).mul(p(b.c)))
            .magnitude();
        let linear_y = p(self.y)
            .sub(p(c).mul(p(b.y)))
            .sub(p(y).mul(p(b.c)))
            .magnitude();
        let xx = p(x).mul(p(b.x)).magnitude();
        let xy = p(x).mul(p(b.y)).add(p(y).mul(p(b.x))).magnitude();
        let yy = p(y).mul(p(b.y)).magnitude();
        let residual = [constant, linear_x, linear_y, xx, xy, yy]
            .into_iter()
            .fold(0., plus);
        let mag = plus(plus(c.abs(), x.abs()), y.abs());
        let numerator = plus(plus(residual, self.e), times(mag, b.e));
        let e = plus(up(numerator / min), rounding(up(self.magnitude() / min)));
        Self { c, x, y, e }.valid()
    }
}

fn restricted(f: Affine, outer: super::Rect, inner: super::Rect) -> Interval {
    let axis = |lo: i32, hi: i32, a: i32, b: i32| {
        let radius = f64::from(hi - lo - 1) * 0.5;
        if radius == 0. {
            return Interval::point(0.);
        }
        let center = (f64::from(lo) + f64::from(hi)) * 0.5;
        Interval {
            lo: f64::from(a) + 0.5,
            hi: f64::from(b) - 0.5,
        }
        .sub(Interval::point(center))
        .div_positive(radius)
    };
    Interval::point(f.c)
        .add(Interval::point(f.x).mul(axis(outer.left, outer.right, inner.left, inner.right)))
        .add(Interval::point(f.y).mul(axis(outer.top, outer.bottom, inner.top, inner.bottom)))
        .add(Interval { lo: -f.e, hi: f.e })
}
// Establish a separable integer interval for the INCLUSIVE shader bound. The
// floating candidate is only a proposal: both neighboring integer columns/rows
// must prove their opposite classifications with outward bounds. This admits
// tiny cross-axis perspective only when it cannot move the trim boundary.
fn mask_axis(f: Affine, b: super::Rect, axis: usize, low: f64, high: f64) -> Option<(i32, i32)> {
    let (lo, hi, coefficient) = if axis == 0 {
        (b.left, b.right, f.x)
    } else {
        (b.top, b.bottom, f.y)
    };
    let all = f.range();
    if all.lo >= low && all.hi <= high {
        return Some((lo, hi));
    }
    if all.hi < low || all.lo > high {
        return Some((lo, lo));
    }
    if coefficient <= 0. || hi - lo <= 1 {
        return None;
    }
    let radius = f64::from(hi - lo - 1) * 0.5;
    let center = (f64::from(lo) + f64::from(hi)) * 0.5;
    let proposal = |bound: f64, upper: bool| {
        let x = (bound - f.c) / coefficient * radius + center - 0.5;
        if !x.is_finite() {
            return None;
        }
        let integer = if upper {
            libm::floor(x) + 1.
        } else {
            libm::ceil(x)
        };
        Some((integer as i64).clamp(i64::from(lo), i64::from(hi)) as i32)
    };
    let start = proposal(low, false)?;
    let end = proposal(high, true)?;
    let at = |index: i32| {
        let mut rect = b;
        if axis == 0 {
            rect.left = index;
            rect.right = index + 1;
        } else {
            rect.top = index;
            rect.bottom = index + 1;
        }
        restricted(f, b, rect)
    };
    if start < hi && at(start).lo < low
        || start > lo && at(start - 1).hi >= low
        || end > lo && at(end - 1).hi > high
        || end < hi && at(end).lo <= high
    {
        return None;
    }
    Some((start, end.max(start)))
}

/// An exact native sample plan for a prepared triangle region: integer texel
/// translation or wholly outside the shader bounds. No per-pixel float remains.
/// It is valid only with the image and triangle it borrows; construct anew after
/// any pose, camera, viewport, binding or uniform change.
#[derive(Clone, Copy)]
enum Address {
    Translation([i32; 2]),
    Transparent,
}

pub struct Plan<'triangle, 'image, 'pixels> {
    triangle: &'triangle Prepared,
    image: &'image Image<'pixels>,
    address: Address,
    region: super::Rect,
    visible: super::Rect,
}
impl<'triangle, 'image, 'pixels> Plan<'triangle, 'image, 'pixels> {
    pub fn new(
        triangle: &'triangle Prepared,
        image: &'image Image<'pixels>,
        u: &Uniforms,
    ) -> Option<Self> {
        if u.repeat_enabled
            || triangle
                .vertices
                .iter()
                .any(|v| v.varying.domain2.is_some())
        {
            return None;
        }
        Self::region(triangle, image, u, triangle.bounds)
    }
    /// Certify a nonempty subrectangle of the prepared triangle bounding box.
    /// Coverage is still obtained from spans(), never from this rectangle.
    pub fn region(
        triangle: &'triangle Prepared,
        image: &'image Image<'pixels>,
        u: &Uniforms,
        b: super::Rect,
    ) -> Option<Self> {
        let outer = triangle.bounds;
        if !u
            .bounds
            .into_iter()
            .chain(u.clamp_bounds)
            .all(f64::is_finite)
            || (0..2).any(|i| u.clamp_bounds[i] > u.clamp_bounds[i + 2])
        {
            return None;
        }
        if u.repeat_enabled
            || triangle
                .vertices
                .iter()
                .any(|v| v.varying.domain2.is_some())
            || b.left < outer.left
            || b.right > outer.right
            || b.top < outer.top
            || b.bottom > outer.bottom
            || b.left >= b.right
            || b.top >= b.bottom
        {
            return None;
        }
        let axis = |lo: i32, hi: i32| Affine {
            c: (f64::from(lo) + f64::from(hi)) * 0.5,
            x: 0.,
            y: 0.,
            e: 0.,
        };
        let mut px = axis(b.left, b.right);
        px.x = f64::from(b.right - b.left - 1) * 0.5;
        let mut py = axis(b.top, b.bottom);
        py.y = f64::from(b.bottom - b.top - 1) * 0.5;
        let mut q = [Affine::point(0.); 3];
        for (i, e) in triangle.edges.iter().enumerate() {
            // Literal Edge::value, b=E/area, q=b*inverse_W; preserve its order.
            q[i] = px
                .scalar(e.a, false)?
                .add(py.scalar(e.b, false)?)?
                .add(Affine::point(e.c))?
                .scalar(triangle.area, true)?
                .scalar(triangle.vertices[i].inverse, false)?;
        }
        let sum = q[0].add(q[1])?.add(q[2])?;
        if sum.range().lo <= 0. {
            return None;
        }
        let region = crate::symbol_scene::uv::region(image.tile())?;
        let mut domains = [Affine::point(0.); 2];
        for (i, domain) in domains.iter_mut().enumerate() {
            *domain = q[0]
                .scalar(triangle.vertices[0].varying.domain[i], false)?
                .add(q[1].scalar(triangle.vertices[1].varying.domain[i], false)?)?
                .add(q[2].scalar(triangle.vertices[2].varying.domain[i], false)?)?
                .ratio(sum)?
                .add(Affine::point(u.tile_offsets[i]))?;
        }
        let (left, right) = mask_axis(domains[0], b, 0, u.bounds[0], u.bounds[2])?;
        let (top, bottom) = mask_axis(domains[1], b, 1, u.bounds[1], u.bounds[3])?;
        let visible = super::Rect {
            left,
            right,
            top,
            bottom,
        };
        if left == right || top == bottom {
            return Some(Self {
                triangle,
                image,
                address: Address::Transparent,
                region: b,
                visible,
            });
        }
        let mut offsets = [0; 2];
        for i in 0..2 {
            let uv = domains[i];
            let bounds = restricted(uv, b, visible);
            // A clamp crossing or constant clamp is deliberately not translated.
            // Region subdivision/reference sampling handles those exact pixels.
            if !bounds.finite()
                || bounds.lo < u.clamp_bounds[i]
                || bounds.hi > u.clamp_bounds[i + 2]
            {
                return None;
            }
            let coordinate = uv
                .scalar(f64::from(region.atlas[i]), false)?
                .sub(Affine::point(f64::from(region.xy[i])))?
                .add(Affine::point(f64::from(region.offset[i])))?
                .sub(Affine::point(f64::from(region.original[i]) * 0.5))?
                .scalar(art::SOURCE_SCALE[i], false)?
                .add(Affine::point(image.side() as f64 * 0.5))?;
            // Subtract the integer pixel index; pixel-center input is +0.5.
            // This subtraction is proof arithmetic, not an extra reference op.
            let screen = if i == 0 { px } else { py };
            let difference = coordinate.sub(screen)?.add(Affine::point(0.5))?.range();
            if !difference.finite() {
                return None;
            }
            let lo = libm::floor(difference.lo);
            let hi = libm::floor(difference.hi);
            if lo != hi || lo < f64::from(i32::MIN) || hi > f64::from(i32::MAX) {
                return None;
            }
            offsets[i] = lo as i32;
        }
        Some(Self {
            triangle,
            image,
            address: Address::Translation(offsets),
            region: b,
            visible,
        })
    }
    /// Use only coordinates yielded by the borrowed triangle's spans(). Returns
    /// None for coordinates outside its bounding rectangle, never a clamped pixel.
    #[inline]
    pub fn sample(&self, x: i32, y: i32) -> Option<Packed> {
        let b = self.region;
        debug_assert!(b.left >= self.triangle.bounds.left);
        if x < b.left || x >= b.right || y < b.top || y >= b.bottom {
            return None;
        }
        let v = self.visible;
        if x < v.left || x >= v.right || y < v.top || y >= v.bottom {
            return Some(Packed::TRANSPARENT);
        }
        let Address::Translation(offsets) = self.address else {
            return Some(Packed::TRANSPARENT);
        };
        let p = [
            i64::from(x) + i64::from(offsets[0]),
            i64::from(y) + i64::from(offsets[1]),
        ];
        Some(
            if p.into_iter()
                .any(|v| v < 0 || v >= self.image.side() as i64)
            {
                Packed::TRANSPARENT
            } else {
                self.image.texel([p[0] as usize, p[1] as usize])?
            },
        )
    }
    /// Color-only commit of a genuinely covered row. Unlike the generic pixel
    /// sink path, the compositor has no per-fragment side effects to preserve.
    /// The caller MUST obtain the range from this triangle's exact spans.
    pub(crate) fn blend_row(
        &self,
        target: &mut super::Rgb565<'_>,
        y: i32,
        range: core::ops::Range<i32>,
    ) -> Result<(), super::DrawError<art::Error>> {
        let b = self.region;
        if y < b.top
            || y >= b.bottom
            || range.start < b.left
            || range.end > b.right
            || range.start > range.end
        {
            return Err(super::DrawError::Geometry(super::Error::Input));
        }
        let Address::Translation(offsets) = self.address else {
            return Ok(());
        };
        let visible = self.visible;
        if y < visible.top || y >= visible.bottom {
            return Ok(());
        }
        let source_y = i64::from(y) + i64::from(offsets[1]);
        if source_y < 0 || source_y >= self.image.side() as i64 {
            return Ok(());
        }
        let left = i64::from(range.start)
            .max(i64::from(visible.left))
            .max(-i64::from(offsets[0]));
        let right = i64::from(range.end)
            .min(i64::from(visible.right))
            .min(self.image.side() as i64 - i64::from(offsets[0]));
        if left >= right {
            return Ok(());
        }
        let pixels = target.row_mut(y as usize, left as usize..right as usize)?;
        self.image
            .blend_row(
                [(left + i64::from(offsets[0])) as usize, source_y as usize],
                pixels,
            )
            .map_err(super::DrawError::Sink)
    }
    /// The exact separable shader-bounds mask. Pixels outside it are transparent
    /// even when the plan also has a translation for its inside pixels.
    pub fn visible(&self) -> super::Rect {
        self.visible
    }
    pub fn offsets(&self) -> Option<[i32; 2]> {
        match self.address {
            Address::Translation(offsets) => Some(offsets),
            Address::Transparent => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn contains(a: Affine, u: f64, v: f64, value: f64) {
        let p = Interval::point;
        let center = p(a.c).add(p(a.x).mul(p(u))).add(p(a.y).mul(p(v)));
        let enclosure = Interval {
            lo: down(center.lo - a.e),
            hi: up(center.hi + a.e),
        };
        assert!(
            value >= enclosure.lo && value <= enclosure.hi,
            "{value:?} outside {enclosure:?}, form {a:?}"
        );
    }
    fn random(state: &mut u64) -> f64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 11) as f64 / (1u64 << 53) as f64
    }
    #[test]
    fn exact_interval_identities_enclose_real_extrema_and_keep_invalid_values_invalid() {
        let p = Interval::point;
        let values = [
            0.,
            -0.,
            f64::from_bits(1),
            -f64::from_bits(1),
            f64::MIN_POSITIVE,
            -f64::MIN_POSITIVE,
            0.125,
            -17.,
            1e100,
            -1e100,
            f64::MAX,
            -f64::MAX,
        ];
        for a in values {
            for b in values {
                let r = p(a).mul(p(b));
                let old_products = [a * b; 4];
                let [lo, hi] = crate::symbol_scene::float_bits::minmax4(old_products);
                assert_eq!(r.lo.to_bits(), down(lo).to_bits());
                assert_eq!(r.hi.to_bits(), up(hi).to_bits());
            }
        }
        for lo in values {
            for hi in values {
                if lo > hi {
                    continue;
                }
                let a = Interval { lo, hi };
                for zero in [p(0.), p(-0.)] {
                    for r in [a.add(zero), zero.add(a)] {
                        assert!(r.lo <= lo && r.hi >= hi);
                    }
                    for r in [a.mul(zero), zero.mul(a)] {
                        // Every finite interval times zero is numeric zero;
                        // signs of zero do not distinguish real bounds.
                        assert!(r.lo <= 0. && r.hi >= 0.);
                    }
                }
                for r in [a.mul(p(1.)), p(1.).mul(a), a.div_positive(1.)] {
                    assert!(r.lo <= lo && r.hi >= hi);
                }
            }
        }
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let a = p(bad);
            for r in [
                a.add(p(0.)),
                p(0.).add(a),
                a.mul(p(0.)),
                p(0.).mul(a),
                a.mul(p(1.)),
                a.div_positive(1.),
            ] {
                assert!(!r.finite());
            }
        }
    }
    #[test]
    fn affine_identity_shortcuts_bound_reference_values_including_flushed_subnormals() {
        let mut seed = 0xc34569e72be56d01;
        let mut checked = 0;
        for exponent in [-1074, -1050, -1022, -1000, -500, -1, 0, 100, 500, 900] {
            for _ in 0..128 {
                let scale = libm::scalbn(1., exponent);
                let a = Affine {
                    c: (random(&mut seed) * 2. - 1.) * scale,
                    x: (random(&mut seed) * 2. - 1.) * scale,
                    y: (random(&mut seed) * 2. - 1.) * scale,
                    e: rounding(scale) * 4.,
                };
                for u in [-1., -0.25, 0., 0.75, 1.] {
                    for v in [-1., 0., 0.125, 1.] {
                        let value = a.c + a.x * u + a.y * v + a.e * 0.3;
                        for zero in [Affine::point(0.), Affine::point(-0.)] {
                            for result in [a.add(zero), zero.add(a), a.sub(zero)] {
                                let result = result.unwrap();
                                contains(result, u, v, value);
                                if value.abs() < f64::MIN_POSITIVE {
                                    contains(result, u, v, 0.);
                                }
                            }
                        }
                        for k in [-1., 1.] {
                            for divide in [false, true] {
                                let out = a.scalar(k, divide).unwrap();
                                contains(out, u, v, if divide { value / k } else { value * k });
                                if value.abs() < f64::MIN_POSITIVE {
                                    contains(out, u, v, 0.);
                                }
                            }
                        }
                        contains(a.scalar(0., false).unwrap(), u, v, value * 0.);
                        checked += 1;
                    }
                }
            }
        }
        assert_eq!(checked, 25_600);
        for c in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let a = Affine::point(c);
            assert!(a.scalar(0., false).is_none());
            assert!(a.scalar(1., false).is_none());
            assert!(a.add(Affine::point(0.)).is_none());
            assert!(Affine::point(0.).add(a).is_none());
        }
        for k in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Affine::point(0.).scalar(k, false).is_none());
        }
        assert!(Affine::point(0.).scalar(0., true).is_none());
        let bad = Affine {
            c: 1.,
            x: 0.,
            y: 0.,
            e: -f64::from_bits(1),
        };
        assert!(bad.add(Affine::point(0.)).is_none());
        assert!(bad.scalar(1., false).is_none());
        // Zeroing an unbounded affine envelope cannot hide overflow.
        assert!(
            Affine {
                c: f64::MAX,
                x: f64::MAX,
                y: 0.,
                e: 0.
            }
            .scalar(0., false)
            .is_none()
        );
    }
    #[test]
    fn rounded_affine_operations_enclose_cancellation_underflow_and_wide_scales() {
        let mut seed = 0xb40e17c63190a2d5;
        let mut checked = 0;
        for _ in 0..4096 {
            let exponent = (random(&mut seed) * 1200.) as i32 - 600;
            let scale = libm::scalbn(1., exponent);
            let c = (random(&mut seed) * 2. - 1.) * scale;
            let dx = (random(&mut seed) * 2. - 1.) * scale;
            let dy = (random(&mut seed) * 2. - 1.) * scale;
            let k = (random(&mut seed) * 2. - 1.) * 1e3;
            let numerator = Affine {
                c,
                x: dx,
                y: dy,
                e: 0.,
            };
            let Some(out) = numerator
                .scalar(k, false)
                .and_then(|a| a.add(Affine::point(-c * k)))
                .and_then(|a| a.scalar(3.7, true))
            else {
                continue;
            };
            for u in [-1., -0.3, 0., 0.125, 1.] {
                for v in [-1., -0.5, 0., 0.7, 1.] {
                    // Build the exact reference-affine input once, then bound its
                    // f64 evaluation too; test includes severe center cancellation.
                    let input = c + dx * u + dy * v;
                    let input_form = Affine::point(c)
                        .add(Affine::point(dx * u))
                        .unwrap()
                        .add(Affine::point(dy * v))
                        .unwrap();
                    let result = input_form
                        .scalar(k, false)
                        .unwrap()
                        .add(Affine::point(-c * k))
                        .unwrap()
                        .scalar(3.7, true)
                        .unwrap();
                    contains(result, 0., 0., (input * k - c * k) / 3.7);
                    // The symbolic form's input is exact-real affine: separately
                    // enclose input evaluation's rounding in its initial noise.
                    let noisy = Affine {
                        e: rounding(plus(plus(c.abs(), dx.abs()), dy.abs())) * 4.,
                        ..numerator
                    };
                    let result = noisy
                        .scalar(k, false)
                        .unwrap()
                        .add(Affine::point(-c * k))
                        .unwrap()
                        .scalar(3.7, true)
                        .unwrap();
                    contains(result, u, v, (input * k - c * k) / 3.7);
                    checked += 1;
                }
            }
            assert!(out.range().finite());
        }
        assert_eq!(checked, 102400);
        for value in [
            f64::from_bits(1),
            -f64::from_bits(1),
            f64::MIN_POSITIVE,
            -f64::MIN_POSITIVE,
        ] {
            let out = Affine::point(value).scalar(0.1, false).unwrap();
            contains(out, 0., 0., value * 0.1);
        }
    }
    #[test]
    fn ratio_residual_encloses_the_rounded_reference_division() {
        let mut seed = 0xd765e93b2f104ca1;
        for _ in 0..8192 {
            let n = Affine {
                c: (random(&mut seed) * 2. - 1.) * 1e5,
                x: (random(&mut seed) * 2. - 1.) * 2e4,
                y: (random(&mut seed) * 2. - 1.) * 2e4,
                e: 1e-8,
            };
            let d = Affine {
                c: 0.5 + random(&mut seed) * 10.,
                x: random(&mut seed) * 0.2,
                y: -random(&mut seed) * 0.2,
                e: 1e-10,
            };
            let out = n.ratio(d).unwrap();
            for u in [-1., -0.7, 0., 0.25, 1.] {
                for v in [-1., -0.1, 0., 0.7, 1.] {
                    let value = (n.c + n.x * u + n.y * v + n.e * 0.3)
                        / (d.c + d.x * u + d.y * v - d.e * 0.8);
                    contains(out, u, v, value);
                }
            }
        }
    }
    #[test]
    fn inclusive_shader_masks_are_checked_at_both_neighboring_integer_boundaries() {
        let b = super::super::Rect {
            left: 9,
            right: 40,
            top: 7,
            bottom: 30,
        };
        let mut seed = 0xd3b17c2e950f6a84;
        let mut accepted = 0;
        let mut declined = 0;
        for _ in 0..4096 {
            let f = Affine {
                c: random(&mut seed) * 4. - 2.,
                x: 0.1 + random(&mut seed) * 2.,
                y: random(&mut seed) * 0.01,
                e: 1e-6,
            };
            let low = random(&mut seed) * 2. - 1.;
            let high = low + random(&mut seed) * 2.;
            let Some((start, end)) = mask_axis(f, b, 0, low, high) else {
                declined += 1;
                continue;
            };
            accepted += 1;
            for x in b.left..b.right {
                for y in b.top..b.bottom {
                    let u = (f64::from(x) + 0.5 - 24.5) / 15.;
                    let v = (f64::from(y) + 0.5 - 18.5) / 11.;
                    for error in [-f.e * 0.5, 0., f.e * 0.5] {
                        let value = f.c + f.x * u + f.y * v + error;
                        assert_eq!(value >= low && value <= high, x >= start && x < end);
                    }
                }
            }
        }
        assert!(accepted > 100);
        assert!(declined > 100);
        // An inclusive bound exactly through a pixel cannot be guessed from
        // an uncertain affine envelope: its classification remains reference.
        let f = Affine {
            c: 0.,
            x: 1.,
            y: 0.,
            e: 1e-8,
        };
        assert!(
            mask_axis(
                f,
                super::super::Rect {
                    left: 0,
                    right: 3,
                    top: 0,
                    bottom: 1
                },
                0,
                0.,
                0.5
            )
            .is_none()
        );
    }
    #[test]
    fn unbounded_arithmetic_is_rejected_instead_of_fabricating_a_certificate() {
        assert!(
            Affine::point(1.)
                .ratio(Affine {
                    c: 1.,
                    x: 2.,
                    y: 0.,
                    e: 0.
                })
                .is_none()
        );
        assert!(Affine::point(f64::MAX).scalar(2., false).is_none());
        assert!(Affine::point(1.).scalar(0., true).is_none());
        assert!(Affine::point(f64::NAN).valid().is_none());
        assert!(Affine::point(f64::INFINITY).valid().is_none());
    }
}

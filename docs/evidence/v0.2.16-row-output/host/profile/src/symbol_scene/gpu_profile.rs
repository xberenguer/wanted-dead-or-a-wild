// Copyright 2016 The SwiftShader Authors. All Rights Reserved.
// Plane setup/evaluation adapted from SwiftShader under Apache-2.0.
// See third_party/swiftshader-profile/{LICENSE,README.md}. Modifications:
// bounded Rust/no_std implementation, callbacks and explicit admission errors.
//! Experimental measured software-ANGLE profile for one captured linked tile shader.
//! This is NOT the live Game renderer or a universal original-GPU precision model.
//! The strict Triangle path does not clip; clipping::Primitive adds bounded
//! positive-w polygon coverage. UV rotation, depth/stencil, filtering and pass
//! ownership remain external. Discard partial output after a draw error. The
//! captured encoded-atlas oracle now matches; artwork and live Game gates remain.

pub mod clipping;
mod fma;
pub mod sampling;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    FloatingEnvironment,
    Extent,
    Scissor,
    NonFinite,
    Clipped,
    Degenerate,
    Rotation,
    Intervals,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    Profile(Error),
    Sink(E),
}
/// Exact Float32Array upload shapes of program b909e20a2bbb9901ae393f68252dc49a.
/// Unused uploads are retained. Only this program's no-UV-rotation branch has
/// transform-feedback evidence; other linked programs must not be relabeled.
pub struct Program {
    globals: [f32; 20],
    vertex: [f32; 32],
    fragment: [f32; 36],
}
impl Program {
    pub fn from_uploads(
        globals: [f32; 20],
        vertex: [f32; 32],
        fragment: [f32; 36],
    ) -> Result<Self, Error> {
        if !fma::environment_ready() {
            return Err(Error::FloatingEnvironment);
        }
        if !globals
            .iter()
            .chain(&vertex)
            .chain(&fragment)
            .all(|v| v.is_finite())
        {
            return Err(Error::NonFinite);
        }
        if vertex[19] != 0. {
            return Err(Error::Rotation);
        }
        if fragment[20] != 0. && (fragment[21] == 0. || fragment[22] == 0.) {
            return Err(Error::Intervals);
        }
        if (0..2).any(|i| fragment[32 + i] > fragment[34 + i]) {
            return Err(Error::Intervals);
        }
        Ok(Self {
            globals,
            vertex,
            fragment,
        })
    }
    pub fn vertex(&self, point: [f32; 3], uv: [f32; 2]) -> Result<Vertex, Error> {
        if !point.into_iter().chain(uv).all(f32::is_finite) {
            return Err(Error::NonFinite);
        }
        let p = [point[0], point[1], point[2], 1.];
        let vp = &self.vertex;
        let vg = &self.globals;
        let world = [dot(p, &vp[0..4]), dot(p, &vp[4..8]), dot(p, &vp[8..12]), 1.];
        let mut clip = core::array::from_fn(|i| dot(world, &vg[4 + i * 4..8 + i * 4]));
        clip[1] *= vg[0];
        clip[2] += clip[2] - clip[3];
        let mut domain = [uv[0] * vp[20], uv[1] * vp[21]];
        if vp[18] != 0. {
            for i in 0..2 {
                domain[i] = domain[i] * vp[16 + i] + vp[22 + i];
            }
        }
        if !clip.into_iter().chain(domain).all(f32::is_finite) {
            return Err(Error::NonFinite);
        }
        Ok(Vertex { clip, uv: domain })
    }
    /// Source bounds are inclusive. No texture is sampled outside them. Returned
    /// coordinates still require the actual sampler, tint, pass tests and blend.
    pub fn texture_uv(&self, mut uv: [f32; 2]) -> Result<Option<[f32; 2]>, Error> {
        if !uv.into_iter().all(f32::is_finite) {
            return Err(Error::NonFinite);
        }
        let fp = &self.fragment;
        if fp[20] != 0. {
            for i in 0..2 {
                let interval = fp[21 + i];
                uv[i] -= libm::floorf(uv[i] / interval) * interval;
            }
        }
        for i in 0..2 {
            uv[i] += fp[24 + i];
            if !uv[i].is_finite() {
                return Err(Error::NonFinite);
            }
            if uv[i] < fp[28 + i] || uv[i] > fp[30 + i] {
                return Ok(None);
            }
            uv[i] = uv[i].clamp(fp[32 + i], fp[34 + i]);
        }
        Ok(Some(uv))
    }
    pub fn pixel_color(&self) -> [f32; 4] {
        self.fragment[16..20].try_into().unwrap()
    }
}
fn dot(a: [f32; 4], b: &[f32]) -> f32 {
    let x = a[0] * b[0];
    let x = fma::multiply_add(a[1], b[1], x);
    let x = fma::multiply_add(a[2], b[2], x);
    fma::multiply_add(a[3], b[3], x)
}

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub clip: [f32; 4],
    pub uv: [f32; 2],
}
#[derive(Clone, Copy)]
struct Screen {
    p: [i32; 2],
    clip_y: f32,
    w: f32,
    uv: [f32; 2],
}
#[derive(Clone, Copy)]
struct Edge {
    a: i32,
    b: i32,
    c: i32,
    inclusive: bool,
}
impl Edge {
    fn new(a: [i32; 2], b: [i32; 2]) -> Self {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        Self {
            a: -dy,
            b: dx,
            c: a[0] * b[1] - a[1] * b[0],
            inclusive: dy < 0 || (dy == 0 && dx > 0),
        }
    }
    fn value(self, x: i32, y: i32) -> i32 {
        self.a * x + self.b * y + self.c
    }
}
#[derive(Clone, Copy)]
struct Plane {
    a: f32,
    b: f32,
    c: f32,
}
impl Plane {
    fn value(self, x: f32, y: f32) -> f32 {
        // The measured legacy fragment interpolator rounds the multiply and
        // add separately. Vertex/viewport FMAs remain intentionally fused.
        self.a * x + (self.b * y + self.c)
    }
}
pub struct Triangle {
    edges: [Edge; 3],
    bounds: [i32; 4],
    origin: [f32; 2],
    rhw: Plane,
    uv: [Plane; 2],
}
fn plane(values: [f32; 3], m: [[f32; 3]; 3]) -> Plane {
    let row = |i| ((values[0] * m[0][i]) + (values[1] * m[1][i])) + (values[2] * m[2][i]);
    Plane {
        a: row(0),
        b: row(1),
        c: row(2),
    }
}
impl Triangle {
    pub fn new(
        vertices: [Vertex; 3],
        extent: [usize; 2],
        scissor: [i32; 4],
    ) -> Result<Self, Error> {
        if !fma::environment_ready() {
            return Err(Error::FloatingEnvironment);
        }
        // At 1024, integer edge intermediates are bounded by 3*(1024*16)^2,
        // below i32::MAX. Larger viewports require a different integer admission.
        if extent.into_iter().any(|v| v == 0 || v > 1024) {
            return Err(Error::Extent);
        }
        if scissor[0] > scissor[2] || scissor[1] > scissor[3] {
            return Err(Error::Scissor);
        }
        let scissor = [
            scissor[0].clamp(0, extent[0] as i32),
            scissor[1].clamp(0, extent[1] as i32),
            scissor[2].clamp(0, extent[0] as i32),
            scissor[3].clamp(0, extent[1] as i32),
        ];
        let mut v = [Screen {
            p: [0; 2],
            clip_y: 0.,
            w: 0.,
            uv: [0.; 2],
        }; 3];
        for (i, p) in vertices.iter().enumerate() {
            let [x, y, z, w] = p.clip;
            if !p.clip.into_iter().chain(p.uv).all(f32::is_finite) {
                return Err(Error::NonFinite);
            }
            if w <= 0. || x.abs() > w || y.abs() > w || z.abs() > w {
                return Err(Error::Clipped);
            }
            let rhw = 1. / w;
            if !rhw.is_finite() {
                return Err(Error::NonFinite);
            }
            let hx = extent[0] as f32 * 8.;
            let hy = extent[1] as f32 * 8.;
            let px = fma::multiply_add(x * rhw, hx, hx) / 16.;
            let py = fma::multiply_add(-y * rhw, hy, hy) / 16.;
            v[i] = Screen {
                p: [libm::rintf(px * 16.) as i32, libm::rintf(py * 16.) as i32],
                clip_y: y,
                w,
                uv: p.uv,
            };
        }
        let original = v;
        let area = Edge::new(v[0].p, v[1].p).value(v[2].p[0], v[2].p[1]);
        if area == 0 {
            return Err(Error::Degenerate);
        }
        if area < 0 {
            v.swap(1, 2);
        }
        let edges = [
            Edge::new(v[1].p, v[2].p),
            Edge::new(v[2].p, v[0].p),
            Edge::new(v[0].p, v[1].p),
        ];
        let min = |axis| v.iter().map(|v| v.p[axis]).min().unwrap();
        let max = |axis| v.iter().map(|v| v.p[axis]).max().unwrap();
        let bounds = [
            ((min(0) + 7) / 16).max(scissor[0]).max(0),
            ((min(1) + 7) / 16).max(scissor[1]).max(0),
            ((max(0) + 8) / 16).min(scissor[2]).min(extent[0] as i32),
            ((max(1) + 8) / 16).min(scissor[3]).min(extent[1] as i32),
        ];
        let (origin, rhw, uv) = setup_planes(original)?;
        Ok(Self {
            edges,
            bounds,
            origin,
            rhw,
            uv,
        })
    }
    /// No culling is performed. Only finite, fully clipped-in vertices are admitted.
    /// Empty scissors draw zero fragments. On error, discard the partial frame.
    /// Retain the admitted FCR state throughout the draw. FP status flags are
    /// outside the callback contract; endpoint evaluation can change them.
    pub fn draw<E>(
        &self,
        visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<usize, DrawError<E>> {
        self.draw_rows(visit).map(|work| work.fragments)
    }
}

#[derive(Default, Debug)]
struct RowWork {
    pub fragments: usize,
    pub rows: usize,
    pub constant_denominator_rows: usize,
    pub constant_uv_axes: usize,
    pub reciprocal_divides: usize,
    pub reciprocal_reuses: usize,
}
fn exact_reciprocal(value: f32, last: &mut Option<(u32, f32)>, work: &mut RowWork) -> f32 {
    let bits = value.to_bits();
    if let Some((old, result)) = *last {
        if old == bits {
            return result;
        }
    }
    let result = 1. / value;
    *last = Some((bits, result));
    work.reciprocal_divides += 1;
    result
}
impl Triangle {
    fn covered_span(&self, y: i32) -> Option<(i32, i32)> {
        let base = self.bounds[0];
        let mut left = base;
        let mut right = self.bounds[2];
        if left >= right {
            return None;
        }
        for edge in self.edges {
            let value = edge.value(base * 16 + 8, y * 16 + 8);
            let threshold = i32::from(!edge.inclusive);
            let step = edge.a * 16;
            if step > 0 {
                let numerator = threshold - value;
                let first = numerator.div_euclid(step) + i32::from(numerator.rem_euclid(step) != 0);
                left = left.max(base + first);
            } else if step < 0 {
                let last = (value - threshold).div_euclid(-step);
                right = right.min(base + last + 1);
            } else if value < threshold {
                return None;
            }
        }
        (left < right).then_some((left, right))
    }
    /// Exact row evaluation with original pixel-expression fallback.
    fn draw_rows<E>(
        &self,
        visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<RowWork, DrawError<E>> {
        self.draw_rows_in(|y| self.covered_span(y), visit)
    }
    fn draw_rows_in<E>(
        &self,
        spans: impl Fn(i32) -> Option<(i32, i32)>,
        mut visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<RowWork, DrawError<E>> {
        self.draw_rows_range(self.bounds[1], self.bounds[3], spans, visit)
    }
    fn draw_rows_range<E>(
        &self,
        first_y: i32,
        end_y: i32,
        spans: impl Fn(i32) -> Option<(i32, i32)>,
        mut visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<RowWork, DrawError<E>> {
        let mut work = RowWork::default();
        let mut last_reciprocal = None;
        for y in first_y..end_y {
            let Some((left, right)) = spans(y) else {
                continue;
            };
            work.rows += 1;
            let fy = y as f32 + 0.5 - self.origin[1];
            let first_fx = left as f32 + 0.5 - self.origin[0];
            let last_fx = (right - 1) as f32 + 0.5 - self.origin[0];
            let first_denominator = self.rhw.value(first_fx, fy);
            let last_denominator = self.rhw.value(last_fx, fy);
            // Rounded plane evaluation is monotone in x. Equal positive endpoint
            // words certify this whole covered span has the same denominator.
            let row_rhw = if first_denominator.to_bits() == last_denominator.to_bits()
                && first_denominator.is_finite()
                && first_denominator > 0.
            {
                work.constant_denominator_rows += 1;
                Some(exact_reciprocal(
                    first_denominator,
                    &mut last_reciprocal,
                    &mut work,
                ))
            } else {
                None
            };
            let row_uv = self.uv.map(|p| {
                row_rhw.and_then(|rhw| {
                    let a = p.value(first_fx, fy) * rhw;
                    let b = p.value(last_fx, fy) * rhw;
                    // Exclude zero to retain every signed-zero distinction. The
                    // fallback evaluates each original expression at its pixel.
                    if a.is_finite() && a != 0. && a.to_bits() == b.to_bits() {
                        Some(a)
                    } else {
                        None
                    }
                })
            });
            work.constant_uv_axes += row_uv.iter().filter(|x| x.is_some()).count();
            for x in left..right {
                let fx = x as f32 + 0.5 - self.origin[0];
                let rhw = if let Some(value) = row_rhw {
                    value
                } else {
                    let d = self.rhw.value(fx, fy);
                    if !d.is_finite() || d <= 0. {
                        return Err(DrawError::Profile(Error::NonFinite));
                    }
                    exact_reciprocal(d, &mut last_reciprocal, &mut work)
                };
                let uv = core::array::from_fn(|i| {
                    row_uv[i].unwrap_or_else(|| self.uv[i].value(fx, fy) * rhw)
                });
                if !uv.into_iter().all(f32::is_finite) {
                    return Err(DrawError::Profile(Error::NonFinite));
                }
                visit(x as usize, y as usize, uv).map_err(DrawError::Sink)?;
                work.fragments += 1;
            }
        }
        work.reciprocal_reuses = work.fragments - work.reciprocal_divides;
        Ok(work)
    }
}

fn setup_planes(original: [Screen; 3]) -> Result<([f32; 2], Plane, [Plane; 2]), Error> {
    // Public SwiftShader setup math, under Apache2: SetupRoutine.cpp setupGradient.
    // Match its rotation order: minimumY, then maximumW, retaining original order.
    // Last-vertex convention: driver assembly places the provoking vertex first.
    // Retain shader clip Y here; the viewport flip belongs only to projection.
    let mut sorted = [original[2], original[0], original[1]];
    let miny = sorted
        .iter()
        .map(|v| v.clip_y)
        .fold(f32::INFINITY, f32::min);
    let low1 = sorted[1].clip_y == miny;
    let low2 = sorted[2].clip_y == miny;
    if low1 {
        sorted.rotate_left(1);
    }
    if low2 {
        sorted.rotate_right(1);
    }
    let maxw = sorted.iter().map(|v| v.w).fold(f32::NEG_INFINITY, f32::max);
    let max1 = sorted[1].w == maxw;
    let max2 = sorted[2].w == maxw;
    if max1 {
        sorted.rotate_left(1);
    }
    if max2 {
        sorted.rotate_right(1);
    }
    let [a, b, c] = sorted;
    let x1 = b.w * ((b.p[0] - a.p[0]) as f32 / 16.);
    let y1 = b.w * ((b.p[1] - a.p[1]) as f32 / 16.);
    let x2 = c.w * ((c.p[0] - a.p[0]) as f32 / 16.);
    let y2 = c.w * ((c.p[1] - a.p[1]) as f32 / 16.);
    let inv = 1. / (x1 * y2 - x2 * y1);
    let r0 = 1. / a.w;
    let d = inv * r0;
    let m = [
        [(y1 * c.w - y2 * b.w) * d, (x2 * b.w - x1 * c.w) * d, r0],
        [y2 * inv, -x2 * inv, 0.],
        [-y1 * inv, x1 * inv, 0.],
    ];
    let rhw = plane([1.; 3], m);
    let uv = core::array::from_fn(|i| plane([a.uv[i], b.uv[i], c.uv[i]], m));
    if ![rhw, uv[0], uv[1]]
        .into_iter()
        .flat_map(|v| [v.a, v.b, v.c])
        .all(f32::is_finite)
    {
        return Err(Error::NonFinite);
    }
    Ok(([a.p[0] as f32 / 16., a.p[1] as f32 / 16.], rhw, uv))
}

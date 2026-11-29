// Copyright 2016 The SwiftShader Authors. All Rights Reserved.
// Plane setup/evaluation adapted from SwiftShader under Apache-2.0.
// See third_party/swiftshader-profile/{LICENSE,README.md}. Modifications:
// bounded Rust/no_std implementation, callbacks and explicit admission errors.
//! Experimental measured software-ANGLE profile for one captured linked tile shader.
//! This is NOT the live Game renderer or a universal original-GPU precision model.
//! No rotation, clipping, depth/stencil, texture filtering or pass ownership is
//! implemented here. Callers must retain those stages and discard partial output
//! after a draw error. The wider captured address oracle still has one mismatch.

mod fma;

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
    fn inside(self, v: i32) -> bool {
        v > 0 || (v == 0 && self.inclusive)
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
        fma::multiply_add(self.a, x, self.b * y + self.c)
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
                clip_y: -y,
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
        // Public SwiftShader setup math, under Apache2: SetupRoutine.cpp setupGradient.
        // Match its rotation order: minimumY, then maximumW, retaining original order.
        let mut sorted = original;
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
        Ok(Self {
            edges,
            bounds,
            origin: [a.p[0] as f32 / 16., a.p[1] as f32 / 16.],
            rhw,
            uv,
        })
    }
    /// No culling is performed. Only finite, fully clipped-in vertices are admitted.
    /// Empty scissors draw zero fragments. On error, discard the partial frame.
    pub fn draw<E>(
        &self,
        mut visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<usize, DrawError<E>> {
        let mut fragments = 0;
        for y in self.bounds[1]..self.bounds[3] {
            let cy = y * 16 + 8;
            let mut e = self.edges.map(|e| e.value(self.bounds[0] * 16 + 8, cy));
            for x in self.bounds[0]..self.bounds[2] {
                if (0..3).all(|i| self.edges[i].inside(e[i])) {
                    let fx = x as f32 + 0.5 - self.origin[0];
                    let fy = y as f32 + 0.5 - self.origin[1];
                    let denominator = self.rhw.value(fx, fy);
                    if !denominator.is_finite() || denominator <= 0. {
                        return Err(DrawError::Profile(Error::NonFinite));
                    }
                    let rhw = 1. / denominator;
                    let uv = self.uv.map(|v| v.value(fx, fy) * rhw);
                    if !uv.into_iter().all(f32::is_finite) {
                        return Err(DrawError::Profile(Error::NonFinite));
                    }
                    visit(x as usize, y as usize, uv).map_err(DrawError::Sink)?;
                    fragments += 1;
                }
                for i in 0..3 {
                    e[i] += self.edges[i].a * 16;
                }
            }
        }
        Ok(fragments)
    }
    pub fn draw_cached<E>(
        &self,
        mut visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<(usize, usize, usize), DrawError<E>> {
        let mut fragments = 0;
        let mut last_bits = 0u32;
        let mut last_reciprocal = 0f32;
        let mut hits = 0usize;
        let mut divides = 0usize;
        for y in self.bounds[1]..self.bounds[3] {
            let cy = y * 16 + 8;
            let mut e = self.edges.map(|e| e.value(self.bounds[0] * 16 + 8, cy));
            for x in self.bounds[0]..self.bounds[2] {
                if (0..3).all(|i| self.edges[i].inside(e[i])) {
                    let fx = x as f32 + 0.5 - self.origin[0];
                    let fy = y as f32 + 0.5 - self.origin[1];
                    let denominator = self.rhw.value(fx, fy);
                    if !denominator.is_finite() || denominator <= 0. {
                        return Err(DrawError::Profile(Error::NonFinite));
                    }
                    let bits = denominator.to_bits();
                    let rhw = if bits == last_bits {
                        hits += 1;
                        last_reciprocal
                    } else {
                        divides += 1;
                        let reciprocal = 1. / denominator;
                        last_bits = bits;
                        last_reciprocal = reciprocal;
                        reciprocal
                    };
                    let uv = self.uv.map(|v| v.value(fx, fy) * rhw);
                    if !uv.into_iter().all(f32::is_finite) {
                        return Err(DrawError::Profile(Error::NonFinite));
                    }
                    visit(x as usize, y as usize, uv).map_err(DrawError::Sink)?;
                    fragments += 1;
                }
                for i in 0..3 {
                    e[i] += self.edges[i].a * 16;
                }
            }
        }
        Ok((fragments, hits, divides))
    }
}

// Copyright 2016 The SwiftShader Authors. All Rights Reserved.
// Clip-edge arithmetic adapted from SwiftShader Clipper.cpp, Apache-2.0.
// See third_party/swiftshader-profile/{LICENSE,README.md}.
//! Experimental six-plane polygon coverage with original-triangle interpolation.
//! Positive finite clip w only; eye-plane crossings remain explicitly unsupported.
//! The captured encoded-atlas comparison matches; other renderer gates remain.
use super::{DrawError, Edge, Error, Plane, Screen, Triangle, Vertex, fma, setup_planes};

const CAPACITY: usize = 9; // A triangle intersected by six half-spaces.
const ZERO_EDGE: Edge = Edge {
    a: 0,
    b: 0,
    c: 0,
    inclusive: false,
};

/// One original triangle, clipped for coverage without changing its UV planes.
/// Owns bounded stack data; no allocation, filtering, blending or pass state.
pub struct Primitive {
    interpolation: Triangle,
    edges: [Edge; CAPACITY],
    edge_count: usize,
}
impl Primitive {
    pub fn new(
        vertices: [Vertex; 3],
        extent: [usize; 2],
        scissor: [i32; 4],
    ) -> Result<Self, Error> {
        if !fma::environment_ready() {
            return Err(Error::FloatingEnvironment);
        }
        if extent.into_iter().any(|v| v == 0 || v > 1024) {
            return Err(Error::Extent);
        }
        if scissor[0] > scissor[2] || scissor[1] > scissor[3] {
            return Err(Error::Scissor);
        }
        if !vertices
            .iter()
            .flat_map(|v| v.clip.into_iter().chain(v.uv))
            .all(f32::is_finite)
        {
            return Err(Error::NonFinite);
        }
        if vertices.iter().any(|v| v.clip[3] <= 0.) {
            return Err(Error::Clipped);
        }
        let scissor = [
            scissor[0].clamp(0, extent[0] as i32),
            scissor[1].clamp(0, extent[1] as i32),
            scissor[2].clamp(0, extent[0] as i32),
            scissor[3].clamp(0, extent[1] as i32),
        ];
        let (polygon, n) = clip(vertices)?;
        if n < 3 {
            return Ok(Self::empty());
        }
        let mut original = [Screen {
            p: [0; 2],
            clip_y: 0.,
            w: 0.,
            uv: [0.; 2],
        }; 3];
        for (i, v) in vertices.iter().enumerate() {
            let p = project(v.clip, extent)?;
            // Original gradient setup admits a finite guard band, using i64
            // below for orientation. Never saturate a huge float-to-int cast.
            if p.into_iter().any(|c| c.abs() > 1 << 20) {
                return Err(Error::Extent);
            }
            original[i] = Screen {
                p,
                clip_y: v.clip[1],
                w: v.clip[3],
                uv: v.uv,
            };
        }
        if area(&original.map(|v| v.p)) == 0 {
            return Err(Error::Degenerate);
        }
        let mut projected = [[0; 2]; CAPACITY];
        for i in 0..n {
            projected[i] = project(polygon[i], extent)?;
            // Clip arithmetic can leave subpixel round-off at the boundary.
            // A one-subpixel guard admits that arithmetic, not a silent crop.
            if projected[i]
                .into_iter()
                .enumerate()
                .any(|(axis, p)| p < -1 || p > extent[axis] as i32 * 16 + 1)
            {
                return Err(Error::Extent);
            }
        }
        let signed_area = area(&projected[..n]);
        if signed_area == 0 {
            return Ok(Self::empty());
        }
        if signed_area < 0 {
            projected[..n].reverse();
        }
        let mut edges = [ZERO_EDGE; CAPACITY];
        let mut edge_count = 0;
        for i in 0..n {
            let a = projected[i];
            let b = projected[(i + 1) % n];
            if a != b {
                edges[edge_count] = Edge::new(a, b);
                edge_count += 1;
            }
        }
        let min = |axis| projected[..n].iter().map(|p| p[axis]).min().unwrap();
        let max = |axis| projected[..n].iter().map(|p| p[axis]).max().unwrap();
        let bounds = [
            ((min(0) + 7) / 16).max(scissor[0]).max(0),
            ((min(1) + 7) / 16).max(scissor[1]).max(0),
            ((max(0) + 8) / 16).min(scissor[2]).min(extent[0] as i32),
            ((max(1) + 8) / 16).min(scissor[3]).min(extent[1] as i32),
        ];
        let (origin, rhw, uv) = setup_planes(original)?;
        Ok(Self {
            interpolation: Triangle {
                edges: [ZERO_EDGE; 3],
                bounds,
                origin,
                rhw,
                uv,
            },
            edges,
            edge_count,
        })
    }
    fn empty() -> Self {
        Self {
            interpolation: Triangle {
                edges: [ZERO_EDGE; 3],
                bounds: [0; 4],
                origin: [0.; 2],
                rhw: Plane {
                    a: 0.,
                    b: 0.,
                    c: 1.,
                },
                uv: [Plane {
                    a: 0.,
                    b: 0.,
                    c: 0.,
                }; 2],
            },
            edges: [ZERO_EDGE; CAPACITY],
            edge_count: 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        let b = self.interpolation.bounds;
        self.edge_count < 3 || b[0] >= b[2] || b[1] >= b[3]
    }
    /// Retain the admitted FCR throughout. On error, discard partial output.
    /// FP status flags, filtering/blending and pass ownership are outside scope.
    pub fn draw<E>(
        &self,
        visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<usize, DrawError<E>> {
        self.interpolation
            .draw_rows_in(|y| self.span(y), visit)
            .map(|work| work.fragments)
    }
    /// Emit only the exact callbacks from one admitted scanline.
    /// Call rows in order and retain per-pixel primitive order when composing.
    /// Out-of-range rows are empty; retain FCR and discard partial output on error.
    pub fn draw_row<E>(
        &self,
        y: usize,
        visit: impl FnMut(usize, usize, [f32; 2]) -> Result<(), E>,
    ) -> Result<usize, DrawError<E>> {
        let Ok(y) = i32::try_from(y) else {
            return Ok(0);
        };
        let b = self.interpolation.bounds;
        if y < b[1] || y >= b[3] {
            return Ok(0);
        }
        self.interpolation
            .draw_rows_range(y, y + 1, |y| self.span(y), visit)
            .map(|w| w.fragments)
    }
    fn span(&self, y: i32) -> Option<(i32, i32)> {
        if self.edge_count < 3 {
            return None;
        }
        let bounds = self.interpolation.bounds;
        let base = bounds[0];
        let mut left = base;
        let mut right = bounds[2];
        if left >= right {
            return None;
        }
        for edge in self.edges[..self.edge_count].iter().copied() {
            let value = edge.value(base * 16 + 8, y * 16 + 8);
            let threshold = i32::from(!edge.inclusive);
            let step = edge.a * 16;
            if step > 0 {
                let d = threshold - value;
                left = left.max(base + d.div_euclid(step) + i32::from(d.rem_euclid(step) != 0));
            } else if step < 0 {
                right = right.min(base + (value - threshold).div_euclid(-step) + 1);
            } else if value < threshold {
                return None;
            }
        }
        (left < right).then_some((left, right))
    }
}
fn project(p: [f32; 4], extent: [usize; 2]) -> Result<[i32; 2], Error> {
    let [x, y, _, w] = p;
    if w <= 0. {
        return Err(Error::Clipped);
    }
    let rhw = 1. / w;
    if !rhw.is_finite() {
        return Err(Error::NonFinite);
    }
    let hx = extent[0] as f32 * 8.;
    let hy = extent[1] as f32 * 8.;
    let coords = [
        fma::multiply_add(x * rhw, hx, hx),
        fma::multiply_add(-y * rhw, hy, hy),
    ];
    if !coords
        .into_iter()
        .all(|v| v.is_finite() && v.abs() <= 1048576.)
    {
        return Err(Error::Extent);
    }
    Ok(coords.map(|v| libm::rintf(v) as i32))
}
fn area(p: &[[i32; 2]]) -> i64 {
    (0..p.len())
        .map(|i| {
            let a = p[i];
            let b = p[(i + 1) % p.len()];
            i64::from(a[0]) * i64::from(b[1]) - i64::from(a[1]) * i64::from(b[0])
        })
        .sum()
}
fn clip(vertices: [Vertex; 3]) -> Result<([[f32; 4]; CAPACITY], usize), Error> {
    let mut input = [[0.; 4]; CAPACITY];
    for i in 0..3 {
        input[i] = vertices[i].clip;
    }
    let mut n = 3;
    for plane in 0..6 {
        let distance = |p: [f32; 4]| match plane {
            0 => p[3] + p[2],
            1 => p[3] - p[2],
            2 => p[3] + p[0],
            3 => p[3] - p[0],
            4 => p[3] - p[1],
            _ => p[3] + p[1],
        };
        let mut output = [[0.; 4]; CAPACITY];
        let mut count = 0;
        let mut push = |p: [f32; 4]| -> Result<(), Error> {
            if count == CAPACITY {
                return Err(Error::Clipped);
            }
            if !p.into_iter().all(f32::is_finite) {
                return Err(Error::NonFinite);
            }
            output[count] = p;
            count += 1;
            Ok(())
        };
        let edge = |a: [f32; 4], b: [f32; 4], da: f32, db: f32| {
            let inv = 1. / (db - da);
            core::array::from_fn(|k| (db * a[k] - da * b[k]) * inv)
        };
        for i in 0..n {
            let a = input[i];
            let b = input[(i + 1) % n];
            let da = distance(a);
            let db = distance(b);
            if !da.is_finite() || !db.is_finite() {
                return Err(Error::NonFinite);
            }
            if da >= 0. {
                push(a)?;
                if db < 0. {
                    push(edge(a, b, da, db))?;
                }
            } else if db > 0. {
                push(edge(b, a, db, da))?;
            }
        }
        input = output;
        n = count;
        if n < 3 {
            break;
        }
    }
    Ok((input, n))
}

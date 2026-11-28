//! Bounded software triangle pipeline, using source pre-GL clip Z in0..W.
//! Coverage and RGB565 quantization are explicit native policies, not GPU identity.
use super::{
    sampler::{Camera, Packet, QUAD, TRIANGLES, UV},
    shader::{Program, Varyings},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Projection,
    Varyings,
    Capacity,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    Geometry(Error),
    Sink(E),
}
impl<E> From<Error> for DrawError<E> {
    fn from(e: Error) -> Self {
        Self::Geometry(e)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    None,
    Back,
    Front,
    Both,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cull {
    None,
    Front,
    Back,
    Both,
}
#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub right_handed: bool,
    pub target_present: bool,
}
impl Context {
    /// Literal GlDriver.selectMaterial plus original Face/FACES enums. This
    /// resolves the GL face; it does not guess the caller's actual camera/target.
    pub fn cull(self, face: Face) -> Cull {
        let flip = (!self.target_present) == self.right_handed;
        match (face, flip) {
            (Face::None, _) => Cull::None,
            (Face::Both, _) => Cull::Both,
            (Face::Back, false) | (Face::Front, true) => Cull::Front,
            _ => Cull::Back,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeRule {
    TopLeft,
    BottomLeft,
}
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub extent: [usize; 2],
    pub scissor: Rect,
    pub cull: Cull,
    pub edge: EdgeRule,
}
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub clip: [f64; 4],
    pub varying: Varyings,
}
impl Vertex {
    const ZERO: Self = Self {
        clip: [0.; 4],
        varying: Varyings {
            quad: [0.; 2],
            calculated: [0.; 2],
            domain: [0.; 2],
            domain2: None,
        },
    };
}
#[derive(Clone, Copy, Debug)]
pub struct Fragment {
    pub x: usize,
    pub y: usize,
    pub depth: f64,
    pub reciprocal_w: f64,
    pub front: bool,
    pub varying: Varyings,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub input_triangles: usize,
    pub raster_triangles: usize,
    pub fragments: usize,
}
const CAP: usize = 9;
struct Polygon {
    vertices: [Vertex; CAP],
    len: usize,
}
impl Polygon {
    fn empty() -> Self {
        Self {
            vertices: [Vertex::ZERO; CAP],
            len: 0,
        }
    }
    fn push(&mut self, v: Vertex) -> Result<(), Error> {
        if self.len == CAP {
            return Err(Error::Capacity);
        }
        self.vertices[self.len] = v;
        self.len += 1;
        Ok(())
    }
}
fn distance(v: Vertex, p: usize) -> Result<f64, Error> {
    let [x, y, z, w] = v.clip;
    let d = match p {
        0 => x + w,
        1 => w - x,
        2 => y + w,
        3 => w - y,
        4 => z,
        _ => w - z,
    };
    if d.is_finite() {
        Ok(d)
    } else {
        Err(Error::Projection)
    }
}
fn blend2(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    core::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn between(a: Varyings, b: Varyings, t: f64) -> Result<Varyings, Error> {
    Ok(Varyings {
        quad: blend2(a.quad, b.quad, t),
        calculated: blend2(a.calculated, b.calculated, t),
        domain: blend2(a.domain, b.domain, t),
        domain2: match (a.domain2, b.domain2) {
            (Some(a), Some(b)) => Some(blend2(a, b, t)),
            (None, None) => None,
            _ => return Err(Error::Varyings),
        },
    })
}
fn intersect(mut a: Vertex, mut b: Vertex, p: usize) -> Result<Vertex, Error> {
    // Evaluate a shared edge in the same endpoint order in both triangles.
    let reversed = (0..4)
        .find_map(|i| {
            let c = a.clip[i].total_cmp(&b.clip[i]);
            (!c.is_eq()).then_some(c.is_gt())
        })
        .unwrap_or(false);
    if reversed {
        core::mem::swap(&mut a, &mut b)
    }
    let da = distance(a, p)?;
    let db = distance(b, p)?;
    let denominator = da - db;
    if denominator == 0. || !denominator.is_finite() {
        return Err(Error::Projection);
    }
    let t = da / denominator;
    if !t.is_finite() {
        return Err(Error::Projection);
    }
    let mut v = Vertex {
        clip: core::array::from_fn(|i| a.clip[i] + (b.clip[i] - a.clip[i]) * t),
        varying: between(a.varying, b.varying, t)?,
    };
    // Keep the intersection exactly on its plane, avoiding numeric drift.
    match p {
        0 => v.clip[0] = -v.clip[3],
        1 => v.clip[0] = v.clip[3],
        2 => v.clip[1] = -v.clip[3],
        3 => v.clip[1] = v.clip[3],
        4 => v.clip[2] = 0.,
        _ => v.clip[2] = v.clip[3],
    }
    if v.clip.into_iter().all(f64::is_finite) {
        Ok(v)
    } else {
        Err(Error::Projection)
    }
}
fn clip(input: &Polygon, output: &mut Polygon, p: usize) -> Result<(), Error> {
    output.len = 0;
    if input.len == 0 {
        return Ok(());
    }
    let mut prev = input.vertices[input.len - 1];
    let mut prev_inside = distance(prev, p)? >= 0.;
    for &current in &input.vertices[..input.len] {
        let inside = distance(current, p)? >= 0.;
        if inside != prev_inside {
            output.push(intersect(prev, current, p)?)?
        }
        if inside {
            output.push(current)?
        }
        prev = current;
        prev_inside = inside;
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct Screen {
    p: [f64; 2],
    inverse: f64,
    z: f64,
    varying: Varyings,
}
fn project(v: Vertex, extent: [usize; 2]) -> Result<Screen, Error> {
    let [x, y, z, w] = v.clip;
    if w <= 0. {
        return Err(Error::Projection);
    }
    let inverse = 1. / w;
    let p = [
        0.5 * (x * inverse + 1.) * extent[0] as f64,
        0.5 * (1. - y * inverse) * extent[1] as f64,
    ];
    let z = z * inverse;
    if p.into_iter().chain([inverse, z]).any(|v| !v.is_finite()) {
        return Err(Error::Projection);
    }
    Ok(Screen {
        p,
        inverse,
        z,
        varying: v.varying,
    })
}
#[derive(Clone, Copy)]
struct Edge {
    a: f64,
    b: f64,
    c: f64,
    inclusive: bool,
}
impl Edge {
    fn new(a: [f64; 2], b: [f64; 2], rule: EdgeRule) -> Self {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        Self {
            a: a[1] - b[1],
            b: dx,
            c: a[0] * b[1] - a[1] * b[0],
            inclusive: dy < 0.
                || (dy == 0.
                    && match rule {
                        EdgeRule::TopLeft => dx > 0.,
                        EdgeRule::BottomLeft => dx < 0.,
                    }),
        }
    }
    fn value(self, x: f64, y: f64) -> f64 {
        self.a * x + self.b * y + self.c
    }
    fn inside(self, value: f64) -> bool {
        super::float_bits::inside(value, self.inclusive)
    }
}
#[inline(always)]
fn interpolate(v: [Varyings; 3], q: [f64; 3], sum: f64) -> Result<Varyings, Error> {
    let pair = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        core::array::from_fn(|i| (a[i] * q[0] + b[i] * q[1] + c[i] * q[2]) / sum)
    };
    Ok(Varyings {
        quad: pair(v[0].quad, v[1].quad, v[2].quad),
        calculated: pair(v[0].calculated, v[1].calculated, v[2].calculated),
        domain: pair(v[0].domain, v[1].domain, v[2].domain),
        domain2: match (v[0].domain2, v[1].domain2, v[2].domain2) {
            (Some(a), Some(b), Some(c)) => Some(pair(a, b, c)),
            (None, None, None) => None,
            _ => return Err(Error::Varyings),
        },
    })
}
/// A row is an intersection of monotone, finite half-plane predicates. The
/// arithmetic and tie decision are the same as the reference per-pixel test.
enum Row {
    Span(core::ops::Range<i32>),
    Empty,
    Fallback,
}
fn first_change(
    mut lo: i32,
    mut hi: i32,
    initial: bool,
    mut inside: impl FnMut(i32) -> bool,
) -> i32 {
    while lo < hi {
        let middle = lo + (hi - lo) / 2;
        if inside(middle) == initial {
            lo = middle + 1;
        } else {
            hi = middle;
        }
    }
    lo
}
fn finite_lattice(edges: &[Edge; 3]) -> bool {
    // Every admitted pixel center is in [0,i32::MAX). This conservative bound
    // keeps each multiplication below MAX/8 and every addition far from
    // overflow, proving finite intermediates over the entire integer lattice.
    const LIMIT: f64 = f64::MAX / (8. * i32::MAX as f64);
    edges.iter().all(|e| {
        [e.a, e.b, e.c]
            .into_iter()
            .all(|v| v.is_finite() && libm::fabs(v) <= LIMIT)
    })
}
/// Cheap proposals only: f32 rounding, overflow, cancellation or hardware FTZ
/// may make these arbitrarily inaccurate. No proposal establishes coverage.
#[derive(Clone, Copy)]
struct RowHint {
    slope: f32,
    intercept: f32,
}
impl RowHint {
    fn new(e: Edge) -> Self {
        let a = e.a as f32;
        if a == 0. {
            return Self {
                slope: f32::NAN,
                intercept: f32::NAN,
            };
        }
        Self {
            slope: -(e.b as f32) / a,
            intercept: -(e.c as f32) / a - 0.5,
        }
    }
    fn proposal(self, y: i32) -> Option<i32> {
        let root = self.slope * (y as f32 + 0.5) + self.intercept;
        if !root.is_finite() {
            return None;
        }
        // Saturation and a failed add only reject a hint. Pixel coordinates
        // remain i32/f64; they are never reconstructed from this estimate.
        (root as i32).checked_add(1)
    }
}
/// Accept a proposed cut only when adjacent ORIGINAL predicates prove it.
/// The finite-lattice caller has already established monotonicity. One-pixel
/// corrections handle inclusive/exclusive exact-zero ties without an epsilon.
fn verified_change(
    proposal: i32,
    lo: i32,
    hi: i32,
    initial: bool,
    mut inside: impl FnMut(i32) -> bool,
) -> Option<i32> {
    if proposal <= lo || proposal >= hi {
        return None;
    }
    if inside(proposal) == initial {
        let next = proposal + 1; // proposal < hi <= i32::MAX
        (next < hi && inside(next) != initial).then_some(next)
    } else if inside(proposal - 1) == initial {
        Some(proposal)
    } else if proposal - 1 > lo && inside(proposal - 2) == initial {
        Some(proposal - 1)
    } else {
        None
    }
}
fn row_span(edges: &[Edge; 3], hints: &[RowHint; 3], mut lo: i32, mut hi: i32, y: i32) -> Row {
    if lo >= hi {
        return Row::Empty;
    }
    let cy = f64::from(y) + 0.5;
    for (e, hint) in edges.iter().zip(hints) {
        // finite_lattice certified every intermediate, not just the potentially
        // cancelling result. IEEE rounded multiplication/addition by finite
        // constants are monotone, so no interior sign change can be hidden.
        let endpoint = |x: i32| e.inside(e.value(f64::from(x) + 0.5, cy));
        if let Some(cut) = hint.proposal(y).and_then(|p| {
            // a==0 has no crossing. NaN/nonfinite edges were rejected by the
            // finite-lattice certificate before row_span could be called.
            (e.a != 0.)
                .then(|| verified_change(p, lo, hi, e.a < 0., endpoint))
                .flatten()
        }) {
            if e.a > 0. {
                lo = cut;
            } else {
                hi = cut;
            }
            continue;
        }
        let (left, right) = (endpoint(lo), endpoint(hi - 1));
        match (left, right) {
            (true, true) => {}
            (false, false) => return Row::Empty,
            (false, true) if e.a > 0. => {
                lo = first_change(lo + 1, hi, false, |x| {
                    e.inside(e.value(f64::from(x) + 0.5, cy))
                });
            }
            (true, false) if e.a < 0. => {
                hi = first_change(lo + 1, hi, true, |x| {
                    e.inside(e.value(f64::from(x) + 0.5, cy))
                });
            }
            _ => return Row::Fallback,
        }
        if lo >= hi {
            return Row::Empty;
        }
    }
    Row::Span(lo..hi)
}
pub mod mapping;

/// A clipped, projected and culled triangle. Coverage, interpolation and source
/// rounding order are shared by the reference and batched color paths.
/// Construction is exposed through packet_triangles(); fields cannot be forged.

pub struct Prepared {
    vertices: [Screen; 3],
    edges: [Edge; 3],
    area: f64,
    front: bool,
    bounds: Rect,
    certified: bool,
    hints: [RowHint; 3],
}
impl Prepared {
    fn new(vertices: [Vertex; 3], state: State) -> Result<Option<Self>, Error> {
        let mut v = [
            project(vertices[0], state.extent)?,
            project(vertices[1], state.extent)?,
            project(vertices[2], state.extent)?,
        ];
        let mut area = Edge::new(v[0].p, v[1].p, state.edge).value(v[2].p[0], v[2].p[1]);
        if !area.is_finite() {
            return Err(Error::Projection.into());
        }
        if area == 0. {
            return Ok(None);
        }
        let front = area < 0.;
        if state.cull == Cull::Both
            || (state.cull == Cull::Front && front)
            || (state.cull == Cull::Back && !front)
        {
            return Ok(None);
        }
        if area < 0. {
            v.swap(1, 2);
            area = -area;
        }
        let minx = v.iter().map(|v| v.p[0]).fold(f64::INFINITY, f64::min);
        let maxx = v.iter().map(|v| v.p[0]).fold(f64::NEG_INFINITY, f64::max);
        let miny = v.iter().map(|v| v.p[1]).fold(f64::INFINITY, f64::min);
        let maxy = v.iter().map(|v| v.p[1]).fold(f64::NEG_INFINITY, f64::max);
        let left = (libm::ceil(minx - 0.5) as i64)
            .max(i64::from(state.scissor.left))
            .max(0);
        let right = (libm::floor(maxx - 0.5) as i64)
            .min(i64::from(state.scissor.right) - 1)
            .min(state.extent[0] as i64 - 1);
        let top = (libm::ceil(miny - 0.5) as i64)
            .max(i64::from(state.scissor.top))
            .max(0);
        let bottom = (libm::floor(maxy - 0.5) as i64)
            .min(i64::from(state.scissor.bottom) - 1)
            .min(state.extent[1] as i64 - 1);
        if left > right || top > bottom {
            return Ok(None);
        }

        let edges = [
            Edge::new(v[1].p, v[2].p, state.edge),
            Edge::new(v[2].p, v[0].p, state.edge),
            Edge::new(v[0].p, v[1].p, state.edge),
        ];
        let certified = finite_lattice(&edges);
        // A nonempty clamped box is inside a validated <=i32::MAX viewport. Pixel
        // centers are exactly representable; avoid soft i64-to-double conversion.
        let left = left as i32;
        let end = right as i32 + 1;
        Ok(Some(Self {
            vertices: v,
            edges,
            area,
            front,
            certified,
            hints: edges.map(RowHint::new),
            bounds: Rect {
                left,
                right: end,
                top: top as i32,
                bottom: bottom as i32 + 1,
            },
        }))
    }
    pub fn bounds(&self) -> Rect {
        self.bounds
    }
    /// Exact reference fragment at a covered pixel. The caller must obtain the
    /// coordinate from spans(); bounds alone do not establish triangle coverage.
    #[inline(always)]
    pub fn fragment(&self, x: i32, y: i32) -> Result<Fragment, Error> {
        if x < self.bounds.left
            || x >= self.bounds.right
            || y < self.bounds.top
            || y >= self.bounds.bottom
        {
            return Err(Error::Input);
        }
        let v = self.vertices;
        let values = self
            .edges
            .map(|e| e.value(f64::from(x) + 0.5, f64::from(y) + 0.5));
        let b = values.map(|v| v / self.area);
        let q = core::array::from_fn(|i| b[i] * v[i].inverse);
        let sum = q[0] + q[1] + q[2];
        if sum <= 0. || !sum.is_finite() {
            return Err(Error::Projection);
        }
        let varying = interpolate(v.map(|v| v.varying), q, sum)?;
        let depth = b[0] * v[0].z + b[1] * v[1].z + b[2] * v[2].z;
        Ok(Fragment {
            x: x as usize,
            y: y as usize,
            depth,
            reciprocal_w: sum,
            front: self.front,
            varying,
        })
    }
    /// Visit the exact point-center coverage in source row/pixel order. All
    /// fragments, including transparent samples, remain present. Uncertifiable
    /// coverage uses the reference predicate, emitting one-pixel spans.
    pub fn spans<E>(
        &self,
        mut sink: impl FnMut(i32, core::ops::Range<i32>) -> Result<(), E>,
    ) -> Result<(), E> {
        self.spans_impl::<true, E>(&mut sink)
    }
    fn spans_impl<const SPANS: bool, E>(
        &self,
        sink: &mut impl FnMut(i32, core::ops::Range<i32>) -> Result<(), E>,
    ) -> Result<(), E> {
        let b = self.bounds;
        for y in b.top..b.bottom {
            if SPANS && self.certified {
                match row_span(&self.edges, &self.hints, b.left, b.right, y) {
                    Row::Span(range) => {
                        sink(y, range)?;
                        continue;
                    }
                    Row::Empty => continue,
                    Row::Fallback => {}
                }
            }
            for x in b.left..b.right {
                if self
                    .edges
                    .iter()
                    .all(|e| e.inside(e.value(f64::from(x) + 0.5, f64::from(y) + 0.5)))
                {
                    sink(y, x..x + 1)?;
                }
            }
        }
        Ok(())
    }
}
fn validate(state: State) -> Result<(), Error> {
    if state
        .extent
        .into_iter()
        .any(|v| v == 0 || v > i32::MAX as usize)
        || state.scissor.right < state.scissor.left
        || state.scissor.bottom < state.scissor.top
    {
        Err(Error::Input)
    } else {
        Ok(())
    }
}
/// Six-plane homogeneous clipping, then point-center coverage. The caller owns
/// shader execution and actual depth/stencil/discard/blending. No zero-alpha
/// fragments are suppressed here, so their depth/stencil effects remain possible.
pub fn triangle<E>(
    vertices: [Vertex; 3],
    state: State,
    mut sink: impl FnMut(Fragment) -> Result<(), E>,
) -> Result<Stats, DrawError<E>> {
    triangle_impl::<false, E>(vertices, state, &mut sink)
}
/// Same fragments and interpolation as triangle(), with certified row bounds.
/// Uncertified rows retain the reference per-pixel coverage checks.
pub fn triangle_spans<E>(
    vertices: [Vertex; 3],
    state: State,
    mut sink: impl FnMut(Fragment) -> Result<(), E>,
) -> Result<Stats, DrawError<E>> {
    triangle_impl::<true, E>(vertices, state, &mut sink)
}
fn triangle_impl<const SPANS: bool, E>(
    vertices: [Vertex; 3],
    state: State,
    sink: &mut impl FnMut(Fragment) -> Result<(), E>,
) -> Result<Stats, DrawError<E>> {
    triangle_visit(vertices, state, &mut |prepared| {
        let mut count = 0;
        prepared.spans_impl::<SPANS, _>(&mut |y, range| {
            for x in range {
                sink(prepared.fragment(x, y)?).map_err(DrawError::Sink)?;
                count += 1;
            }
            Ok::<(), DrawError<E>>(())
        })?;
        Ok(count)
    })
}
fn triangle_visit<E>(
    vertices: [Vertex; 3],
    state: State,
    sink: &mut impl FnMut(&Prepared) -> Result<usize, DrawError<E>>,
) -> Result<Stats, DrawError<E>> {
    validate(state)?;
    let count = vertices[0].varying.domain2.is_some();
    if vertices
        .iter()
        .any(|v| v.varying.domain2.is_some() != count)
    {
        return Err(Error::Varyings.into());
    }
    if vertices.iter().flat_map(|v| v.clip).any(|v| !v.is_finite()) {
        return Err(Error::Input.into());
    }
    let mut a = Polygon::empty();
    for v in vertices {
        a.push(v)?
    }
    let mut b = Polygon::empty();
    for p in 0..6 {
        clip(&a, &mut b, p)?;
        core::mem::swap(&mut a, &mut b);
        if a.len < 3 {
            return Ok(Stats {
                input_triangles: 1,
                ..Stats::default()
            });
        }
    }
    let mut stats = Stats {
        input_triangles: 1,
        ..Stats::default()
    };
    for i in 1..a.len - 1 {
        if let Some(prepared) =
            Prepared::new([a.vertices[0], a.vertices[i], a.vertices[i + 1]], state)?
        {
            stats.raster_triangles += 1;
            stats.fragments += sink(&prepared)?;
        }
    }
    Ok(stats)
}
/// Draw the original quad/UV/index sequence using actual Packet world geometry
/// and current Camera. Rebuild clip coordinates without a lossy screen inverse.
pub fn packet<E>(
    packet: &Packet,
    camera: Camera,
    program: &Program<'_>,
    state: State,
    mut sink: impl FnMut(Fragment) -> Result<(), E>,
) -> Result<Stats, DrawError<E>> {
    packet_impl::<false, E>(packet, camera, program, state, &mut sink)
}
/// Source Packet draw with certified span coverage and unchanged varying math.
pub fn packet_spans<E>(
    packet: &Packet,
    camera: Camera,
    program: &Program<'_>,
    state: State,
    mut sink: impl FnMut(Fragment) -> Result<(), E>,
) -> Result<Stats, DrawError<E>> {
    packet_impl::<true, E>(packet, camera, program, state, &mut sink)
}
fn packet_impl<const SPANS: bool, E>(
    packet: &Packet,
    camera: Camera,
    program: &Program<'_>,
    state: State,
    sink: &mut impl FnMut(Fragment) -> Result<(), E>,
) -> Result<Stats, DrawError<E>> {
    packet_triangles(packet, camera, program, state, |prepared| {
        let mut count = 0;
        prepared.spans_impl::<SPANS, _>(&mut |y, range| {
            for x in range {
                sink(prepared.fragment(x, y)?).map_err(DrawError::Sink)?;
                count += 1;
            }
            Ok::<(), DrawError<E>>(())
        })?;
        Ok(count)
    })
}
/// Visit original clipped/projected triangles once, allowing a batch mapping
/// to reuse setup across all covered pixels. A visitor returns its consumed
/// fragment count. It must retain actual pass/linked-shader ownership; this API
/// neither discards transparent fragments nor invents their depth/stencil data.
pub fn packet_triangles<E>(
    packet: &Packet,
    camera: Camera,
    program: &Program<'_>,
    state: State,
    mut sink: impl FnMut(&Prepared) -> Result<usize, DrawError<E>>,
) -> Result<Stats, DrawError<E>> {
    validate(state)?;
    let mut vertices = [Vertex::ZERO; 4];
    for i in 0..4 {
        vertices[i] = Vertex {
            clip: camera
                .clip(packet.world.point(QUAD[i]))
                .map_err(|_| DrawError::Geometry(Error::Projection))?,
            varying: program.vertex(UV[i]),
        };
    }
    let mut total = Stats::default();
    for indices in TRIANGLES {
        let stats = triangle_visit(indices.map(|i| vertices[i]), state, &mut sink)?;
        total.input_triangles += stats.input_triangles;
        total.raster_triangles += stats.raster_triangles;
        total.fragments += stats.fragments;
    }
    Ok(total)
}
/// Shared exact native alpha8/channel operation. No geometry or pass admission.
#[inline]
pub(crate) fn blend_word(destination: u16, source: super::art::Packed) -> u16 {
    let alpha = u32::from(source.alpha);
    if alpha == 0 {
        return destination;
    }
    if alpha == 255 {
        return source.rgb565;
    }
    let src = u32::from(source.rgb565);
    let dst = u32::from(destination);
    let channel = |shift: u32, mask: u32| {
        (((src >> shift) & mask) * alpha + ((dst >> shift) & mask) * (255 - alpha) + 127) / 255
    };
    ((channel(11, 31) << 11) | (channel(5, 63) << 5) | channel(0, 31)) as u16
}
/// Explicit opaque RGB565 color target. Depth/stencil ownership is deliberately
/// separate; callers must apply their actual pass state before committing color.
pub struct Rgb565<'a> {
    pixels: &'a mut [u16],
    extent: [usize; 2],
}
impl<'a> Rgb565<'a> {
    pub fn new(pixels: &'a mut [u16], extent: [usize; 2]) -> Result<Self, Error> {
        if extent.into_iter().any(|v| v == 0)
            || extent[0]
                .checked_mul(extent[1])
                .is_none_or(|n| n > pixels.len())
        {
            return Err(Error::Input);
        }
        Ok(Self { pixels, extent })
    }
    /// Exact native RGB565/alpha8 specialization of blend(). This is valid for
    /// an unmodified native sample, not arbitrary tinted/mixed shader output.
    /// All 5/6-bit source/destination channels and all 256 alpha levels are
    /// checked against the normalized path. No floating arithmetic is needed.
    #[inline]
    pub fn blend_packed(
        &mut self,
        x: usize,
        y: usize,
        source: super::art::Packed,
    ) -> Result<(), Error> {
        if x >= self.extent[0] || y >= self.extent[1] {
            return Err(Error::Input);
        }
        if source.alpha == 0 {
            return Ok(());
        }
        let pixel = &mut self.pixels[y * self.extent[0] + x];
        if source.alpha == 255 {
            *pixel = source.rgb565;
        } else {
            *pixel = blend_word(*pixel, source);
        }
        Ok(())
    }
    pub(crate) fn extent(&self) -> [usize; 2] {
        self.extent
    }
    pub(crate) fn row_mut(
        &mut self,
        y: usize,
        range: core::ops::Range<usize>,
    ) -> Result<&mut [u16], Error> {
        if y >= self.extent[1] || range.start > range.end || range.end > self.extent[0] {
            return Err(Error::Input);
        }
        let start = y * self.extent[0];
        Ok(&mut self.pixels[start + range.start..start + range.end])
    }
    /// Native normalized-channel source-alpha blend and nearest RGB565 store;
    /// this quantization policy is not an original GPU color-buffer precision claim.
    pub fn blend(&mut self, x: usize, y: usize, rgba: [f64; 4]) -> Result<(), Error> {
        if x >= self.extent[0] || y >= self.extent[1] || rgba.into_iter().any(|v| !v.is_finite()) {
            return Err(Error::Input);
        }
        let rgba = rgba.map(|v| v.clamp(0., 1.));
        let alpha = rgba[3];
        if alpha == 0. {
            return Ok(());
        }
        let old = self.pixels[y * self.extent[0] + x];
        let max = [31., 63., 31.];
        let dst = [
            f64::from(old >> 11) / 31.,
            f64::from((old >> 5) & 63) / 63.,
            f64::from(old & 31) / 31.,
        ];
        let rgb: [u16; 3] = core::array::from_fn(|i| {
            libm::floor((rgba[i] * alpha + dst[i] * (1. - alpha)) * max[i] + 0.5) as u16
        });
        self.pixels[y * self.extent[0] + x] = (rgb[0] << 11) | (rgb[1] << 5) | rgb[2];
        Ok(())
    }
}

#[cfg(test)]
mod span_tests {
    use super::*;
    #[test]
    fn proposed_cuts_require_original_neighbors_even_at_integer_limits() {
        for (lo, hi) in [
            (0, 1),
            (0, 2),
            (0, 17),
            (0, 466),
            (i32::MAX - 466, i32::MAX),
            (0, i32::MAX),
        ] {
            for boundary in [lo, lo + 1, lo + (hi - lo) / 2, hi - 1, hi] {
                for initial in [false, true] {
                    for proposal in [
                        i32::MIN,
                        lo,
                        boundary.saturating_sub(2),
                        boundary.saturating_sub(1),
                        boundary,
                        boundary.saturating_add(1),
                        boundary.saturating_add(2),
                        hi,
                        i32::MAX,
                    ] {
                        let mut calls = 0;
                        let result = verified_change(proposal, lo, hi, initial, |x| {
                            assert!((lo..hi).contains(&x));
                            calls += 1;
                            if x < boundary { initial } else { !initial }
                        });
                        if let Some(cut) = result {
                            assert_eq!(cut, boundary);
                        }
                        assert!(calls <= 3);
                        if proposal == boundary && lo < boundary && boundary < hi {
                            assert_eq!(result, Some(boundary));
                            assert_eq!(calls, 2);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn hinted_rows_match_original_predicates_with_extreme_scales_and_cancellation() {
        let mut seed = 0x175c_2856_4aa8_u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 32) as u32
        };
        let scales = [-1000, -150, -126, -50, 0, 50, 126, 500, 900];
        let mut accepted = 0;
        for case in 0..30_000 {
            let lo = if case % 7 == 0 { i32::MAX - 64 } else { 0 };
            let hi = lo + 64;
            let y = (next() & 0x7fff_ffff) as i32;
            let scale = libm::scalbn(1., scales[case % scales.len()]);
            let a = (f64::from(next() % 17) - 8.) * scale;
            let b = (f64::from(next() % 17) - 8.) * scale;
            let root = f64::from(lo) + f64::from(next() % 257) / 4.;
            let c = -(a * (root + 0.5) + b * (f64::from(y) + 0.5));
            let edge = Edge {
                a,
                b,
                c,
                inclusive: case % 2 == 0,
            };
            let edges = [edge; 3];
            assert!(finite_lattice(&edges));
            let hints = edges.map(RowHint::new);
            let inside = |x| edge.inside(edge.value(f64::from(x) + 0.5, f64::from(y) + 0.5));
            if let Some(p) = hints[0].proposal(y) {
                if a != 0. && verified_change(p, lo, hi, a < 0., inside).is_some() {
                    accepted += 1;
                }
            }
            match row_span(&edges, &hints, lo, hi, y) {
                Row::Span(range) => {
                    for x in lo..hi {
                        assert_eq!(range.contains(&x), inside(x), "case {case} x {x}");
                    }
                }
                Row::Empty => assert!((lo..hi).all(|x| !inside(x)), "case {case}"),
                Row::Fallback => panic!("finite monotone edge unexpectedly fell back"),
            }
        }
        // Large-cancellation and out-of-f32-range cases intentionally reject
        // hints; ordinary cases must exercise the actually accepted path too.
        assert!(accepted > 100);
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                RowHint {
                    slope: value,
                    intercept: 0.
                }
                .proposal(1),
                None
            );
        }
    }
    #[test]
    fn row_search_is_bounded_and_finiteness_is_certified_before_bisection() {
        for width in [
            0,
            1,
            2,
            3,
            4,
            15,
            16,
            17,
            64,
            65,
            466,
            1024,
            65535,
            i32::MAX,
        ] {
            for boundary in [0, 1.min(width), width / 2, (width - 1).max(0), width] {
                for initial in [false, true] {
                    let mut calls = 0;
                    let found = first_change(0, width, initial, |x| {
                        calls += 1;
                        if x < boundary { initial } else { !initial }
                    });
                    assert_eq!(found, boundary);
                    assert!(calls <= 32 - (width as u32).leading_zeros());
                }
            }
        }
        let good = Edge {
            a: 1.,
            b: -1.,
            c: 0.,
            inclusive: true,
        };
        assert!(finite_lattice(&[good; 3]));
        for value in [f64::NAN, f64::INFINITY, f64::MAX] {
            let mut bad = good;
            bad.c = value;
            assert!(!finite_lattice(&[bad; 3]));
        }
        let large = Edge {
            a: f64::MAX / (8. * i32::MAX as f64),
            b: f64::MAX / (8. * i32::MAX as f64),
            c: f64::MAX / (8. * i32::MAX as f64),
            inclusive: false,
        };
        assert!(finite_lattice(&[large; 3]));
        assert!(
            large
                .value(f64::from(i32::MAX) - 0.5, f64::from(i32::MAX) - 0.5)
                .is_finite()
        );
    }
}

//! Draw-only source tile geometry. No clock, material or membership writes.
//! The raster/texture/shader backend and cross-scene scheduler remain separate.
use super::{Pass, ReadScene, Surface};
use crate::{
    reel_objects::ObjectState,
    symbol_animation::{Element, Name, Symbol},
    text_presentation::resources::matrix::Affine,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Scene,
    Projection,
    MissingParent,
}
#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub position: [f64; 3],
    pub scale: [f64; 3],
    pub rotation: [f64; 4],
}
impl Transform {
    pub const IDENTITY: Self = Self {
        position: [0.; 3],
        scale: [1.; 3],
        rotation: [0., 0., 0., 1.],
    };
    /// Literal H3D quaternion matrix, then source per-axis scale and translation.
    /// A non-unit quaternion is not silently normalized.
    pub fn affine(self) -> Result<Affine, Error> {
        if self
            .position
            .into_iter()
            .chain(self.scale)
            .chain(self.rotation)
            .any(|v| !v.is_finite())
        {
            return Err(Error::Input);
        }
        let [x, y, z, w] = self.rotation;
        let t = x * x;
        let n = x * y;
        let i = x * z;
        let s = x * w;
        let a = y * y;
        let r = y * z;
        let l = y * w;
        let o = z * z;
        let h = z * w;
        let [sx, sy, sz] = self.scale;
        let [px, py, pz] = self.position;
        let m = Affine {
            rows: [
                [
                    (1. - 2. * (a + o)) * sx,
                    2. * (n - h) * sy,
                    2. * (i + l) * sz,
                    px,
                ],
                [
                    2. * (n + h) * sx,
                    (1. - 2. * (t + o)) * sy,
                    2. * (r - s) * sz,
                    py,
                ],
                [
                    2. * (i - l) * sx,
                    2. * (r + s) * sy,
                    (1. - 2. * (t + a)) * sz,
                    pz,
                ],
            ],
        };
        if m.valid() { Ok(m) } else { Err(Error::Input) }
    }
}
// Source multiply3x4 has THREE linear terms, not an extra +0. Keeping that
// grouping also preserves signed zero in degenerate transforms.
fn multiply(parent: Affine, local: Affine) -> Affine {
    Affine {
        rows: core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let value = local.rows[0][j] * parent.rows[i][0]
                    + local.rows[1][j] * parent.rows[i][1]
                    + local.rows[2][j] * parent.rows[i][2];
                if j == 3 {
                    value + parent.rows[i][3]
                } else {
                    value
                }
            })
        }),
    }
}
/// Original Object.calcAbsPos ordinary, absolute, follow and default branches.
/// `parent` and `follow` are actual already-synchronized source world matrices.
pub fn compose(
    local: Transform,
    parent: Option<Affine>,
    follow: Option<Affine>,
    default: Option<Affine>,
    flags: u32,
) -> Result<Affine, Error> {
    if parent
        .into_iter()
        .chain(follow)
        .chain(default)
        .any(|m| !m.valid())
    {
        return Err(Error::Input);
    }
    let own = local.affine()?;
    let mut world = if let Some(follow) = follow {
        if flags & 8 != 0 {
            let mut m = multiply(parent.ok_or(Error::MissingParent)?, own);
            for i in 0..3 {
                m.rows[i][3] = local.position[i] + follow.rows[i][3];
            }
            m
        } else {
            multiply(follow, own)
        }
    } else if flags & 2048 == 0 {
        parent.map_or(own, |p| multiply(p, own))
    } else {
        own
    };
    if let Some(d) = default {
        world = multiply(world, d)
    }
    if world.valid() {
        Ok(world)
    } else {
        Err(Error::Input)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// Row0/1/2 numerators and row3 homogeneous denominator.
    pub rows: [[f64; 4]; 4],
    pub reverse_depth: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub depth: f64,
    pub w: f64,
}
fn dot(c: [f64; 4], p: [f64; 3]) -> f64 {
    p[0] * c[0] + p[1] * c[1] + p[2] * c[2] + c[3]
}
fn js_round(x: f64) -> f64 {
    if x == 0. || !x.is_finite() {
        return x;
    }
    if (-0.5..0.).contains(&x) {
        return -0.;
    }
    let low = libm::floor(x);
    if x - low < 0.5 { low } else { low + 1. }
}
impl Camera {
    /// Source homogeneous position, before the original GL emitter's Z remap.
    /// W=0 is retained for clipping; project() separately rejects division by0.
    pub fn clip(self, p: [f64; 3]) -> Result<[f64; 4], Error> {
        if self
            .rows
            .iter()
            .flatten()
            .chain(p.iter())
            .any(|v| !v.is_finite())
        {
            return Err(Error::Input);
        }
        let c = self.rows.map(|r| dot(r, p));
        if c.into_iter().all(f64::is_finite) {
            Ok(c)
        } else {
            Err(Error::Projection)
        }
    }
    /// Camera.project, including optional JS Math.round rather than Rust's
    /// different negative-half rounding. Coordinates are viewport-relative.
    pub fn project(self, p: [f64; 3], viewport: [f64; 2], rounded: bool) -> Result<Point, Error> {
        if self
            .rows
            .iter()
            .flatten()
            .chain(p.iter())
            .chain(viewport.iter())
            .any(|v| !v.is_finite())
            || viewport.iter().any(|&v| v <= 0.)
        {
            return Err(Error::Input);
        }
        let w = dot(self.rows[3], p);
        if w == 0. {
            return Err(Error::Projection);
        }
        let inverse = 1. / w;
        let mut x = 0.5 * (dot(self.rows[0], p) * inverse + 1.) * viewport[0];
        let mut y = 0.5 * (1. - dot(self.rows[1], p) * inverse) * viewport[1];
        let depth = dot(self.rows[2], p) * inverse;
        if rounded {
            x = js_round(x);
            y = js_round(y)
        }
        if [x, y, depth, w].into_iter().all(f64::is_finite) {
            Ok(Point { x, y, depth, w })
        } else {
            Err(Error::Projection)
        }
    }
    /// Exact alpha depth key, which treats negative W differently from project.z.
    pub fn depth(self, p: [f64; 3]) -> Result<f64, Error> {
        if self
            .rows
            .iter()
            .flatten()
            .chain(p.iter())
            .any(|v| !v.is_finite())
        {
            return Err(Error::Input);
        }
        let r = dot(self.rows[2], p);
        let w = dot(self.rows[3], p);
        let d = if w > 0. { r / w } else { -r / w };
        if d.is_finite() {
            Ok(d)
        } else {
            Err(Error::Projection)
        }
    }
}
/// Actor-owned local fields absent from the tile animator's Node snapshot.
/// Constructor defaults are proven by the captured TileElement/Object path;
/// animated fields must be supplied by their actual owner, not reset here.
#[derive(Clone, Copy, Debug)]
pub struct Extras {
    pub element_scale: [f64; 3],
    pub element_rotation: [f64; 4],
    pub mesh_position: [f64; 3],
    pub mesh_rotation: [f64; 4],
    pub mesh_scale_z: f64,
    pub element_follow: Option<Affine>,
    pub mesh_follow: Option<Affine>,
    pub element_default: Option<Affine>,
    pub mesh_default: Option<Affine>,
}
impl Extras {
    pub const CONSTRUCTOR: Self = Self {
        element_scale: [1.; 3],
        element_rotation: [0., 0., 0., 1.],
        mesh_position: [0.; 3],
        mesh_rotation: [0., 0., 0., 1.],
        mesh_scale_z: 1.,
        element_follow: None,
        mesh_follow: None,
        element_default: None,
        mesh_default: None,
    };
}
#[derive(Clone, Copy, Debug)]
pub struct Holder {
    pub world: Affine,
    pub attached: bool,
    pub visible: bool,
    pub emission: u64,
}
impl Holder {
    /// Ordinary un-followed holder branch. Scale/rotation are supplied explicitly;
    /// pose/Z/activity/emission are read from the actual retained object's state.
    pub fn retained(
        s: ObjectState,
        ancestor: Affine,
        scale: [f64; 3],
        rotation: [f64; 4],
    ) -> Result<Self, Error> {
        let world = compose(
            Transform {
                position: [s.pose.x, s.pose.y, s.pose.z],
                scale,
                rotation,
            },
            Some(ancestor),
            None,
            None,
            0,
        )?;
        Ok(Self {
            world,
            attached: s.pose.attached,
            visible: s.pose.visible,
            emission: s.pose.emission,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub element: Element,
    pub symbol: Symbol,
    pub layer: i32,
    pub depth: f64,
    pub holder_emission: u64,
    pub child_index: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Packet {
    pub key: Key,
    pub world: Affine,
    pub origin: [f64; 3],
    pub corners: [Point; 4],
    pub surface: Surface,
    pub pass: Pass,
}
pub const QUAD: [[f64; 3]; 4] = [
    [-0.5, -0.5, 0.],
    [0.5, -0.5, 0.],
    [-0.5, 0.5, 0.],
    [0.5, 0.5, 0.],
];
pub const UV: [[f64; 2]; 4] = [[0., 1.], [1., 1.], [0., 0.], [1., 0.]];
pub const TRIANGLES: [[usize; 3]; 2] = [[0, 1, 2], [2, 1, 3]];
fn descends(flags: u32, computing_static: bool) -> bool {
    flags & 2 != 0 && (flags & 4 == 0 || flags & 128 == 0 || computing_static)
}
/// Sample an actual direct child and current material; neither owner can advance
/// from a draw. No cell-center substitution, stencil invention or missing-texture
/// fallback. Surface texture keys remain unresolved until the real backend.
pub fn sample(
    scene: &impl ReadScene,
    symbol: Symbol,
    child_index: usize,
    holder: Holder,
    extras: Extras,
    camera: Camera,
    viewport: [f64; 2],
    pass: Pass,
    computing_static: bool,
) -> Result<Option<Packet>, Error> {
    let e = scene.child_at(symbol, child_index).ok_or(Error::Scene)?;
    let node = scene.node(e).map_err(|_| Error::Scene)?;
    if !holder.attached
        || !holder.visible
        || !descends(
            scene.holder_flags(symbol).map_err(|_| Error::Scene)?,
            computing_static,
        )
        || !descends(node.flags, computing_static)
        || !descends(node.mesh_flags, computing_static)
        || (node.mesh_flags & 4 != 0 && !computing_static)
    {
        return Ok(None);
    }
    let element = compose(
        Transform {
            position: node.position,
            scale: extras.element_scale,
            rotation: extras.element_rotation,
        },
        Some(holder.world),
        extras.element_follow,
        extras.element_default,
        node.flags,
    )?;
    let world = compose(
        Transform {
            position: extras.mesh_position,
            scale: [node.mesh_scale[0], node.mesh_scale[1], extras.mesh_scale_z],
            rotation: extras.mesh_rotation,
        },
        Some(element),
        extras.mesh_follow,
        extras.mesh_default,
        node.mesh_flags,
    )?;
    let origin = world.point([0.; 3]);
    let depth = camera.depth(origin)?;
    let mut corners = [Point {
        x: 0.,
        y: 0.,
        depth: 0.,
        w: 1.,
    }; 4];
    for (i, p) in QUAD.into_iter().enumerate() {
        corners[i] = camera.project(world.point(p), viewport, false)?;
    }
    let surface = *scene.surface(e).map_err(|_| Error::Scene)?;
    Ok(Some(Packet {
        key: Key {
            element: e,
            symbol,
            layer: pass.layer,
            depth,
            holder_emission: holder.emission,
            child_index,
        },
        world,
        origin,
        corners,
        surface,
        pass,
    }))
}
/// Actual equal-depth ties retain the prepended pass list: reverse mesh emission
/// order. Caller supplies real holder chronology and child order, not cell IDs.
/// Layer/source depth sort applies within ONE scene; no cross-scene grouping.
pub fn sort(keys: &mut [Key], reverse_depth: bool) -> Result<(), Error> {
    if keys.iter().any(|k| !k.depth.is_finite()) {
        return Err(Error::Input);
    }
    // Source emitPass PREPENDS entries. For fully equal provenance (e.g. more
    // than one supplied pass), retain reverse caller emission order as well.
    keys.reverse();
    for i in 1..keys.len() {
        let key = keys[i];
        let mut j = i;
        while j > 0 && before(key, keys[j - 1], reverse_depth) {
            keys[j] = keys[j - 1];
            j -= 1;
        }
        keys[j] = key;
    }
    Ok(())
}
fn before(a: Key, b: Key, reverse: bool) -> bool {
    if a.layer != b.layer {
        return a.layer < b.layer;
    }
    if a.depth != b.depth {
        return if reverse {
            a.depth < b.depth
        } else {
            a.depth > b.depth
        };
    }
    if a.holder_emission != b.holder_emission {
        return a.holder_emission > b.holder_emission;
    }
    a.child_index > b.child_index
}
/// Native catalog names are not native Game symbol numbers.
pub fn source_name(kind: u8) -> Option<Name> {
    crate::symbol_catalog::native(kind)
}

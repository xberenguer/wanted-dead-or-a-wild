//! Literal TileMaterial UV state and shader uniforms. Texture sampling and GPU
//! execution remain separate; no clock or scene membership changes occur here.
use super::Surface;
use crate::tile_animation::{Material, Tile};
mod generated;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Target,
    Texture,
    Mirror,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub atlas: [u16; 2],
    pub xy: [u16; 2],
    pub size: [u16; 2],
    /// Literal atlas loader dx and original-height - (trim-height + offsetY).
    pub offset: [i16; 2],
    pub original: [u16; 2],
}
pub fn region(tile: Tile) -> Option<Region> {
    let n = tile.0;
    if (0x10000..0x10015).contains(&n) {
        generated::STATIC.get((n - 0x10000) as usize).copied()
    } else {
        n.checked_sub(1)
            .and_then(|i| generated::FRAMES.get(i as usize))
            .copied()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Clamp,
    Repeat,
    Mirror,
}
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub rotation: f64,
    pub fit: bool,
    pub wrap: Wrap,
}
impl Settings {
    pub const CONSTRUCTOR: Self = Self {
        rotation: 0.,
        fit: false,
        wrap: Wrap::Clamp,
    };
}
/// Nullable VecBacking state. Values remain distinct from absent components,
/// including NaNs and signed zero; shader conversion defaults null XYZ to zero.
#[derive(Clone, Copy, Debug)]
pub struct Vector(pub [Option<f64>; 4]);
impl Vector {
    pub const ZERO: Self = Self([Some(0.), Some(0.), Some(0.), None]);
    pub const REPEAT: Self = Self([Some(1.), Some(1.), Some(0.), None]);
    pub fn xyz(self) -> [f64; 3] {
        core::array::from_fn(|i| self.0[i].unwrap_or(0.))
    }
}
/// Actual property vector state. calculateUV changes only X/Y; nullable Z/W and
/// the whole repeat vector survive. Supply actor-owned state on every snapshot.
#[derive(Clone, Copy, Debug)]
pub struct Properties {
    pub position: Vector,
    pub scale: Vector,
    pub margin: Vector,
    pub offset: Vector,
    pub repeat: Vector,
    pub fixed_width: Option<f64>,
    pub fixed_height: Option<f64>,
}
impl Properties {
    pub const CONSTRUCTOR: Self = Self {
        position: Vector::ZERO,
        scale: Vector::ZERO,
        margin: Vector::ZERO,
        offset: Vector::ZERO,
        repeat: Vector::REPEAT,
        fixed_width: None,
        fixed_height: None,
    };
    /// Source arithmetic preserves infinities/NaNs/negative sizes. A later
    /// raster admission must not rewrite observable metadata while rejecting it.
    pub fn calculate(&mut self, r: Region) {
        let aw = f64::from(r.atlas[0]);
        let ah = f64::from(r.atlas[1]);
        let w = f64::from(r.size[0]);
        let h = f64::from(r.size[1]);
        self.position.0[0] = Some(f64::from(r.xy[0]) / aw);
        self.position.0[1] = Some(f64::from(r.xy[1]) / ah);
        self.scale.0[0] = Some(w / aw);
        self.scale.0[1] = Some(h / ah);
        self.margin.0[0] = Some(self.fixed_width.map_or(0., |v| (v - w) / v));
        self.margin.0[1] = Some(self.fixed_height.map_or(0., |v| (v - h) / v));
        self.offset.0[0] = Some(self.fixed_width.map_or(0., |_| f64::from(r.offset[0]) / aw));
        self.offset.0[1] = Some(
            self.fixed_height
                .map_or(0., |_| f64::from(r.offset[1]) / ah),
        );
    }
    pub fn uniforms(self, r: Region, s: Settings) -> Result<Uniforms, Error> {
        let enabled = if self.repeat.0[0] != Some(1.) || self.repeat.0[1] != Some(1.) {
            true
        } else {
            match s.wrap {
                Wrap::Clamp => false,
                Wrap::Repeat => true,
                Wrap::Mirror => return Err(Error::Mirror),
            }
        };
        // calculateUV writes X/Y before updateShaderValues; nulls are not
        // possible there in this combined operation. Retain nullable Z/W.
        let position = self.position.xyz();
        let scale = self.scale.xyz();
        let margin = self.margin.xyz();
        let mut domain_offsets = [0.; 3];
        if enabled {
            for (i, value) in domain_offsets[..2].iter_mut().enumerate() {
                let v = scale[i] * margin[i] * 0.5;
                *value = if v < 0. { 0. } else { v };
            }
        }
        let tile_positions =
            core::array::from_fn(|i| match (self.position.0[i], self.offset.0[i]) {
                (Some(a), Some(b)) => a - b,
                _ => self.position.0[i].unwrap_or(0.),
            });
        // Source domainOffsets.z is null. Its subtraction is skipped and the
        // original nullable tilePosition.z survives until to3dPoint defaults it.
        let tile_offsets = [
            tile_positions[0] - domain_offsets[0],
            tile_positions[1] - domain_offsets[1],
            tile_positions[2],
        ];
        let bounds = [
            position[0],
            position[1],
            position[0] + scale[0],
            position[1] + scale[1],
        ];
        let hx = 0.5 / f64::from(r.atlas[0]);
        let hy = 0.5 / f64::from(r.atlas[1]);
        let c = libm::cos(s.rotation);
        let n = libm::sin(s.rotation);
        Ok(Uniforms {
            repeat_enabled: enabled,
            repeat: self.repeat.xyz(),
            domain_intervals: [scale[0] / (1. - margin[0]), scale[1] / (1. - margin[1]), 0.],
            domain_offsets,
            tile_positions,
            tile_offsets,
            bounds,
            clamp_bounds: [
                bounds[0] + hx,
                bounds[1] + hy,
                bounds[2] - hx,
                bounds[3] - hy,
            ],
            tile_rotation: [c, -n, n, c],
            rotation: s.rotation,
            fit: if s.fit { 1. } else { 0. },
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Uniforms {
    pub repeat_enabled: bool,
    pub repeat: [f64; 3],
    pub domain_intervals: [f64; 3],
    pub domain_offsets: [f64; 3],
    pub tile_positions: [f64; 3],
    pub tile_offsets: [f64; 3],
    pub bounds: [f64; 4],
    pub clamp_bounds: [f64; 4],
    pub tile_rotation: [f64; 4],
    pub rotation: f64,
    pub fit: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Mapping {
    pub tile: Tile,
    pub region: Region,
    pub properties: Properties,
    pub uniforms: Uniforms,
}
/// Read current Packet/Scene material slot and explicit prior vector/actor state.
/// A null diffuse contributes no mapping; no guessed art or prior uniform erasure.
pub fn resolve(
    surface: &Surface,
    target: u8,
    mut previous: Properties,
    settings: Settings,
) -> Result<Option<Mapping>, Error> {
    if usize::from(target) >= surface.targets() {
        return Err(Error::Target);
    }
    let Some(tile) = surface.diffuse(target) else {
        return Ok(None);
    };
    let region = region(tile).ok_or(Error::Texture)?;
    previous.fixed_width = surface.width(target);
    previous.fixed_height = surface.height(target);
    previous.calculate(region);
    Ok(Some(Mapping {
        tile,
        region,
        properties: previous,
        uniforms: previous.uniforms(region, settings)?,
    }))
}

//! Decoded original MultiTileTextureShader vertex/fragment equations. Sampler
//! callbacks own actual texture/filter/LOD behavior; this is not GPU emulation.
use super::uv::Uniforms;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    TextureCount,
    Varyings,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    Program(Error),
    Sample(E),
}
#[derive(Clone, Copy, Debug)]
pub struct Globals {
    pub rotation: f64,
    pub fit: f64,
    pub tile_rotation: [f64; 4],
}
impl Globals {
    /// Read the one actual material's shared shader settings. Other target
    /// slots use these same globals, rather than inventing per-slot rotation.
    pub fn from_uniforms(u: &Uniforms) -> Self {
        Self {
            rotation: u.rotation,
            fit: u.fit,
            tile_rotation: u.tile_rotation,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Varyings {
    pub quad: [f64; 2],
    pub calculated: [f64; 2],
    pub domain: [f64; 2],
    pub domain2: Option<[f64; 2]>,
}
pub struct Program<'a> {
    first: &'a Uniforms,
    second: Option<&'a Uniforms>,
    globals: Globals,
}
impl<'a> Program<'a> {
    /// Source tile materials instantiate this shader for one/two contiguous
    /// diffuse slots. Missing/holey material lifecycle stays with the owner.
    pub fn new(tiles: &'a [Uniforms], globals: Globals) -> Result<Self, Error> {
        if !(1..=2).contains(&tiles.len()) {
            return Err(Error::TextureCount);
        }
        Ok(Self::bound(&tiles[0], tiles.get(1), globals))
    }
    /// Borrow existing material-slot uniforms directly. First is mandatory;
    /// second remains slot1, never a compacted replacement for a missing slot0.
    /// No 240-byte-per-slot uniform copy or additional owned arena is needed.
    pub fn bound(first: &'a Uniforms, second: Option<&'a Uniforms>, globals: Globals) -> Self {
        Self {
            first,
            second,
            globals,
        }
    }
    /// Actual source vertex stage, before interpolation. No clamp or cell snap.
    pub fn vertex(&self, uv: [f64; 2]) -> Varyings {
        let g = self.globals;
        let mut original = uv;
        if g.rotation != 0. {
            let p = [2. * uv[0] - 1., 2. * uv[1] - 1.];
            let m = g.tile_rotation;
            // Literal GLSL: vec2 *= mat2(mat.xy,mat.zw), columns per constructor.
            let p = [p[0] * m[0] + p[1] * m[1], p[0] * m[2] + p[1] * m[3]];
            let factor = 1. - libm::fabs(libm::sin(g.rotation * 2.)) * 0.5 * g.fit;
            original = [0.5 * (p[0] * factor) + 0.5, 0.5 * (p[1] * factor) + 0.5];
        }
        let u = self.first;
        Varyings {
            quad: uv,
            calculated: [
                original[0] * u.domain_intervals[0] + u.tile_positions[0],
                original[1] * u.domain_intervals[1] + u.tile_positions[1],
            ],
            domain: domain(u, original),
            domain2: self.second.map(|u| domain(u, original)),
        }
    }
    /// Address stage for exactly one texture. With an unmodified white pixel
    /// color the source fragment result is this sample unchanged. Tinted pixels
    /// and two-texture materials must retain shade() and its actual operations.
    pub fn single_texture_uv(&self, v: Varyings) -> Result<Option<[f64; 2]>, Error> {
        if self.second.is_some() {
            return Err(Error::TextureCount);
        }
        if v.domain2.is_some() {
            return Err(Error::Varyings);
        }
        Ok(texture_uv(self.first, v.domain))
    }
    /// Shade interpolated source varyings. No alpha discard, framebuffer blend,
    /// depth/stencil write or filtering is guessed by this tile shader.
    pub fn shade<E>(
        &self,
        v: Varyings,
        pixel: [f64; 4],
        mut sample: impl FnMut(usize, [f64; 2]) -> Result<[f64; 4], E>,
    ) -> Result<[f64; 4], DrawError<E>> {
        if v.domain2.is_some() != self.second.is_some() {
            return Err(DrawError::Program(Error::Varyings));
        }
        let mut color = match texture_uv(self.first, v.domain) {
            Some(uv) => sample(0, uv).map_err(DrawError::Sample)?,
            None => [0.; 4],
        };
        if let (Some(d), Some(second)) = (v.domain2, self.second) {
            let color2 = match texture_uv(second, d) {
                Some(uv) => sample(1, uv).map_err(DrawError::Sample)?,
                None => [0.; 4],
            };
            // Source Mix applies to ALL RGBA components using color2.w.
            // In particular alpha is not the ordinary source-over equation.
            for i in 0..4 {
                color[i] = color[i] * (1. - color2[3]) + color2[i] * color2[3];
            }
        }
        Ok(core::array::from_fn(|i| pixel[i] * color[i]))
    }
}
fn domain(u: &Uniforms, uv: [f64; 2]) -> [f64; 2] {
    core::array::from_fn(|i| {
        let mut v = uv[i] * u.domain_intervals[i];
        if u.repeat_enabled {
            v *= u.repeat[i];
            v += u.domain_offsets[i];
        }
        v
    })
}
/// Source sampleInBounds address calculation. Bounds are inclusive; half-texel
/// clamping occurs AFTER the region test. GLSL mod wraps negative coordinates
/// with floor, rather than Rust's remainder. Outside returns transparent RGBA,
/// not a fabricated atlas-edge sample or an implicit fragment discard.
pub fn texture_uv(u: &Uniforms, mut uv: [f64; 2]) -> Option<[f64; 2]> {
    if u.repeat_enabled {
        for (i, v) in uv.iter_mut().enumerate() {
            let period = u.domain_intervals[i];
            *v -= period * libm::floor(*v / period);
        }
    }
    for (i, v) in uv.iter_mut().enumerate() {
        *v += u.tile_offsets[i];
    }
    if !(uv[0] >= u.bounds[0]
        && uv[0] <= u.bounds[2]
        && uv[1] >= u.bounds[1]
        && uv[1] <= u.bounds[3])
    {
        return None;
    }
    // Shader metadata is passed unchanged. NaN coordinates fail the range test;
    // valid original regions have ordered finite half-texel clamp bounds.
    Some(core::array::from_fn(|i| {
        let v = uv[i];
        let low = u.clamp_bounds[i];
        let high = u.clamp_bounds[i + 2];
        if v.is_nan() || low.is_nan() || high.is_nan() {
            f64::NAN
        } else {
            let v = if v < low { low } else { v };
            if v > high { high } else { v }
        }
    }))
}

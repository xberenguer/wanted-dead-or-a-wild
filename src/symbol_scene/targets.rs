//! Literal All-target scale/material binding for the retained symbol subtree.
//! Timed work belongs to Object; this adapter neither invents nor advances time.
use super::{
    ReadScene,
    sampler::{self, Holder},
};
use crate::{
    reel_objects::ObjectState,
    symbol_animation::{Error, Symbol},
    text_presentation::resources::matrix::Affine,
    text_tween::{Object, State, Target},
};

/// Source object transform plus the actual current direct-child material list.
/// Each supported TileElement has one material on its mesh. Attached-child
/// order matches Object.getMaterials DFS; detached materials are excluded.
pub trait Scene: ReadScene {
    fn scale(&self, symbol: Symbol) -> Result<[f64; 3], Error>;
    fn set_scale(&mut self, symbol: Symbol, scale: [f64; 3]) -> Result<(), Error>;
}
pub struct Binding<'a, S: Scene> {
    pub scene: &'a mut S,
    pub symbol: Symbol,
}
impl<S: Scene> Binding<'_, S> {
    /// Original z.init(null) reads the live scale, but initializes color to
    /// WHITE, regardless of existing materials. A later inactive update pulls
    /// the first material. Explicit home-state construction remains separate.
    pub fn initialize(&self) -> Result<Object, Error> {
        let s = self.scene.scale(self.symbol)?;
        Object::with_state(State {
            scale: [s[0], s[1], s[2], 1.],
            color: [1.; 4],
        })
        .map_err(|_| Error::Input)
    }
}
impl<S: Scene> Target for Binding<'_, S> {
    type Error = Error;
    fn scale(&mut self, cache: &mut [f64; 4], animated: bool) -> Result<(), Error> {
        if animated {
            self.scene
                .set_scale(self.symbol, [cache[0], cache[1], cache[2]])
        } else {
            let v = self.scene.scale(self.symbol)?;
            cache[..3].copy_from_slice(&v);
            Ok(())
        }
    }
    fn color(&mut self, cache: &mut [f64; 4], animated: bool) -> Result<(), Error> {
        if animated {
            // Material access is live at THIS channel boundary, not cached
            // when the tween began. Backends must reject a failed frame if
            // bounded value allocation fails after a prior material write.
            let n = self.scene.child_count(self.symbol);
            for i in 0..n {
                let e = self.scene.child_at(self.symbol, i).ok_or(Error::Scene)?;
                self.scene.material_mut(e)?.set_color(*cache)?
            }
        } else if let Some(e) = self.scene.child_at(self.symbol, 0) {
            *cache = self.scene.surface(e)?.color()
        }
        Ok(())
    }
}
/// Draw-only holder transform from the real retained pose and bound scale.
/// Each actual child keeps its existing element/mesh transforms and material.
pub fn holder(
    scene: &impl Scene,
    symbol: Symbol,
    state: ObjectState,
    ancestor: Affine,
    rotation: [f64; 4],
) -> Result<Holder, sampler::Error> {
    Holder::retained(
        state,
        ancestor,
        scene.scale(symbol).map_err(|_| sampler::Error::Scene)?,
        rotation,
    )
}

pub(super) fn valid(scale: [f64; 3]) -> Result<(), Error> {
    if scale.into_iter().any(|v| !v.is_finite()) {
        Err(Error::Input)
    } else {
        Ok(())
    }
}
pub(super) fn update(old: &mut [f64; 3], flags: &mut u32, value: [f64; 3]) {
    if old.iter().zip(value).any(|(a, b)| *a != b) {
        *flags |= 1;
        if *flags & 131072 != 0 {
            *flags |= 262144
        }
    }
    *old = value;
}
impl<const N: usize, const E: usize> Scene for super::Graph<N, E> {
    fn scale(&self, s: Symbol) -> Result<[f64; 3], Error> {
        Ok(self.holder(s)?.scale)
    }
    fn set_scale(&mut self, s: Symbol, v: [f64; 3]) -> Result<(), Error> {
        valid(v)?;
        let h = self.holder_mut(s)?;
        update(&mut h.scale, &mut h.flags, v);
        Ok(())
    }
}

pub mod pool;

pub mod retained;

//! Separate mutable descriptors per real symbol, sharing only immutable atlas
//! frame lists. A bounded sparse store retains speed overrides without eviction.
//! The captured native descriptor domain changes only .tile and clip .fps.
use super::{Catalog, generated};
use crate::{
    symbol_animation::{Bank, Error, Symbol},
    tile_animation::Tile,
};
use core::mem::MaybeUninit;
#[derive(Clone, Copy)]
struct Speed {
    symbol: Symbol,
    clip: u8,
    fps: f64,
}
pub struct Catalogs<const N: usize, const F: usize> {
    window: Catalog,
    selected: Option<Symbol>,
    played: [Option<u32>; N],
    speeds: [Option<Speed>; F],
}
impl<const N: usize, const F: usize> Catalogs<N, F> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0 || N > u16::MAX as usize {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            Catalog::initialize(
                &mut *core::ptr::addr_of_mut!((*p).window).cast::<MaybeUninit<Catalog>>(),
            );
            core::ptr::addr_of_mut!((*p).selected).write(None);
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).played)
                    .cast::<Option<u32>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..F {
                core::ptr::addr_of_mut!((*p).speeds)
                    .cast::<Option<Speed>>()
                    .add(i)
                    .write(None)
            }
            Ok(&mut *p)
        }
    }
    fn index(s: Symbol) -> Result<usize, Error> {
        let i = s.0.checked_sub(1).ok_or(Error::Symbol)? as usize;
        if i < N { Ok(i) } else { Err(Error::Symbol) }
    }
    pub fn register(&mut self, s: Symbol) -> Result<(), Error> {
        let i = Self::index(s)?;
        if self.played[i].is_some() {
            return Err(Error::State);
        }
        self.played[i] = Some(0);
        Ok(())
    }
    pub fn registered(&self, s: Symbol) -> bool {
        Self::index(s).is_ok_and(|i| self.played[i].is_some())
    }
    /// Save actual edits before another symbol can use the shared working copy.
    /// Capacity/input failures leave all persistent records unchanged.
    pub fn flush(&mut self) -> Result<(), Error> {
        let Some(symbol) = self.selected else {
            return Ok(());
        };
        let mut mask = 0;
        let mut fps = [0.; 22];
        let mut count = 0;
        for i in 0..22 {
            let d = self.window.definitions[i];
            let base = generated::DEFINITIONS[i];
            let a = self.window.clips[i];
            let b = generated::CLIPS[i];
            let expected_name = if d.tile != base.tile {
                generated::BINDINGS
                    .iter()
                    .find(|b| b.definition == i)
                    .ok_or(Error::Input)?
                    .name
            } else {
                base.name
            };
            if d.name != expected_name
                || d.clip != base.clip
                || a.frames != b.frames
                || a.width.to_bits() != b.width.to_bits()
                || a.height.to_bits() != b.height.to_bits()
                || a.looping != b.looping
                || a.start != b.start
                || a.end != b.end
                || a.reset != b.reset
                || a.target != b.target
                || !a.fps.is_finite()
                || a.fps <= 0.
            {
                return Err(Error::Input);
            }
            if d.tile != base.tile {
                if d.tile != a.frames[0] {
                    return Err(Error::Input);
                }
                mask |= 1 << i;
            }
            fps[i] = a.fps;
            if a.fps.to_bits() != b.fps.to_bits() {
                count += 1;
            }
        }
        if count
            > self
                .speeds
                .iter()
                .filter(|s| s.is_none_or(|s| s.symbol == symbol))
                .count()
        {
            return Err(Error::Capacity);
        }
        for item in &mut self.speeds {
            if item.is_some_and(|s| s.symbol == symbol) {
                *item = None
            }
        }
        for (i, value) in fps.into_iter().enumerate() {
            if value.to_bits() != generated::CLIPS[i].fps.to_bits() {
                *self.speeds.iter_mut().find(|s| s.is_none()).unwrap() = Some(Speed {
                    symbol,
                    clip: i as u8,
                    fps: value,
                });
            }
        }
        self.played[Self::index(symbol)?] = Some(mask);
        Ok(())
    }
    pub fn bank(&mut self, s: Symbol) -> Result<Bank<'_, 'static>, Error> {
        let i = Self::index(s)?;
        let mask = self.played[i].ok_or(Error::Symbol)?;
        if self.selected != Some(s) {
            self.flush()?;
            self.window.reset();
            for j in 0..22 {
                if mask & (1 << j) != 0 {
                    self.window.definitions[j].tile = self.window.clips[j].frames[0];
                    self.window.definitions[j].name = generated::BINDINGS
                        .iter()
                        .find(|b| b.definition == j)
                        .ok_or(Error::Input)?
                        .name;
                }
            }
            for x in self.speeds.iter().flatten().filter(|x| x.symbol == s) {
                self.window.clips[x.clip as usize].fps = x.fps;
            }
            self.selected = Some(s);
        }
        Ok(self.window.bank())
    }
    pub fn speed_overrides(&self) -> usize {
        self.speeds.iter().flatten().count()
    }
    pub fn definition_tile(&mut self, s: Symbol, index: usize) -> Result<Option<Tile>, Error> {
        let b = self.bank(s)?;
        b.definitions.get(index).map(|d| d.tile).ok_or(Error::Input)
    }
}

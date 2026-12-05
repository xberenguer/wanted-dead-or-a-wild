//! Actual tile SymbolAnimator and independent per-object catalog descriptors.
//! The scene owner supplies each source operation and receives real callbacks.
use crate::{
    symbol_animation::{self as a, Error, Name, Scope, Symbol},
    symbol_catalog::instances::Catalogs,
    tile_animation::Future,
};
use core::mem::MaybeUninit;
pub struct Animators<
    const N: usize,
    const E: usize,
    const D: usize,
    const C: usize,
    const T: usize,
    const F: usize,
> {
    symbols: a::Symbols<N, E, D, C, T>,
    catalogs: Catalogs<N, F>,
    work: [bool; N],
}
impl<const N: usize, const E: usize, const D: usize, const C: usize, const T: usize, const F: usize>
    Animators<N, E, D, C, T, F>
{
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        let p = storage.as_mut_ptr();
        unsafe {
            a::Symbols::initialize(
                &mut *core::ptr::addr_of_mut!((*p).symbols)
                    .cast::<MaybeUninit<a::Symbols<N, E, D, C, T>>>(),
            )?;
            Catalogs::initialize(
                &mut *core::ptr::addr_of_mut!((*p).catalogs).cast::<MaybeUninit<Catalogs<N, F>>>(),
            )?;
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).work)
                    .cast::<bool>()
                    .add(i)
                    .write(false);
            }
            Ok(&mut *p)
        }
    }
    pub fn register(&mut self, s: Symbol) -> Result<(), Error> {
        if self.catalogs.registered(s) {
            return Err(Error::State);
        }
        self.symbols.register(s)?;
        self.catalogs.register(s)
    }
    pub fn ensure_registered(&mut self, s: Symbol) -> Result<(), Error> {
        if self.catalogs.registered(s) {
            Ok(())
        } else {
            self.register(s)
        }
    }
    pub fn begin_play(
        &mut self,
        s: Symbol,
        n: Name,
        delay: f64,
        f: Future,
    ) -> Result<Scope, Error> {
        let scope = self.symbols.begin_play(s, n, delay, f)?;
        self.work[s.0 as usize - 1] = true;
        Ok(scope)
    }
    pub fn begin_update(&mut self, s: Symbol, dt: f64) -> Result<Scope, Error> {
        self.symbols.begin_update(s, dt)
    }
    pub fn begin_cancel(&mut self, s: Symbol) -> Result<Scope, Error> {
        self.symbols.begin_cancel(s)
    }
    pub fn begin_stop(&mut self, s: Symbol) -> Result<Scope, Error> {
        self.symbols.begin_stop(s)
    }
    pub fn next_event(
        &mut self,
        scope: Scope,
        scene: &mut impl a::Scene,
    ) -> Result<Option<a::Event>, Error> {
        let s = self.symbols.scope_symbol(scope)?;
        let result = self
            .symbols
            .next_event(scope, &mut self.catalogs.bank(s)?, scene);
        self.catalogs.flush()?;
        if result.as_ref().is_ok_and(Option::is_none) {
            let mut handles = [a::Handle::EMPTY; E];
            self.work[s.0 as usize - 1] = self.symbols.state(s)?.queue.is_some()
                || self.symbols.mapped_handles(s, &mut handles)? > 0;
        }
        result
    }
    pub fn set_speed(&mut self, s: Symbol, fps: f64) -> Result<(), Error> {
        self.symbols
            .set_speed(s, fps, &mut self.catalogs.bank(s)?)?;
        self.catalogs.flush()
    }
    pub fn symbols(&self) -> &a::Symbols<N, E, D, C, T> {
        &self.symbols
    }
    pub fn release_releasable(&mut self) -> Result<(), Error> {
        while let Some(h) = self.symbols.next_releasable() {
            self.symbols.release(h)?;
        }
        Ok(())
    }
    pub fn set_override(&mut self, s: Symbol, n: Option<Name>) -> Result<(), Error> {
        self.symbols.set_override(s, n)
    }
    pub fn has_work(&self, s: Symbol) -> Result<bool, Error> {
        self.symbols.state(s)?;
        Ok(self.work[s.0 as usize - 1])
    }
    pub fn descriptor(
        &mut self,
        s: Symbol,
        i: usize,
    ) -> Result<(Name, Option<crate::tile_animation::Tile>, f64), Error> {
        let b = self.catalogs.bank(s)?;
        let d = b.definitions.get(i).ok_or(Error::Input)?;
        Ok((d.name, d.tile, b.clips[d.clip].fps))
    }
    pub fn speed_overrides(&self) -> usize {
        self.catalogs.speed_overrides()
    }
    pub fn requested_loop(&mut self, s: Symbol, n: Name) -> Result<bool, Error> {
        self.catalogs.bank(s)?.requested_loop(s, n)
    }
}

//! Source semantic keys connected to actual retained text owners/resources.
//! Key leases survive GateReady, replacement, Removed callbacks and the rest
//! of that same owner traversal. They end only after Layer drops the resource.
use super::{
    Input,
    fit::Bounds,
    layer::{self, Layer, View},
    owners::{Handle, OwnerEvent},
    resources::{Money, matrix::Affine},
};
use crate::{
    win_key::{self, Id, Key, Keys},
    win_sequence::TextVariant,
};
use core::mem::MaybeUninit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Key(win_key::Error),
    Layer(layer::Error),
    State,
}
impl From<win_key::Error> for Error {
    fn from(e: win_key::Error) -> Self {
        Self::Key(e)
    }
}
impl From<layer::Error> for Error {
    fn from(e: layer::Error) -> Self {
        Self::Layer(e)
    }
}
struct Lease {
    handle: Handle,
    id: Id,
}
/// A non-text caller's owned lease, separate from a borrowed lookup ID.
/// It cannot be cloned or forged from key_id; release consumes it exactly once.
#[must_use = "release this lease when its real callback/material lifetime ends"]
pub struct KeyLease(Id);
impl KeyLease {
    pub fn id(&self) -> Id {
        self.0
    }
}

/// K covers distinct keys held by text AND any other registration/timer leases.
/// N covers simultaneous text owners including replaced/ending tails. B bounds
/// the source key bytes. These are capacity limits, not original UID/order rules.
pub struct KeyedLayer<const N: usize, const T: usize, const K: usize, const B: usize> {
    layer: Layer<N, T>,
    keys: Keys<K, B>,
    leases: [Option<Lease>; N],
    updating: Option<Handle>,
}
impl<const N: usize, const T: usize, const K: usize, const B: usize> KeyedLayer<N, T, K, B> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        let p = storage.as_mut_ptr();
        unsafe {
            Layer::initialize(
                &mut *core::ptr::addr_of_mut!((*p).layer).cast::<MaybeUninit<Layer<N, T>>>(),
            )?;
            Keys::initialize(
                &mut *core::ptr::addr_of_mut!((*p).keys).cast::<MaybeUninit<Keys<K, B>>>(),
            )?;
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).leases)
                    .cast::<Option<Lease>>()
                    .add(i)
                    .write(None);
            }
            core::ptr::addr_of_mut!((*p).updating).write(None);
            Ok(&mut *p)
        }
    }
    /// Acquire a separate lease for a captured line/material/timer callback.
    /// Its actual containing owner must call release_key at its lifetime end.
    pub fn lease_key(&mut self, key: &Key<B>) -> Result<KeyLease, Error> {
        Ok(KeyLease(self.keys.intern(key)?))
    }
    pub fn release_key(&mut self, lease: KeyLease) -> Result<(), Error> {
        Ok(self.keys.release(lease.0)?)
    }
    pub fn key(&self, id: Id) -> Result<&Key<B>, Error> {
        Ok(self.keys.key(id)?)
    }
    pub fn key_leases(&self, id: Id) -> Result<u32, Error> {
        Ok(self.keys.leases(id)?)
    }
    pub fn key_count(&self) -> usize {
        self.keys.occupied()
    }
    pub fn key_id(&self, h: Handle) -> Option<Id> {
        self.leases
            .iter()
            .flatten()
            .find(|e| e.handle == h)
            .map(|e| e.id)
    }
    pub fn start(
        &mut self,
        variant: TextVariant,
        key: &Key<B>,
        input: Input,
        position: [f64; 3],
    ) -> Result<Handle, Error> {
        let slot = self
            .leases
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Key(win_key::Error::Capacity))?;
        let id = self.keys.intern(key)?;
        let handle = match self.layer.start(variant, id.value(), input, position) {
            Ok(h) => h,
            Err(e) => {
                self.keys.release(id)?;
                return Err(e.into());
            }
        };
        self.leases[slot] = Some(Lease { handle, id });
        Ok(handle)
    }
    pub fn lookup(&self, variant: TextVariant, key: &Key<B>) -> Option<Handle> {
        self.keys
            .lookup(key)
            .and_then(|id| self.layer.lookup(variant, id.value()))
    }
    pub fn end_key(&mut self, variant: TextVariant, key: &Key<B>) -> Result<Option<Handle>, Error> {
        if !self.layer.usable() {
            return Err(Error::Layer(layer::Error::State));
        }
        let Some(id) = self.keys.lookup(key) else {
            return Ok(None);
        };
        Ok(self.layer.end_key(variant, id.value())?)
    }
    pub fn end(&mut self, h: Handle) -> Result<(), Error> {
        Ok(self.layer.end(h)?)
    }
    pub fn skip(&mut self, h: Handle) -> Result<(), Error> {
        Ok(self.layer.skip(h)?)
    }
    pub fn view(&self, h: Handle) -> Option<View<'_>> {
        self.layer.view(h)
    }
    pub fn next_created_after(&self, birth: u64) -> Option<(Handle, u64)> {
        self.layer.next_created_after(birth)
    }
    pub fn occupied(&self) -> usize {
        self.layer.occupied()
    }
    pub fn pending_timers(&self) -> usize {
        self.layer.pending_timers()
    }
    pub fn usable(&self) -> bool {
        self.layer.usable()
    }
    pub fn begin_registration_update(
        &mut self,
        variant: TextVariant,
        dt: f64,
    ) -> Result<(), Error> {
        Ok(self.layer.begin_registration_update(variant, dt)?)
    }
    pub fn next_registration_event(
        &mut self,
        model: Affine,
        money: Money<'_>,
        camera: impl FnMut(Bounds) -> Option<Bounds>,
    ) -> Result<Option<OwnerEvent>, Error> {
        Ok(self.layer.next_registration_event(model, money, camera)?)
    }
    pub fn begin_owner_update(&mut self, h: Handle, dt: f64) -> Result<(), Error> {
        self.layer.begin_owner_update(h, dt)?;
        self.updating = Some(h);
        Ok(())
    }
    pub fn next_owner_event(
        &mut self,
        model: Affine,
        money: Money<'_>,
        camera: impl FnMut(Bounds) -> Option<Bounds>,
    ) -> Result<Option<OwnerEvent>, Error> {
        if let Some(event) = self.layer.next_owner_event(model, money, camera)? {
            return Ok(Some(event));
        }
        if let Some(h) = self.updating.take() {
            if self.layer.view(h).is_none() {
                let slot = self
                    .leases
                    .iter()
                    .position(|e| e.as_ref().is_some_and(|e| e.handle == h))
                    .ok_or(Error::State)?;
                let e = self.leases[slot].as_ref().ok_or(Error::State)?;
                self.keys.release(e.id)?;
                self.leases[slot] = None;
            }
        }
        Ok(None)
    }
}

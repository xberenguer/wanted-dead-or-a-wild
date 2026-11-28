//! Actual retained text-owner/resource connection. Traversal order, model and
//! camera inputs belong to the live scene; this layer never invents them.
use super::{
    fit::Bounds,
    owners::{Handle, OwnerEvent, Owners},
    resources::{self, matrix::Affine, Money, Resources},
    Error as OwnerError, Input, Snapshot,
};
use crate::win_sequence::TextVariant;
use core::mem::MaybeUninit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Owner(OwnerError),
    Resource(resources::Error),
    State,
}
impl From<OwnerError> for Error {
    fn from(e: OwnerError) -> Self {
        Self::Owner(e)
    }
}
impl From<resources::Error> for Error {
    fn from(e: resources::Error) -> Self {
        Self::Resource(e)
    }
}
struct Entry {
    handle: Handle,
    key: u64,
    variant: TextVariant,
    resources: Resources,
}
pub struct Layer<const N: usize, const T: usize> {
    owners: Owners<N, T>,
    entries: [Option<Entry>; N],
    updating: Option<Handle>,
    fault: bool,
}
pub struct View<'a> {
    pub handle: Handle,
    pub key: u64,
    pub variant: TextVariant,
    pub snapshot: Snapshot,
    pub resources: &'a Resources,
}
impl<const N: usize, const T: usize> Layer<N, T> {
    /// Initialize directly in caller-owned aligned PSRAM. There is no full
    /// arena temporary on the firmware task stack and no font/frame allocation.
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        let p = storage.as_mut_ptr();
        unsafe {
            Owners::initialize(
                &mut *core::ptr::addr_of_mut!((*p).owners).cast::<MaybeUninit<Owners<N, T>>>(),
            )?;
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).entries)
                    .cast::<Option<Entry>>()
                    .add(i)
                    .write(None);
            }
            core::ptr::addr_of_mut!((*p).updating).write(None);
            core::ptr::addr_of_mut!((*p).fault).write(false);
            Ok(&mut *p)
        }
    }
    fn entry(&self, h: Handle) -> Result<&Entry, Error> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.handle == h)
            .ok_or(Error::State)
    }
    fn check(&self) -> Result<(), Error> {
        if self.usable() {
            Ok(())
        } else {
            Err(Error::State)
        }
    }
    /// The key is the actual calling presentation's win key. Position is the
    /// actual gd/model-local placement, not a shifted symbol-renderer anchor.
    /// Blank resources are staged here; there are no glyphs or visible owners
    /// until the original registration delay creates and updates the entity.
    pub fn start(
        &mut self,
        variant: TextVariant,
        key: u64,
        input: Input,
        position: [f64; 3],
    ) -> Result<Handle, Error> {
        self.check()?;
        let slot = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(OwnerError::Capacity)?;
        let resources = Resources::new(variant.binding(), position)?;
        let handle = self.owners.start(variant, key, input)?;
        self.entries[slot] = Some(Entry {
            handle,
            key,
            variant,
            resources,
        });
        Ok(handle)
    }
    pub fn end(&mut self, h: Handle) -> Result<(), Error> {
        self.check()?;
        Ok(self.owners.end(h)?)
    }
    pub fn end_key(&mut self, variant: TextVariant, key: u64) -> Result<Option<Handle>, Error> {
        self.check()?;
        Ok(self.owners.end_key(variant, key)?)
    }
    pub fn lookup(&self, variant: TextVariant, key: u64) -> Option<Handle> {
        self.owners.lookup(variant, key)
    }
    pub fn skip(&mut self, h: Handle) -> Result<(), Error> {
        self.check()?;
        Ok(self.owners.skip(h)?)
    }
    pub fn view(&self, h: Handle) -> Option<View<'_>> {
        let e = self.entry(h).ok()?;
        Some(View {
            handle: h,
            key: e.key,
            variant: e.variant,
            snapshot: self.owners.snapshot(h)?,
            resources: &e.resources,
        })
    }
    pub fn next_created_after(&self, birth: u64) -> Option<(Handle, u64)> {
        self.owners.next_created_after(birth)
    }
    pub fn occupied(&self) -> usize {
        self.owners.occupied()
    }
    pub fn pending_timers(&self) -> usize {
        self.owners.pending_timers()
    }
    pub fn usable(&self) -> bool {
        !self.fault && self.owners.usable()
    }
    fn apply(
        &mut self,
        event: OwnerEvent,
        model: Affine,
        money: Money<'_>,
        camera: impl FnMut(Bounds) -> Option<Bounds>,
    ) -> Result<OwnerEvent, Error> {
        if let OwnerEvent::Actor { handle, event: e } = event {
            let resources = &mut self
                .entries
                .iter_mut()
                .flatten()
                .find(|r| r.handle == handle)
                .ok_or(Error::State)?
                .resources;
            if let Err(error) =
                resources.apply(self.owners.actor_mut(handle)?, e, model, money, camera)
            {
                self.fault = true;
                return Err(error.into());
            }
        }
        Ok(event)
    }
    /// Call these registration components in actual scene order, interleaved
    /// with other presentation components. A numeric variant loop is not a
    /// substitute for recovered scene order.
    pub fn begin_registration_update(
        &mut self,
        variant: TextVariant,
        dt: f64,
    ) -> Result<(), Error> {
        self.check()?;
        Ok(self.owners.begin_registration_update(variant, dt)?)
    }
    /// Geometry is applied before returning each event to the caller, so a
    /// synchronous future can safely admit another presentation on this frame.
    pub fn next_registration_event(
        &mut self,
        model: Affine,
        money: Money<'_>,
        camera: impl FnMut(Bounds) -> Option<Bounds>,
    ) -> Result<Option<OwnerEvent>, Error> {
        self.check()?;
        let Some(event) = self.owners.next_registration_event()? else {
            return Ok(None);
        };
        Ok(Some(self.apply(event, model, money, camera)?))
    }
    pub fn begin_owner_update(&mut self, h: Handle, dt: f64) -> Result<(), Error> {
        self.check()?;
        self.owners.begin_owner_update(h, dt)?;
        self.updating = Some(h);
        Ok(())
    }
    pub fn next_owner_event(
        &mut self,
        model: Affine,
        money: Money<'_>,
        camera: impl FnMut(Bounds) -> Option<Bounds>,
    ) -> Result<Option<OwnerEvent>, Error> {
        self.check()?;
        if let Some(event) = self.owners.next_owner_event()? {
            return Ok(Some(self.apply(event, model, money, camera)?));
        }
        if let Some(h) = self.updating.take() {
            if self.owners.snapshot(h).is_none() {
                let slot = self
                    .entries
                    .iter()
                    .position(|e| e.as_ref().is_some_and(|e| e.handle == h))
                    .ok_or(Error::State)?;
                self.entries[slot] = None;
            }
        }
        Ok(None)
    }
}

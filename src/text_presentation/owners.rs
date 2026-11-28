//! Registration-owned delay queues and retained text entities. Source creates
//! children only from actual gd Component.after callbacks. Stable native handles
//! are not Haxe symbol UIDs and never reconstruct financial/server event history.
use crate::presentation_timers::{Cursor, TimerPool};
use super::{Actor, Error, Event, Input, Snapshot, TextVariant, countup};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    slot: u8,
    generation: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OwnerEvent {
    Created { handle: Handle, birth: u64 },
    Actor { handle: Handle, event: Event },
}
struct Entry {
    handle: Handle,
    key: u64,
    variant: TextVariant,
    input: Input,
    lookup: bool,
    end_requested: bool,
    birth: Option<u64>,
    actor: Option<Actor>,
}
struct RegistrationUpdate {
    cursor: Cursor,
    pending: Option<Handle>,
}
/// T must cover the at most two pending source timers per occupied slot.
/// Native integration should initialize caller-owned PSRAM in place.
pub struct Owners<const N: usize, const T: usize> {
    entries: [Option<Entry>; N],
    generations: [u32; N],
    timers: TimerPool<T>,
    registration: Option<RegistrationUpdate>,
    owner: Option<Handle>,
    birth: u64,
    fault: bool,
}
fn bank(v: TextVariant) -> u8 {
    use TextVariant::*;
    match v {
        BaseManual => 0,
        SuperLow => 1,
        BaseAutoplayNormal => 2,
        BaseAutoplayTurbo => 3,
        TrainTurbo => 4,
        TrainNormal => 5,
        MultiplierNormal => 6,
        MultiplierTurbo => 7,
        IdleNormal => 8,
        IdleTurbo => 9,
        IdleSuper => 10,
    }
}
fn tag(h: Handle, kind: u32) -> u32 {
    (h.generation << 9) | (u32::from(h.slot) << 1) | kind
}
fn from_tag(t: u32) -> (Handle, u32) {
    (
        Handle {
            slot: ((t >> 1) & 255) as u8,
            generation: t >> 9,
        },
        t & 1,
    )
}
impl<const N: usize, const T: usize> Owners<N, T> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0 || N > 256 || T < 2 * N || T > u16::MAX as usize {
            return Err(Error::Input);
        }
        let p = storage.as_mut_ptr();
        // Unique disjoint fields, initialized without a whole large temporary.
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).entries)
                    .cast::<Option<Entry>>()
                    .add(i)
                    .write(None);
                core::ptr::addr_of_mut!((*p).generations)
                    .cast::<u32>()
                    .add(i)
                    .write(0);
            }
            TimerPool::initialize(
                &mut *core::ptr::addr_of_mut!((*p).timers).cast::<MaybeUninit<TimerPool<T>>>(),
            );
            core::ptr::addr_of_mut!((*p).registration).write(None);
            core::ptr::addr_of_mut!((*p).owner).write(None);
            core::ptr::addr_of_mut!((*p).birth).write(0);
            core::ptr::addr_of_mut!((*p).fault).write(false);
            Ok(&mut *p)
        }
    }
    pub fn usable(&self) -> bool {
        !self.fault
    }
    fn entry(&self, h: Handle) -> Result<&Entry, Error> {
        self.entries
            .get(usize::from(h.slot))
            .and_then(Option::as_ref)
            .filter(|e| e.handle == h)
            .ok_or(Error::State)
    }
    fn entry_mut(&mut self, h: Handle) -> Result<&mut Entry, Error> {
        self.entries
            .get_mut(usize::from(h.slot))
            .and_then(Option::as_mut)
            .filter(|e| e.handle == h)
            .ok_or(Error::State)
    }
    /// The exact win key comes from the calling presentation adapter. A repeated
    /// key within one registration ends the old instance and keeps its tail.
    /// No text owner is created until that registration's delay timer fires.
    pub fn start(&mut self, variant: TextVariant, key: u64, input: Input) -> Result<Handle, Error> {
        if self.fault {
            return Err(Error::State);
        }
        // Validate before ending an old instance or changing any queue/identity.
        let _validated = Actor::new(variant, input)?;
        let slot = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let generation = self.generations[slot]
            .checked_add(1)
            .filter(|v| *v < (1 << 23))
            .ok_or(Error::Capacity)?;
        if self.timers.live() == T {
            return Err(Error::Capacity);
        }
        let old = self
            .entries
            .iter()
            .flatten()
            .find(|e| e.lookup && e.variant == variant && e.key == key)
            .map(|e| e.handle);
        if let Some(h) = old {
            self.end(h)?;
        }
        let h = Handle {
            slot: slot as u8,
            generation,
        };
        self.timers
            .schedule(bank(variant), variant.binding().delay, tag(h, 0))
            .map_err(|_| Error::Capacity)?;
        self.generations[slot] = generation;
        self.entries[slot] = Some(Entry {
            handle: h,
            key,
            variant,
            input,
            lookup: true,
            end_requested: false,
            birth: None,
            actor: None,
        });
        Ok(h)
    }
    pub fn lookup(&self, variant: TextVariant, key: u64) -> Option<Handle> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.lookup && e.variant == variant && e.key == key)
            .map(|e| e.handle)
    }
    /// Original gd.end(win) resolves the currently mapped instance by win key.
    /// Missing instances return an already-complete future in the source.
    pub fn end_key(&mut self, variant: TextVariant, key: u64) -> Result<Option<Handle>, Error> {
        let handle = self.lookup(variant, key);
        if let Some(h) = handle {
            self.end(h)?;
        }
        Ok(handle)
    }
    pub fn end(&mut self, h: Handle) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        let e = self.entry_mut(h)?;
        e.lookup = false;
        e.end_requested = true;
        if let Some(a) = e.actor.as_mut() {
            a.request_end()?;
        }
        Ok(())
    }
    pub fn snapshot(&self, h: Handle) -> Option<Snapshot> {
        self.entry(h).ok()?.actor.as_ref().map(Actor::snapshot)
    }
    /// Resource callbacks resume this same actor before the next source future
    /// is drained. Only the retained resource layer uses this mutable access.
    pub(crate) fn actor_mut(&mut self, h: Handle) -> Result<&mut Actor, Error> {
        self.entry_mut(h)?.actor.as_mut().ok_or(Error::State)
    }
    pub fn resolve_measurement(&mut self, h: Handle, b: countup::Bounds) -> Result<(), Error> {
        self.entry_mut(h)?
            .actor
            .as_mut()
            .ok_or(Error::State)?
            .resolve_measurement(b)
    }
    pub fn skip(&mut self, h: Handle) -> Result<(), Error> {
        self.entry_mut(h)?
            .actor
            .as_mut()
            .ok_or(Error::State)?
            .skip()
    }
    /// Caller traverses registration components in the actual scene order;
    /// this API does not move every actor into an invented global timer pass.
    pub fn begin_registration_update(
        &mut self,
        variant: TextVariant,
        dt: f64,
    ) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        if self.registration.is_some() || self.owner.is_some() {
            return Err(Error::Updating);
        }
        let cursor = Cursor::new(bank(variant), dt).map_err(|_| Error::Input)?;
        self.registration = Some(RegistrationUpdate {
            cursor,
            pending: None,
        });
        Ok(())
    }
    pub fn next_registration_event(&mut self) -> Result<Option<OwnerEvent>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.next_registration_inner();
        if result.is_err() {
            self.fault = true;
        }
        result
    }
    fn next_registration_inner(&mut self) -> Result<Option<OwnerEvent>, Error> {
        loop {
            let Some(mut u) = self.registration.take() else {
                return Ok(None);
            };
            if let Some(h) = u.pending {
                let event = if let Ok(e) = self.entry_mut(h) {
                    e.actor
                        .as_mut()
                        .map(Actor::next_update)
                        .transpose()?
                        .flatten()
                } else {
                    None
                };
                if let Some(event) = event {
                    self.registration = Some(u);
                    return Ok(Some(OwnerEvent::Actor { handle: h, event }));
                }
                u.pending = None;
            }
            let Some(t) = self.timers.next_expired(&mut u.cursor) else {
                return Ok(None);
            };
            let (h, kind) = from_tag(t);
            // A native generation is only a stale-callback guard, not a claim
            // that the source symbol pool replaces object identities on reuse.
            if self.entry(h).is_err() {
                self.registration = Some(u);
                continue;
            }
            if kind == 0 {
                let e = self.entry_mut(h)?;
                if e.actor.is_some() {
                    return Err(Error::State);
                }
                let mut actor = Actor::new(e.variant, e.input)?;
                if e.end_requested {
                    actor.request_end()?;
                }
                let override_duration = e.variant.binding().completion_override;
                self.birth = self.birth.checked_add(1).ok_or(Error::Capacity)?;
                let birth = self.birth;
                let e = self.entry_mut(h)?;
                let variant = e.variant;
                e.birth = Some(birth);
                e.actor = Some(actor);
                if let Some(seconds) = override_duration {
                    self.timers
                        .schedule(bank(variant), seconds, tag(h, 1))
                        .map_err(|_| Error::Capacity)?;
                }
                self.registration = Some(u);
                return Ok(Some(OwnerEvent::Created { handle: h, birth }));
            } else {
                self.entry_mut(h)?
                    .actor
                    .as_mut()
                    .ok_or(Error::State)?
                    .completion_override_fired()?;
                u.pending = Some(h);
                self.registration = Some(u);
            }
        }
    }
    /// Appended-child creation order, independent of start-request order or slot.
    pub fn next_created_after(&self, birth: u64) -> Option<(Handle, u64)> {
        self.entries
            .iter()
            .flatten()
            .filter_map(|e| e.birth.filter(|b| *b > birth).map(|b| (e.handle, b)))
            .min_by_key(|v| v.1)
    }
    pub fn begin_owner_update(&mut self, h: Handle, dt: f64) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        if self.owner.is_some() || self.registration.is_some() {
            return Err(Error::Updating);
        }
        self.entry_mut(h)?
            .actor
            .as_mut()
            .ok_or(Error::State)?
            .begin_update(dt)?;
        self.owner = Some(h);
        Ok(())
    }
    pub fn next_owner_event(&mut self) -> Result<Option<OwnerEvent>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.next_owner_inner();
        if result
            .as_ref()
            .is_err_and(|e| *e != Error::MissingMeasurement)
        {
            self.fault = true;
        }
        result
    }
    fn next_owner_inner(&mut self) -> Result<Option<OwnerEvent>, Error> {
        let Some(h) = self.owner else { return Ok(None) };
        let actor = self.entry_mut(h)?.actor.as_mut().ok_or(Error::State)?;
        if let Some(event) = actor.next_update()? {
            return Ok(Some(OwnerEvent::Actor { handle: h, event }));
        }
        let removed = actor.snapshot().removed;
        self.owner = None;
        if removed {
            self.entries[usize::from(h.slot)] = None;
        }
        Ok(None)
    }
    pub fn pending_timers(&self) -> usize {
        self.timers.live()
    }
    pub fn occupied(&self) -> usize {
        self.entries.iter().flatten().count()
    }
}
/// Actual original gd callback flags; these names are publications to route,
/// not synthesized audio or a second award. Idle has no game publication.
pub fn publication(v: TextVariant, event: countup::Event) -> Option<&'static str> {
    use TextVariant::*;
    if matches!(v, IdleNormal | IdleTurbo | IdleSuper) {
        return None;
    }
    match event {
        countup::Event::Show { .. } => Some("winlineShow"),
        countup::Event::MultiplierStart { .. }
            if matches!(v, TrainNormal | MultiplierNormal | MultiplierTurbo) =>
        {
            Some("winlineMultiplier")
        }
        countup::Event::Result { .. }
            if matches!(v, TrainNormal | MultiplierNormal | MultiplierTurbo) =>
        {
            Some("winlineMultipliedResult")
        }
        _ => None,
    }
}

//! Shared original G_ instance lookup, override timers and material snapshots.
//! Native material ranks preserve relative insertion order of uniquely created
//! materials; they are not alleged Haxe UID numbers or server event identities.
use super::{
    ActorView, Core, Error as ActorError, Event as ActorEvent, Runner, State,
    storage::{Dense, ReadMap, Shared, Storage, WriteMap},
};
use crate::{
    presentation_timers::{Cursor, TimerPool},
    win_key::Key,
    win_presentation::LineVariant,
};
use core::mem::MaybeUninit;
const MATERIALS: usize = 60;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    slot: u8,
    generation: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    depth: usize,
    id: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Material {
    pub handle: Handle,
    pub path: u8,
    pub segment: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The actual per-path AreaWin publication, before its four mesh creations.
    Area {
        handle: Handle,
        path: u8,
    },
    Actor {
        handle: Handle,
        event: ActorEvent,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Updating,
    Duplicate,
    Actor(ActorError),
}
#[derive(Clone, Copy)]
struct Entry<const B: usize> {
    handle: Handle,
    key: Key<B>,
    variant: LineVariant,
    created: bool,
    creating: bool,
    mapped: bool,
    active: bool,
    timer: bool,
    creation_rank: u64,
    construction_duration: Option<f64>,
    members: u64,
    attached: u64,
    ranks: [u64; MATERIALS],
}
struct Slot<const B: usize> {
    entry: Option<Entry<B>>,
    generation: u32,
    actor: MaybeUninit<Core>,
    materials: [u16; MATERIALS],
}
#[derive(Clone, Copy)]
enum Command {
    Start {
        handle: Handle,
        old: Option<Handle>,
        stage: u8,
        path: u8,
    },
    End(Handle),
}
#[derive(Clone, Copy)]
struct Snapshot {
    handle: Handle,
    remaining: u64,
}
struct Update<const N: usize> {
    variant: LineVariant,
    delta: f64,
    timer_cursor: Cursor,
    timer: Option<Handle>,
    captured: bool,
    snapshot: [Option<Snapshot>; N],
    material: Option<Material>,
}
pub struct View<'a, const B: usize, P: Storage> {
    pub actor: ActorView<'a, ReadMap<'a, P>>,
    pub key: &'a Key<B>,
    pub variant: LineVariant,
    pub state: State,
    pub mapped: bool,
    pub active: bool,
    pub creating: bool,
    pub members: u64,
    pub attached: u64,
    pub creation_rank: u64,
    pub run_duration: Option<f64>,
}
/// N bounds retained instances, T shared override timers, C nested calls and B
/// semantic-key bytes. No capacity failure evicts an existing visual/future.
/// Initialize in renderer-owned PSRAM. Callers drive registrations in the actual
/// scene component order and drain nested commands before returning callbacks.
/// Dense compatibility policy and explicitly sized shared-material policy.
pub type Owners<const N: usize, const T: usize, const C: usize, const B: usize> =
    OwnerStore<N, T, C, B, Dense<N>>;
pub type SharedOwners<
    const N: usize,
    const T: usize,
    const C: usize,
    const B: usize,
    const M: usize,
> = OwnerStore<N, T, C, B, Shared<M>>;
pub struct OwnerStore<const N: usize, const T: usize, const C: usize, const B: usize, P: Storage> {
    materials: P,
    slots: [Slot<B>; N],
    timers: TimerPool<T>,
    commands: [Option<Command>; C],
    command_ids: [u64; C],
    next_command_id: u64,
    command_len: usize,
    update: Option<Update<N>>,
    next_rank: u64,
    next_instance_rank: u64,
    enabled: [bool; 7],
    fault: bool,
}
fn bank(v: LineVariant) -> u8 {
    use LineVariant::*;
    match v {
        Normal => 0,
        SuperTurbo => 1,
        TurboResult => 2,
        TurboTrain => 3,
        NormalMultiplier => 4,
        TurboMultiplier => 5,
        ManualIdle => 6,
    }
}
fn tag(h: Handle) -> u32 {
    (h.generation << 8) | u32::from(h.slot)
}
fn untag(t: u32) -> Handle {
    Handle {
        slot: t as u8,
        generation: t >> 8,
    }
}
impl<const N: usize, const T: usize, const C: usize, const B: usize, P: Storage>
    OwnerStore<N, T, C, B, P>
{
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0 || N > 256 || T < N || T > u16::MAX as usize || C == 0 || B == 0 {
            return Err(Error::Input);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            P::initialize(&mut *core::ptr::addr_of_mut!((*p).materials).cast::<MaybeUninit<P>>())
                .map_err(|_| Error::Input)?;
            for i in 0..N {
                let slot = core::ptr::addr_of_mut!((*p).slots).cast::<Slot<B>>().add(i);
                core::ptr::addr_of_mut!((*slot).entry).write(None);
                core::ptr::addr_of_mut!((*slot).generation).write(0);
                core::ptr::addr_of_mut!((*slot).materials).write([u16::MAX; MATERIALS]);
            }
            TimerPool::initialize(
                &mut *core::ptr::addr_of_mut!((*p).timers).cast::<MaybeUninit<TimerPool<T>>>(),
            );
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).commands)
                    .cast::<Option<Command>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).command_ids)
                    .cast::<u64>()
                    .add(i)
                    .write(0);
            }
            core::ptr::addr_of_mut!((*p).next_command_id).write(0);
            core::ptr::addr_of_mut!((*p).command_len).write(0);
            core::ptr::addr_of_mut!((*p).update).write(None);
            core::ptr::addr_of_mut!((*p).next_rank).write(0);
            core::ptr::addr_of_mut!((*p).next_instance_rank).write(0);
            core::ptr::addr_of_mut!((*p).enabled).write([false; 7]);
            core::ptr::addr_of_mut!((*p).fault).write(false);
            Ok(&mut *p)
        }
    }
    pub fn usable(&self) -> bool {
        !self.fault
    }
    fn slot(&self, h: Handle) -> Result<&Slot<B>, Error> {
        self.slots
            .get(h.slot as usize)
            .filter(|s| s.entry.is_some_and(|e| e.handle == h))
            .ok_or(Error::State)
    }
    fn slot_mut(&mut self, h: Handle) -> Result<&mut Slot<B>, Error> {
        self.slots
            .get_mut(h.slot as usize)
            .filter(|s| s.entry.is_some_and(|e| e.handle == h))
            .ok_or(Error::State)
    }
    fn actor(&self, h: Handle) -> Result<ActorView<'_, ReadMap<'_, P>>, Error> {
        let slot = self.slot(h)?;
        Ok(ActorView {
            core: unsafe { slot.actor.assume_init_ref() },
            shaders: ReadMap {
                pool: &self.materials,
                ids: &slot.materials,
            },
        })
    }
    fn actor_mut(&mut self, h: Handle) -> Result<Runner<'_, WriteMap<'_, P>>, Error> {
        self.slot(h)?;
        let slot = &mut self.slots[h.slot as usize];
        Ok(Runner {
            core: unsafe { slot.actor.assume_init_mut() },
            shaders: WriteMap {
                pool: &mut self.materials,
                ids: &slot.materials,
            },
        })
    }
    fn entry(&self, h: Handle) -> Result<&Entry<B>, Error> {
        self.slot(h)?.entry.as_ref().ok_or(Error::State)
    }
    fn entry_mut(&mut self, h: Handle) -> Result<&mut Entry<B>, Error> {
        self.slot_mut(h)?.entry.as_mut().ok_or(Error::State)
    }
    pub fn view(&self, h: Handle) -> Option<View<'_, B, P>> {
        let e = self.entry(h).ok()?;
        if !e.created {
            return None;
        }
        let actor = self.actor(h).ok()?;
        let mut state = actor.state();
        state.attached = e.attached != 0;
        let run_duration = if e.creating {
            e.construction_duration
        } else {
            actor.run_duration()
        };
        Some(View {
            actor,
            key: &e.key,
            variant: e.variant,
            state,
            mapped: e.mapped,
            active: e.active,
            creating: e.creating,
            members: e.members,
            attached: e.attached,
            creation_rank: e.creation_rank,
            run_duration,
        })
    }
    pub fn lookup(&self, variant: LineVariant, key: &Key<B>) -> Option<Handle> {
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .find(|e| e.mapped && e.variant == variant && &e.key == key)
            .map(|e| e.handle)
    }
    pub fn retained(&self) -> usize {
        self.slots.iter().filter(|s| s.entry.is_some()).count()
    }
    /// Actual retained material leases, including detached/replaced tails.
    pub fn material_leases(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.entry.is_some())
            .map(|s| s.materials.iter().filter(|&&id| id != u16::MAX).count())
            .sum()
    }
    pub fn material_capacity(&self) -> usize {
        P::CAPACITY
    }
    pub fn scheduled(&self) -> usize {
        self.timers.live()
    }
    pub fn location(&self) -> Option<Material> {
        self.update.as_ref().and_then(|u| u.material)
    }
    /// Reserve storage before changing an old mapping. Full source construction
    /// resumes through next_command_event, including real AreaWin callbacks.
    pub fn start(
        &mut self,
        variant: LineVariant,
        key: &Key<B>,
        mask: u32,
        count: u8,
        rows: [[u8; 5]; 15],
    ) -> Result<Handle, Error> {
        if self.fault {
            return Err(Error::State);
        }
        if self.command_len == C {
            return Err(Error::Capacity);
        }
        self.next_command_id.checked_add(1).ok_or(Error::Capacity)?;
        let slot = self
            .slots
            .iter()
            .position(|s| s.entry.is_none())
            .ok_or(Error::Capacity)?;
        let generation = self.slots[slot]
            .generation
            .checked_add(1)
            .filter(|&g| g < 1 << 24)
            .ok_or(Error::Capacity)?;
        let actor = Core::initialize(&mut self.slots[slot].actor, variant, mask, count, rows)
            .map_err(Error::Actor)?;
        let paths = actor.paths;
        let added = paths.count_ones() as u64 * 4;
        let pending = self
            .slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .filter(|e| e.creating)
            .try_fold(0u64, |sum, e| {
                let total = self.actor(e.handle).ok()?.paths().count_ones() as u64 * 4;
                sum.checked_add(total - e.ranks.iter().filter(|&&r| r != 0).count() as u64)
            })
            .ok_or(Error::Capacity)?;
        self.next_rank
            .checked_add(pending)
            .and_then(|v| v.checked_add(added))
            .ok_or(Error::Capacity)?;
        self.next_instance_rank
            .checked_add(
                self.slots
                    .iter()
                    .filter(|s| s.entry.is_some_and(|e| !e.created))
                    .count() as u64,
            )
            .and_then(|v| v.checked_add(1))
            .ok_or(Error::Capacity)?;
        let ids = self
            .materials
            .reserve(slot, paths)
            .map_err(|_| Error::Capacity)?;
        let result = Runner {
            core: unsafe { self.slots[slot].actor.assume_init_mut() },
            shaders: WriteMap {
                pool: &mut self.materials,
                ids: &ids,
            },
        }
        .seed();
        if let Err(e) = result {
            self.materials.release(&ids);
            return Err(Error::Actor(e));
        }
        let old = self.lookup(variant, key);
        if let Some(old) = old {
            if let Err(e) = self.actor_mut(old)?.remove_when_shown() {
                self.materials.release(&ids);
                return Err(Error::Actor(e));
            }
            self.entry_mut(old)?.mapped = false;
        }
        self.slots[slot].materials = ids;
        let handle = Handle {
            slot: slot as u8,
            generation,
        };
        self.slots[slot].generation = generation;
        self.slots[slot].entry = Some(Entry {
            handle,
            key: *key,
            variant,
            created: false,
            creating: true,
            mapped: false,
            active: false,
            timer: false,
            creation_rank: 0,
            construction_duration: None,
            members: 0,
            attached: 0,
            ranks: [0; MATERIALS],
        });
        self.next_command_id += 1;
        self.command_ids[self.command_len] = self.next_command_id;
        self.commands[self.command_len] = Some(Command::Start {
            handle,
            old,
            stage: 0,
            path: 0,
        });
        self.command_len += 1;
        Ok(handle)
    }
    pub fn end_key(&mut self, variant: LineVariant, key: &Key<B>) -> Result<Option<Handle>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let Some(h) = self.lookup(variant, key) else {
            return Ok(None);
        };
        if self.command_len == C {
            return Err(Error::Capacity);
        }
        self.next_command_id.checked_add(1).ok_or(Error::Capacity)?;
        self.actor_mut(h)?.request_end().map_err(Error::Actor)?;
        self.next_command_id += 1;
        self.command_ids[self.command_len] = self.next_command_id;
        self.commands[self.command_len] = Some(Command::End(h));
        self.command_len += 1;
        Ok(Some(h))
    }
    /// Clear detaches only currently mapped lines, but drops ALL registration
    /// material membership. Replaced, unmapped tails can remain attached.
    /// Source override timers and activePresentations are not cleared here.
    pub fn clear(&mut self, variant: LineVariant) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        for s in &mut self.slots {
            if let Some(e) = s.entry.as_mut().filter(|e| e.variant == variant) {
                if e.mapped {
                    unsafe { s.actor.assume_init_mut() }.state.attached = false;
                    e.attached = 0
                }
                e.mapped = false;
                e.members = 0;
            }
        }
        self.enabled[bank(variant) as usize] = false;
        Ok(())
    }
    fn cleanup(&mut self, h: Handle) -> Result<(), Error> {
        let (variant, key) = {
            let e = self.entry_mut(h)?;
            e.active = false;
            e.members = 0;
            e.attached = 0;
            (e.variant, e.key)
        };
        // The delete is INSIDE the original per-line loop. With no
        // geometry, completeTrigger fires but the lookup remains mapped.
        // Otherwise deletion also removes a replacement at the same key.
        if self.actor(h)?.paths() != 0 {
            for s in &mut self.slots {
                if let Some(e) = s
                    .entry
                    .as_mut()
                    .filter(|e| e.variant == variant && e.key == key)
                {
                    e.mapped = false
                }
            }
        }
        Ok(())
    }
    fn advance(&mut self, h: Handle, command: bool) -> Result<Option<Event>, Error> {
        let mut actor = self.actor_mut(h)?;
        let event = if command {
            actor.next_command_event()
        } else {
            actor.next_event()
        }
        .map_err(Error::Actor)?;
        let cleanups = actor.take_cleanups();
        for _ in 0..cleanups {
            self.cleanup(h)?
        }
        Ok(event.map(|event| Event::Actor { handle: h, event }))
    }
    fn pop(&mut self) {
        self.command_len -= 1;
        self.commands[self.command_len] = None
    }
    fn command_inner(&mut self, scope: Option<Call>) -> Result<Option<Event>, Error> {
        loop {
            if scope.is_some_and(|c| {
                self.command_len < c.depth || self.command_ids[c.depth - 1] != c.id
            }) {
                return Ok(None);
            }
            if self.command_len == 0 {
                return Ok(None);
            }
            let i = self.command_len - 1;
            match self.commands[i].ok_or(Error::State)? {
                Command::End(h) => {
                    if let Some(event) = self.advance(h, true)? {
                        return Ok(Some(event));
                    }
                    self.pop();
                }
                Command::Start {
                    handle: h,
                    old,
                    mut stage,
                    mut path,
                } => {
                    if stage == 0 {
                        if let Some(old) = old {
                            if let Some(event) = self.advance(old, true)? {
                                return Ok(Some(event));
                            }
                        }
                        stage = 1;
                    } else if stage == 1 {
                        let e = self.entry(h)?;
                        if self.lookup(e.variant, &e.key).is_some() {
                            return Err(Error::Duplicate);
                        }
                        self.next_instance_rank = self
                            .next_instance_rank
                            .checked_add(1)
                            .ok_or(Error::Capacity)?;
                        let rank = self.next_instance_rank;
                        let e = self.entry_mut(h)?;
                        e.created = true;
                        e.mapped = true;
                        e.active = true;
                        e.creation_rank = rank;
                        stage = 2;
                    } else if stage == 2 {
                        while path < 15 && self.actor(h)?.paths() & (1 << path) == 0 {
                            path += 1
                        }
                        if path < 15 {
                            self.commands[i] = Some(Command::Start {
                                handle: h,
                                old,
                                stage: 3,
                                path,
                            });
                            return Ok(Some(Event::Area { handle: h, path }));
                        }
                        stage = 4;
                    } else if stage == 3 {
                        let mut rank = self.next_rank;
                        let e = self.entry_mut(h)?;
                        for segment in 0..4 {
                            let material = path as usize * 4 + segment;
                            rank = rank.checked_add(1).ok_or(Error::Capacity)?;
                            e.ranks[material] = rank;
                            e.members |= 1 << material;
                            e.attached |= 1 << material;
                        }
                        let variant = e.variant;
                        let config = variant.config();
                        e.construction_duration = Some(
                            (0..4)
                                .map(|s| {
                                    config.reveal_seconds + s as f64 * config.start_column_delay
                                })
                                .fold(0., f64::max),
                        );
                        self.next_rank = rank;
                        self.enabled[bank(variant) as usize] = true;
                        path += 1;
                        stage = 2;
                    } else if stage == 4 {
                        let variant = self.entry(h)?.variant;
                        if let Some(seconds) = variant.config().completion_override {
                            self.timers
                                .schedule(bank(variant), seconds, tag(h))
                                .map_err(|_| Error::Capacity)?;
                            self.entry_mut(h)?.timer = true;
                        }
                        self.entry_mut(h)?.creating = false;
                        stage = 5;
                    } else {
                        if let Some(event) = self.advance(h, false)? {
                            return Ok(Some(event));
                        }
                        self.entry_mut(h)?.creating = false;
                        self.pop();
                        continue;
                    }
                    self.commands[i] = Some(Command::Start {
                        handle: h,
                        old,
                        stage,
                        path,
                    });
                }
            }
        }
    }
    /// Scope of the most recently admitted source call. Capture immediately
    /// after start/end_key succeeds. A nested drain stops at THIS call's return
    /// and never resumes the suspended parent constructor or end preparation.
    pub fn current_call(&self) -> Option<Call> {
        (self.command_len != 0).then(|| Call {
            depth: self.command_len,
            id: self.command_ids[self.command_len - 1],
        })
    }
    pub fn next_call_event(&mut self, scope: Call) -> Result<Option<Event>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.command_inner(Some(scope));
        if result.is_err() {
            self.fault = true
        }
        result
    }
    /// Top-level drain of all pending calls. Within a callback use
    /// current_call/next_call_event so the parent operation remains suspended.
    pub fn next_command_event(&mut self) -> Result<Option<Event>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.command_inner(None);
        if result.is_err() {
            self.fault = true
        }
        result
    }
    pub fn begin_update(&mut self, variant: LineVariant, delta: f64) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        if self.update.is_some() || self.command_len != 0 {
            return Err(Error::Updating);
        }
        let timer_cursor = Cursor::new(bank(variant), delta).map_err(|_| Error::Input)?;
        self.update = Some(Update {
            variant,
            delta,
            timer_cursor,
            timer: None,
            captured: false,
            snapshot: [None; N],
            material: None,
        });
        Ok(())
    }
    fn update_inner(
        &mut self,
        observer: &mut impl FnMut(Material, u64),
    ) -> Result<Option<Event>, Error> {
        loop {
            if let Some(event) = self.command_inner(None)? {
                return Ok(Some(event));
            }
            let Some(mut u) = self.update.take() else {
                return Ok(None);
            };
            if let Some(h) = u.timer {
                let event = self.advance(h, false)?;
                if let Some(event) = event {
                    self.update = Some(u);
                    return Ok(Some(event));
                }
                self.entry_mut(h)?.timer = false;
                u.timer = None;
            }
            if !u.captured {
                if let Some(t) = self.timers.next_expired(&mut u.timer_cursor) {
                    let h = untag(t);
                    self.actor_mut(h)?.override_fired().map_err(Error::Actor)?;
                    u.timer = Some(h);
                    self.update = Some(u);
                    continue;
                }
                if self.enabled[bank(u.variant) as usize] {
                    for (i, s) in self.slots.iter().enumerate() {
                        if let Some(e) = s
                            .entry
                            .as_ref()
                            .filter(|e| e.variant == u.variant && e.members != 0)
                        {
                            u.snapshot[i] = Some(Snapshot {
                                handle: e.handle,
                                remaining: e.members,
                            });
                        }
                    }
                }
                u.captured = true;
            }
            if let Some(m) = u.material {
                let event = self.advance(m.handle, false)?;
                if let Some(event) = event {
                    self.update = Some(u);
                    return Ok(Some(event));
                }
                u.material = None;
            }
            let mut next: Option<(u64, usize, usize)> = None;
            for (slot, snapshot) in u.snapshot.iter().enumerate() {
                if let Some(s) = snapshot {
                    let e = self.entry(s.handle)?;
                    for material in 0..MATERIALS {
                        if s.remaining & (1 << material) != 0
                            && next.is_none_or(|v| e.ranks[material] < v.0)
                        {
                            next = Some((e.ranks[material], slot, material))
                        }
                    }
                }
            }
            let Some((_, slot, index)) = next else {
                return Ok(None);
            };
            let s = u.snapshot[slot].as_mut().ok_or(Error::State)?;
            s.remaining &= !(1 << index);
            let m = Material {
                handle: s.handle,
                path: (index / 4) as u8,
                segment: (index % 4) as u8,
            };
            observer(m, self.entry(m.handle)?.ranks[index]);
            self.actor_mut(m.handle)?
                .begin_material_update(m.path as usize, m.segment as usize, u.delta)
                .map_err(Error::Actor)?;
            u.material = Some(m);
            self.update = Some(u);
        }
    }
    pub fn next_event(&mut self) -> Result<Option<Event>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        self.next_event_with_materials(|_, _| {})
    }
    /// Read-only instrumentation of the actual shader-update entry order.
    /// The observer cannot reenter/mutate the owner or advance another clock.
    pub fn next_event_with_materials(
        &mut self,
        mut observer: impl FnMut(Material, u64),
    ) -> Result<Option<Event>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.update_inner(&mut observer);
        if result.is_err() {
            self.fault = true
        }
        result
    }
    fn referenced(&self, h: Handle) -> bool {
        self.commands[..self.command_len]
            .iter()
            .flatten()
            .any(|c| match c {
                Command::End(x) => *x == h,
                Command::Start { handle, old, .. } => *handle == h || *old == Some(h),
            })
            || self.update.as_ref().is_some_and(|u| {
                u.timer == Some(h)
                    || u.material.is_some_and(|m| m.handle == h)
                    || u.snapshot.iter().flatten().any(|s| s.handle == h)
            })
    }
    fn releasable(&self, h: Handle) -> bool {
        self.entry(h).is_ok_and(|e| {
            !e.creating
                && !e.mapped
                && !e.active
                && !e.timer
                && e.members == 0
                && e.attached == 0
                && !self.referenced(h)
        })
    }
    /// Explicit resource teardown after all real source references are gone.
    /// The containing renderer can inspect its final pose/key before release.
    pub fn next_releasable(&self) -> Option<Handle> {
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .map(|e| e.handle)
            .find(|&h| self.releasable(h))
    }
    pub fn release(&mut self, h: Handle) -> Result<(), Error> {
        if self.fault || !self.releasable(h) {
            return Err(Error::State);
        }
        self.materials
            .release(&self.slots[h.slot as usize].materials);
        self.slot_mut(h)?.entry = None;
        Ok(())
    }
    pub fn next_active_after(&self, rank: u64) -> Option<(Handle, u64)> {
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .filter(|e| e.active && e.creation_rank > rank)
            .map(|e| (e.handle, e.creation_rank))
            .min_by_key(|v| v.1)
    }
    /// Literal Kc.get_maxDuration: mapped instances' runDuration + delay0,
    /// with the configured override as a floor. It is not an elapsed wall age.
    pub fn max_duration(&self, variant: LineVariant) -> f64 {
        let initial = variant.config().completion_override.unwrap_or(0.);
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .filter(|e| e.mapped && e.variant == variant)
            .fold(initial, |m, e| {
                let d = if e.creating {
                    e.construction_duration
                } else {
                    self.actor(e.handle).ok().and_then(|a| a.run_duration())
                };
                m.max(d.unwrap_or(0.))
            })
    }
    pub fn material_rank(&self, m: Material) -> Option<u64> {
        if m.path >= 15 || m.segment >= 4 {
            return None;
        }
        let r = self.entry(m.handle).ok()?.ranks[m.path as usize * 4 + m.segment as usize];
        (r != 0).then_some(r)
    }
    pub fn next_member_after(&self, variant: LineVariant, rank: u64) -> Option<(Material, u64)> {
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .filter(|e| e.variant == variant)
            .flat_map(|e| {
                (0..MATERIALS).filter_map(move |m| {
                    (e.members & (1 << m) != 0 && e.ranks[m] > rank).then_some((
                        Material {
                            handle: e.handle,
                            path: (m / 4) as u8,
                            segment: (m % 4) as u8,
                        },
                        e.ranks[m],
                    ))
                })
            })
            .min_by_key(|v| v.1)
    }
    /// Actual attached owner order, including unmapped tails surviving clear.
    /// Rendering reads immutable poses; it never advances a timer or shader.
    pub fn next_attached_after(&self, rank: u64) -> Option<(Material, u64)> {
        self.slots
            .iter()
            .filter_map(|s| s.entry.as_ref())
            .flat_map(|e| {
                (0..MATERIALS).filter_map(move |m| {
                    (e.attached & (1 << m) != 0 && e.ranks[m] > rank).then_some((
                        Material {
                            handle: e.handle,
                            path: (m / 4) as u8,
                            segment: (m % 4) as u8,
                        },
                        e.ranks[m],
                    ))
                })
            })
            .min_by_key(|v| v.1)
    }
}

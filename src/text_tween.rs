//! Authored countup and symbol scale/color vectors and completion futures.
//! Mirrors the original Nt queues, including full-delta scheduled activation,
//! axis cancellation and shifted-entry skips. No draw, game or payment clock.
use crate::win_sequence::TextVariant;
const CAP: usize = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Scale,
    Color,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    Linear,
    OutQuad,
    InQuad,
    OutExpo,
    PulseInOutQuad,
}
impl Curve {
    fn value(self, p: f64) -> f64 {
        match self {
            Self::Linear => p,
            Self::OutQuad => -p * (p - 2.),
            Self::InQuad => p * p,
            Self::OutExpo => {
                if p == 1. {
                    1.
                } else {
                    1. - libm::exp(-6.931471805599453 * p)
                }
            }
            Self::PulseInOutQuad => {
                let mut p = 2. * if p < 0.5 { p } else { 1. - p };
                if p < 0.5 {
                    2. * p * p
                } else {
                    p -= 1.;
                    p * p * -2. + 1.
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    pub channel: Channel,
    pub to: [Option<f64>; 4],
    pub from: Option<[Option<f64>; 4]>,
    pub delay: f64,
    pub duration: f64,
    pub curve: Curve,
}
impl Tween {
    const EMPTY: Self = Self {
        channel: Channel::Scale,
        to: [None; 4],
        from: None,
        delay: 0.,
        duration: 0.,
        curve: Curve::Linear,
    };
    fn valid(self) -> bool {
        self.delay.is_finite()
            && self.delay >= 0.
            && self.duration.is_finite()
            && self.duration >= 0.
            && self.to.iter().any(Option::is_some)
            && self.to.iter().flatten().all(|v| v.is_finite())
            && self.from.is_none_or(|f| {
                f.iter().flatten().all(|v| v.is_finite())
                    && (0..4).all(|i| self.to[i].is_none() || f[i].is_some())
            })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    Sequence,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    pub group: u32,
    pub success: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub scale: [f64; 4],
    pub color: [f64; 4],
}
#[derive(Clone, Copy)]
struct Entry {
    spec: Tween,
    from: [f64; 4],
    time: f64,
    group: u32,
}
impl Entry {
    const EMPTY: Self = Self {
        spec: Tween::EMPTY,
        from: [0.; 4],
        time: 0.,
        group: 0,
    };
}
#[derive(Clone, Copy)]
struct Queue {
    entries: [Entry; CAP],
    len: usize,
}
impl Queue {
    const NEW: Self = Self {
        entries: [Entry::EMPTY; CAP],
        len: 0,
    };
    fn push(&mut self, e: Entry) {
        self.entries[self.len] = e;
        self.len += 1;
    }
    fn remove(&mut self, i: usize) -> Entry {
        let e = self.entries[i];
        self.entries.copy_within(i + 1..self.len, i);
        self.len -= 1;
        e
    }
}
struct Results {
    entries: [Completion; 8],
    len: usize,
}
impl Results {
    fn new() -> Self {
        Self {
            entries: [Completion {
                group: 0,
                success: false,
            }; 8],
            len: 0,
        }
    }
    fn push(&mut self, group: u32, success: bool) {
        self.entries[self.len] = Completion { group, success };
        self.len += 1;
    }
}
struct Vector {
    values: [f64; 4],
    active: Queue,
    scheduled: Queue,
}
impl Vector {
    const NEW: Self = Self {
        values: [1.; 4],
        active: Queue::NEW,
        scheduled: Queue::NEW,
    };
    fn prepare(&mut self, mut e: Entry, results: &mut Results) -> Entry {
        e.from = core::array::from_fn(|i| e.spec.from.and_then(|f| f[i]).unwrap_or(self.values[i]));
        let mut i = 0;
        while i < self.active.len {
            let old = &mut self.active.entries[i];
            for axis in 0..4 {
                if e.spec.to[axis].is_some() {
                    old.spec.to[axis] = None;
                }
            }
            if old.spec.to.iter().all(Option::is_none) {
                let old = self.active.remove(i);
                results.push(old.group, false);
            } else {
                i += 1;
            }
        }
        e.time = 0.;
        e
    }
    fn enqueue(&mut self, e: Entry, results: &mut Results) {
        if e.spec.delay > 0. {
            self.scheduled.push(e)
        } else {
            let e = self.prepare(e, results);
            self.active.push(e)
        }
    }
    fn cancel(&mut self, finish: bool, results: &mut Results) {
        for queue in [&mut self.active, &mut self.scheduled] {
            if finish {
                for e in &mut queue.entries[..queue.len] {
                    e.time = e.spec.duration + e.spec.delay + 1.;
                }
            } else {
                while queue.len > 0 {
                    let e = queue.remove(0);
                    results.push(e.group, false)
                }
            }
        }
    }
    fn update(&mut self, dt: f64, results: &mut Results) {
        let mut i = 0;
        while i < self.scheduled.len {
            let at = i;
            i += 1;
            self.scheduled.entries[at].spec.delay -= dt;
            if self.scheduled.entries[at].spec.delay <= 0. {
                let mut e = self.scheduled.remove(at);
                e.spec.delay = 0.;
                let e = self.prepare(e, results);
                self.active.push(e);
            }
        }
        let mut i = 0;
        while i < self.active.len {
            let at = i;
            i += 1;
            let e = &mut self.active.entries[at];
            e.time += dt;
            let mut p = if e.time > 0. {
                e.time / e.spec.duration
            } else {
                0.
            };
            if p.is_nan() || e.spec.duration <= 0. {
                p = 1.;
            }
            let done = p >= 1.;
            if done {
                p = 1.;
            }
            let progress = e.spec.curve.value(p);
            for axis in 0..4 {
                if let Some(to) = e.spec.to[axis] {
                    self.values[axis] = e.from[axis] * (1. - progress) + to * progress;
                }
            }
            if done {
                let e = self.active.remove(at);
                results.push(e.group, true);
            }
        }
    }
}
#[derive(Clone, Copy)]
struct Group {
    id: u32,
    remaining: u8,
    success: bool,
    armed: bool,
    ready: Option<u64>,
}
/// Source z.update's scale/color branches. `animated` is Nt.update's return:
/// true if ANY active/scheduled vector existed at entry, including delays and
/// the final completing frame. Getters/setters run before object completions.
/// Implementations must preserve axis w during scale pulls, and keep cached
/// color unchanged when no material exists. No draw or game clock runs here.
pub trait Target {
    type Error;
    fn scale(&mut self, values: &mut [f64; 4], animated: bool) -> Result<(), Self::Error>;
    fn color(&mut self, values: &mut [f64; 4], animated: bool) -> Result<(), Self::Error>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundError<E> {
    Tween(Error),
    Target(E),
}
impl<E> From<Error> for BoundError<E> {
    fn from(e: Error) -> Self {
        Self::Tween(e)
    }
}
struct Unbound;
impl Target for Unbound {
    type Error = core::convert::Infallible;
    fn scale(&mut self, _: &mut [f64; 4], _: bool) -> Result<(), Self::Error> {
        Ok(())
    }
    fn color(&mut self, _: &mut [f64; 4], _: bool) -> Result<(), Self::Error> {
        Ok(())
    }
}
fn unbound_error(e: BoundError<core::convert::Infallible>) -> Error {
    match e {
        BoundError::Tween(e) => e,
        BoundError::Target(e) => match e {},
    }
}
pub struct Object {
    scale: Vector,
    color: Vector,
    groups: [Option<Group>; CAP],
    next_id: u32,
    next_ready: u64,
    events: [Option<Completion>; 8],
    event_count: usize,
}
impl Default for Object {
    fn default() -> Self {
        Self::new()
    }
}
impl Object {
    /// Initialize from the actual target's live vectors, rather than assuming
    /// white/unit values. Does not change the authored tween semantics.
    pub fn with_state(state: State) -> Result<Self, Error> {
        let mut out = Self::new();
        out.sync_state(state)?;
        Ok(out)
    }
    /// External target writes preserve cached from-values of existing tweens.
    /// This writes the tween wrapper cache directly, not its underlying scene.
    /// Real bindings must use begin_bound/advance_bound; blindly syncing before
    /// every update would change delayed starts and inactive-material behavior.
    pub fn sync_state(&mut self, state: State) -> Result<(), Error> {
        if state
            .scale
            .iter()
            .chain(state.color.iter())
            .any(|v| !v.is_finite())
        {
            return Err(Error::Input);
        }
        self.scale.values = state.scale;
        self.color.values = state.color;
        Ok(())
    }
    pub const fn new() -> Self {
        Self {
            scale: Vector::NEW,
            color: Vector::NEW,
            groups: [None; CAP],
            next_id: 0,
            next_ready: 0,
            events: [None; 8],
            event_count: 0,
        }
    }
    pub fn state(&self) -> State {
        State {
            scale: self.scale.values,
            color: self.color.values,
        }
    }
    fn ready(&mut self, i: usize) -> Result<(), Error> {
        self.next_ready = self.next_ready.checked_add(1).ok_or(Error::Sequence)?;
        self.groups[i].as_mut().ok_or(Error::Sequence)?.ready = Some(self.next_ready);
        Ok(())
    }
    fn record(&mut self, r: Results) -> Result<(), Error> {
        for result in &r.entries[..r.len] {
            let i = self
                .groups
                .iter()
                .position(|g| g.is_some_and(|g| g.id == result.group))
                .ok_or(Error::Sequence)?;
            let g = self.groups[i].as_mut().unwrap();
            g.remaining = g.remaining.checked_sub(1).ok_or(Error::Sequence)?;
            g.success &= result.success;
            if g.remaining == 0 && g.armed {
                self.ready(i)?;
            }
        }
        Ok(())
    }
    fn vectors_bound<T: Target>(
        &mut self,
        dt: f64,
        target: &mut T,
    ) -> Result<(), BoundError<T::Error>> {
        let animated = self.scale.active.len + self.scale.scheduled.len > 0;
        let mut r = Results::new();
        self.scale.update(dt, &mut r);
        self.record(r)?;
        target
            .scale(&mut self.scale.values, animated)
            .map_err(BoundError::Target)?;
        let animated = self.color.active.len + self.color.scheduled.len > 0;
        let mut r = Results::new();
        self.color.update(dt, &mut r);
        self.record(r)?;
        target
            .color(&mut self.color.values, animated)
            .map_err(BoundError::Target)?;
        loop {
            let Some(i) = self
                .groups
                .iter()
                .enumerate()
                .filter_map(|(i, g)| g.and_then(|g| g.ready.map(|r| (i, r))))
                .min_by_key(|&(_, r)| r)
                .map(|(i, _)| i)
            else {
                break;
            };
            if self.event_count == self.events.len() {
                return Err(Error::Capacity.into());
            }
            let g = self.groups[i].take().unwrap();
            self.events[self.event_count] = Some(Completion {
                group: g.id,
                success: g.success,
            });
            self.event_count += 1;
        }
        Ok(())
    }
    /// Registers all vectors, performs original z.update(0), then arms the
    /// joined future's next updateComplete listener. A zero tween still waits.
    pub fn begin(&mut self, recipe: &[Tween]) -> Result<u32, Error> {
        self.begin_bound(recipe, &mut Unbound)
            .map_err(unbound_error)
    }
    /// Literal z.tween order: prepare/cancel/enqueue using existing cached
    /// vectors, eager z.update(0), then arm the new group's update listener.
    /// Do not pull live fields before enqueueing a new tween.
    pub fn begin_bound<T: Target>(
        &mut self,
        recipe: &[Tween],
        target: &mut T,
    ) -> Result<u32, BoundError<T::Error>> {
        let id = self.begin_unarmed_bound(recipe, target)?;
        self.arm_begin(id)?;
        Ok(id)
    }
    /// Native continuation boundary: drain old updateComplete callbacks after
    /// this eager update, THEN call arm_begin. Reentrant updates must not
    /// complete the new outer tween before its listener actually exists.
    pub fn begin_unarmed_bound<T: Target>(
        &mut self,
        recipe: &[Tween],
        target: &mut T,
    ) -> Result<u32, BoundError<T::Error>> {
        if recipe.len() > CAP || recipe.iter().any(|t| !t.valid()) {
            return Err(Error::Input.into());
        }
        for (channel, v) in [(Channel::Scale, &self.scale), (Channel::Color, &self.color)] {
            if v.active.len
                + v.scheduled.len
                + recipe.iter().filter(|t| t.channel == channel).count()
                > CAP
            {
                return Err(Error::Capacity.into());
            }
        }
        let slot = self
            .groups
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let id = self.next_id.checked_add(1).ok_or(Error::Sequence)?;
        self.next_id = id;
        self.groups[slot] = Some(Group {
            id,
            remaining: recipe.len() as u8,
            success: true,
            armed: false,
            ready: None,
        });
        for &spec in recipe {
            let mut r = Results::new();
            let v = match spec.channel {
                Channel::Scale => &mut self.scale,
                Channel::Color => &mut self.color,
            };
            v.enqueue(
                Entry {
                    spec,
                    from: [0.; 4],
                    time: 0.,
                    group: id,
                },
                &mut r,
            );
            self.record(r)?;
        }
        self.vectors_bound(0., target)?;
        Ok(id)
    }
    pub fn arm_begin(&mut self, id: u32) -> Result<(), Error> {
        let slot = self
            .groups
            .iter()
            .position(|g| g.is_some_and(|g| g.id == id))
            .ok_or(Error::Sequence)?;
        let g = self.groups[slot].as_mut().unwrap();
        if g.armed {
            return Err(Error::Sequence);
        }
        g.armed = true;
        if g.remaining == 0 {
            self.ready(slot)?;
        }
        Ok(())
    }
    pub fn advance(&mut self, delta: f64) -> Result<(), Error> {
        self.advance_bound(delta, &mut Unbound)
            .map_err(unbound_error)
    }
    /// Sync live scale/materials in original channel order. Delayed work still
    /// writes cached vectors; only an empty channel pulls underlying fields.
    /// A backend error may follow partial writes; discard/repair that frame.
    pub fn advance_bound<T: Target>(
        &mut self,
        delta: f64,
        target: &mut T,
    ) -> Result<(), BoundError<T::Error>> {
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Input.into());
        }
        self.vectors_bound(delta, target)
    }
    /// Literal zt.cancel for the supported scale/color channels. Finish marks
    /// times, including scheduled entries whose eventual setup resets time.
    /// Ordinary cancellation removes entries in active-then-scheduled order.
    /// Joined raw futures still wait for the next actual object update.
    pub fn cancel(&mut self, finish: bool) -> Result<(), Error> {
        let mut r = Results::new();
        self.scale.cancel(finish, &mut r);
        self.record(r)?;
        let mut r = Results::new();
        self.color.cancel(finish, &mut r);
        self.record(r)
    }
    /// Original z.resetTween: cancel first, then restore wrapper caches only.
    /// This does not write underlying transforms/materials or complete futures.
    pub fn reset(&mut self, home: State) -> Result<(), Error> {
        Self::with_state(home)?;
        self.cancel(false)?;
        self.sync_state(home)
    }
    pub fn next_completion(&mut self) -> Option<Completion> {
        if self.event_count == 0 {
            return None;
        }
        let event = self.events[0].take();
        self.events.copy_within(1..self.event_count, 0);
        self.event_count -= 1;
        self.events[self.event_count] = None;
        event
    }
    pub fn active(&self) -> bool {
        self.groups.iter().any(Option::is_some)
    }
    pub fn has_pending_completions(&self) -> bool {
        self.event_count != 0
    }
}
mod recipes;
fn index(v: TextVariant) -> usize {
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
pub fn start_recipe(v: TextVariant) -> &'static [Tween] {
    recipes::START[index(v)]
}
pub fn end_recipe(v: TextVariant) -> &'static [Tween] {
    recipes::END[index(v)]
}

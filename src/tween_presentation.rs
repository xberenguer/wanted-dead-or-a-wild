//! Literal xd.presentSymbol continuation over the shared Kc instance owner.
//! Actual target resolution, z.tween, timer queues and activity are delegated
//! events. No elapsed age substitutes for the actual tween future.
use crate::{
    animation_presentation::InstanceStore,
    presentation_instances::{self as pi, Handle, Metrics, Win},
    renderer_admission::Registration,
    symbol_animation::Symbol,
    symbol_tween::{self as recipes, Batch},
};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell(u32);
impl Cell {
    pub(crate) const EMPTY: Self = Self(0);
    pub fn value(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Playback {
    Missing,
    Ready,
    Pending,
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Schedule {
        cell: Cell,
        registration: u8,
        seconds: f64,
    },
    Publish {
        cell: Cell,
        win: Win,
        position: u8,
    },
    Activate {
        cell: Cell,
        symbol: Symbol,
        front: bool,
    },
    ResolveTarget {
        cell: Cell,
        symbol: Symbol,
        target: u8,
    },
    Tween {
        cell: Cell,
        target: Target,
        batch: Batch,
    },
    /// Register the deactivation listener on the actual returned future now.
    /// If already complete, reenter begin_tween_done before resuming this call.
    Subscribe(Cell),
    Deactivate {
        cell: Cell,
        symbol: Symbol,
        front: bool,
    },
    Returned {
        cell: Cell,
        ready: bool,
    },
    Complete(Cell),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Scope,
    Referenced,
    Owner(pi::Error),
    Recipe(recipes::Error),
}
impl From<pi::Error> for Error {
    fn from(v: pi::Error) -> Self {
        Self::Owner(v)
    }
}
impl From<recipes::Error> for Error {
    fn from(v: recipes::Error) -> Self {
        Self::Recipe(v)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Present,
    Done,
    Timer,
    Observe,
}
#[derive(Clone, Copy)]
struct Call {
    id: Scope,
    cell: Cell,
    kind: Kind,
    stage: u8,
}
#[derive(Clone, Copy)]
struct Record {
    id: Cell,
    instance: Option<Handle>,
    registration: Registration,
    win: Win,
    symbol: Symbol,
    position: u8,
    delay: f64,
    front: bool,
    publish: bool,
    end: bool,
    active: bool,
    done: bool,
    returned: bool,
    observed: bool,
    notified: bool,
    publish_pending: bool,
    target: Option<Target>,
    target_replied: bool,
    playback: Option<Playback>,
    listening: bool,
    mapped_ready: bool,
}
pub struct View {
    pub done: bool,
    pub returned: bool,
    pub observed: bool,
    pub active: bool,
    pub publish_pending: bool,
    pub ready: bool,
}
pub struct Presentations<const N: usize, const C: usize = 16> {
    records: [Option<Record>; N],
    calls: [Option<Call>; C],
    depth: usize,
    next_cell: u32,
    next_scope: u32,
}
impl<const N: usize, const C: usize> Presentations<N, C> {
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0 || C < 2 {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).records)
                    .cast::<Option<Record>>()
                    .add(i)
                    .write(None);
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).calls)
                    .cast::<Option<Call>>()
                    .add(i)
                    .write(None);
            }
            core::ptr::addr_of_mut!((*p).depth).write(0);
            core::ptr::addr_of_mut!((*p).next_cell).write(1);
            core::ptr::addr_of_mut!((*p).next_scope).write(1);
            Ok(&mut *p)
        }
    }
    fn slot(&self, cell: Cell) -> Option<usize> {
        self.records
            .iter()
            .position(|r| r.is_some_and(|r| r.id == cell))
    }
    fn push(&mut self, cell: Cell, kind: Kind) -> Result<Scope, Error> {
        if self.depth == C {
            return Err(Error::Capacity);
        }
        let next = self.next_scope.checked_add(1).ok_or(Error::Capacity)?;
        let id = Scope(self.next_scope);
        self.next_scope = next;
        self.calls[self.depth] = Some(Call {
            id,
            cell,
            kind,
            stage: 0,
        });
        self.depth += 1;
        Ok(id)
    }
    /// Anchor carries the real semantic key. Resolve its CURRENT mapping at the
    /// original function entry; retain that actual instance through callbacks.
    pub fn begin_present(
        &mut self,
        owner: &mut impl InstanceStore,
        anchor: Handle,
        registration: Registration,
        win: Win,
        symbol: Symbol,
        position: u8,
        delay: f64,
        publish: bool,
    ) -> Result<(Cell, Scope), Error> {
        self.begin(
            owner,
            Some(anchor),
            registration,
            win,
            symbol,
            position,
            delay,
            publish,
            false,
        )
    }
    /// The end body uses its captured, already-unmapped instance directly.
    pub fn begin_end_cell(
        &mut self,
        owner: &mut impl InstanceStore,
        instance: Handle,
        registration: Registration,
        win: Win,
        symbol: Symbol,
        position: u8,
        delay: f64,
    ) -> Result<(Cell, Scope), Error> {
        self.begin(
            owner,
            Some(instance),
            registration,
            win,
            symbol,
            position,
            delay,
            false,
            true,
        )
    }
    fn begin(
        &mut self,
        owner: &mut impl InstanceStore,
        anchor: Option<Handle>,
        registration: Registration,
        win: Win,
        symbol: Symbol,
        position: u8,
        delay: f64,
        publish: bool,
        end: bool,
    ) -> Result<(Cell, Scope), Error> {
        if position >= 25 || !delay.is_finite() || delay < 0. {
            return Err(Error::Input);
        }
        if self.depth == C || self.next_scope == u32::MAX {
            return Err(Error::Capacity);
        }
        let slot = self
            .records
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let next = self.next_cell.checked_add(1).ok_or(Error::Capacity)?;
        let recipe = recipes::registration(registration)?;
        if end && recipe.end.is_none() {
            return Err(Error::Input);
        }
        let instance = if end {
            anchor
        } else {
            anchor.map(|h| owner.current(h)).transpose()?.flatten()
        };
        if let Some(h) = instance {
            if owner.view(h)?.reg != registration.index() {
                return Err(Error::Input);
            }
            let expected = match recipe.duration {
                recipes::Duration::Seconds(v) => Some(v),
                _ => None,
            };
            if owner.config(registration.index())?.duration != expected {
                return Err(Error::Input);
            }
            owner.retain(h)?;
        }
        let cell = Cell(self.next_cell);
        self.next_cell = next;
        self.records[slot] = Some(Record {
            id: cell,
            instance,
            registration,
            win,
            symbol,
            position,
            delay,
            front: recipe.front,
            publish,
            end,
            active: false,
            done: instance.is_none(),
            returned: false,
            observed: false,
            notified: false,
            publish_pending: false,
            target: None,
            target_replied: false,
            playback: None,
            listening: false,
            mapped_ready: instance.is_none(),
        });
        Ok((cell, self.push(cell, Kind::Present)?))
    }
    pub fn current_call(&self) -> Option<Scope> {
        self.depth
            .checked_sub(1)
            .and_then(|i| self.calls[i].map(|c| c.id))
    }
    pub fn target_result(&mut self, cell: Cell, target: Option<Target>) -> Result<(), Error> {
        let i = self.slot(cell).ok_or(Error::State)?;
        let c = self
            .calls
            .get(self.depth.saturating_sub(1))
            .and_then(|c| *c)
            .ok_or(Error::State)?;
        if c.cell != cell
            || c.kind != Kind::Present
            || c.stage != 4
            || self.records[i].unwrap().target_replied
        {
            return Err(Error::State);
        }
        self.records[i].as_mut().unwrap().target = target;
        self.records[i].as_mut().unwrap().target_replied = true;
        Ok(())
    }
    pub fn play_return(&mut self, cell: Cell, playback: Playback) -> Result<(), Error> {
        let i = self.slot(cell).ok_or(Error::State)?;
        let c = self
            .calls
            .get(self.depth.saturating_sub(1))
            .and_then(|c| *c)
            .ok_or(Error::State)?;
        if c.cell != cell
            || c.kind != Kind::Present
            || c.stage != 6
            || self.records[i].unwrap().playback.is_some()
        {
            return Err(Error::State);
        }
        self.records[i].as_mut().unwrap().playback = Some(playback);
        Ok(())
    }
    pub fn begin_tween_done(&mut self, cell: Cell) -> Result<Option<Scope>, Error> {
        let Some(i) = self.slot(cell) else {
            return Ok(None);
        };
        let r = self.records[i].unwrap();
        if r.done {
            return Ok(None);
        }
        if !r.listening {
            return Err(Error::State);
        }
        let scope = self.push(cell, Kind::Done)?;
        self.records[i].as_mut().unwrap().done = true;
        Ok(Some(scope))
    }
    pub fn begin_timer(&mut self, cell: Cell) -> Result<Option<Scope>, Error> {
        let Some(i) = self.slot(cell) else {
            return Ok(None);
        };
        if !self.records[i].unwrap().publish_pending {
            return Ok(None);
        }
        let scope = self.push(cell, Kind::Timer)?;
        self.records[i].as_mut().unwrap().publish_pending = false;
        Ok(Some(scope))
    }
    pub fn begin_observe(&mut self, cell: Cell) -> Result<Scope, Error> {
        let r = self.records[self.slot(cell).ok_or(Error::State)?].unwrap();
        if !r.returned || r.observed {
            return Err(Error::State);
        }
        self.push(cell, Kind::Observe)
    }
    pub fn next_event(
        &mut self,
        scope: Scope,
        owner: &mut impl InstanceStore,
    ) -> Result<Option<Event>, Error> {
        loop {
            let at = self.depth.checked_sub(1).ok_or(Error::Scope)?;
            let mut c = self.calls[at].ok_or(Error::Scope)?;
            if c.id != scope {
                return Err(Error::Scope);
            }
            let i = self.slot(c.cell).ok_or(Error::State)?;
            let r = self.records[i].unwrap();
            match c.kind {
                Kind::Present => match c.stage {
                    0 => {
                        c.stage = if r.instance.is_none() {
                            8
                        } else if r.end {
                            2
                        } else {
                            1
                        };
                        if !r.end {
                            if let Some(h) = r.instance {
                                let recipe = recipes::registration(r.registration)?;
                                let start = recipes::calculate(Some(recipe.start), r.delay)?;
                                let end = recipes::calculate(recipe.end, 0.)?;
                                let old = owner.view(h)?.metrics;
                                let run = recipes::maximum(old.run.unwrap_or(0.), start.duration);
                                owner.set_metrics(
                                    h,
                                    Metrics {
                                        run: Some(run),
                                        end: Some(recipes::maximum(
                                            old.end.unwrap_or(0.),
                                            end.duration,
                                        )),
                                        max: Some(
                                            recipes::maximum(recipe.duration.number(), run)
                                                + r.delay,
                                        ),
                                        delay: old.delay,
                                    },
                                )?;
                            }
                        }
                        self.calls[at] = Some(c);
                    }
                    1 => {
                        self.records[i].as_mut().unwrap().publish_pending = true;
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Schedule {
                            cell: r.id,
                            registration: r.registration.index(),
                            seconds: r.delay,
                        }));
                    }
                    2 => {
                        self.records[i].as_mut().unwrap().active = true;
                        c.stage = 3;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Activate {
                            cell: r.id,
                            symbol: r.symbol,
                            front: r.front,
                        }));
                    }
                    3 => {
                        c.stage = 4;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::ResolveTarget {
                            cell: r.id,
                            symbol: r.symbol,
                            target: recipes::registration(r.registration)?.target,
                        }));
                    }
                    4 => {
                        if !r.target_replied {
                            return Err(Error::State);
                        }
                        if let Some(target) = r.target {
                            let recipe = recipes::registration(r.registration)?;
                            let batch = recipes::calculate(
                                if r.end {
                                    recipe.end
                                } else {
                                    Some(recipe.start)
                                },
                                r.delay,
                            )?;
                            c.stage = 6;
                            self.calls[at] = Some(c);
                            return Ok(Some(Event::Tween {
                                cell: r.id,
                                target,
                                batch,
                            }));
                        }
                        self.records[i].as_mut().unwrap().done = true;
                        c.stage = 7;
                        self.calls[at] = Some(c);
                    }
                    6 => {
                        let playback = r.playback.ok_or(Error::State)?;
                        c.stage = 7;
                        self.calls[at] = Some(c);
                        if playback == Playback::Pending {
                            self.records[i].as_mut().unwrap().listening = true;
                            return Ok(Some(Event::Subscribe(r.id)));
                        }
                        self.records[i].as_mut().unwrap().done = true;
                    }
                    7 => {
                        if r.done && r.active {
                            self.records[i].as_mut().unwrap().active = false;
                            return Ok(Some(Event::Deactivate {
                                cell: r.id,
                                symbol: r.symbol,
                                front: r.front,
                            }));
                        }
                        self.records[i].as_mut().unwrap().mapped_ready = r.done;
                        c.stage = 8;
                        self.calls[at] = Some(c);
                    }
                    8 => {
                        self.records[i].as_mut().unwrap().returned = true;
                        c.stage = 9;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Returned {
                            cell: r.id,
                            ready: if r.end { r.done } else { r.mapped_ready },
                        }));
                    }
                    _ => {
                        self.calls[at] = None;
                        self.depth -= 1;
                        return Ok(None);
                    }
                },
                Kind::Done => match c.stage {
                    0 => {
                        self.records[i].as_mut().unwrap().done = true;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if r.active {
                            self.records[i].as_mut().unwrap().active = false;
                            return Ok(Some(Event::Deactivate {
                                cell: r.id,
                                symbol: r.symbol,
                                front: r.front,
                            }));
                        }
                    }
                    1 => {
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        if r.returned && r.observed && !r.notified {
                            self.records[i].as_mut().unwrap().notified = true;
                            return Ok(Some(Event::Complete(r.id)));
                        }
                    }
                    _ => {
                        self.calls[at] = None;
                        self.depth -= 1;
                        return Ok(None);
                    }
                },
                Kind::Timer => {
                    if c.stage == 0 {
                        self.records[i].as_mut().unwrap().publish_pending = false;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if r.publish {
                            return Ok(Some(Event::Publish {
                                cell: r.id,
                                win: r.win,
                                position: r.position,
                            }));
                        }
                    } else {
                        self.calls[at] = None;
                        self.depth -= 1;
                        return Ok(None);
                    }
                }
                Kind::Observe => {
                    if c.stage == 0 {
                        self.records[i].as_mut().unwrap().observed = true;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if r.done && !r.notified {
                            self.records[i].as_mut().unwrap().notified = true;
                            return Ok(Some(Event::Complete(r.id)));
                        }
                    } else {
                        self.calls[at] = None;
                        self.depth -= 1;
                        return Ok(None);
                    }
                }
            }
        }
    }
    pub fn view(&self, cell: Cell) -> Result<View, Error> {
        let r = self.records[self.slot(cell).ok_or(Error::State)?].unwrap();
        Ok(View {
            done: r.done,
            returned: r.returned,
            observed: r.observed,
            active: r.active,
            publish_pending: r.publish_pending,
            ready: if r.end {
                r.done
            } else {
                r.mapped_ready || r.notified
            },
        })
    }
    pub fn release(&mut self, cell: Cell, owner: &mut impl InstanceStore) -> Result<(), Error> {
        let i = self.slot(cell).ok_or(Error::State)?;
        let r = self.records[i].unwrap();
        if !r.done
            || !r.returned
            || r.active
            || r.publish_pending
            || r.observed && !r.notified
            || self.calls.iter().flatten().any(|c| c.cell == cell)
        {
            return Err(Error::Referenced);
        }
        if let Some(h) = r.instance {
            owner.unretain(h)?;
        }
        self.records[i] = None;
        Ok(())
    }
}

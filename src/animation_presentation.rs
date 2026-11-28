//! Original SymbolAnimation.presentSymbol continuation. Real activity, symbol
//! animation, timer queues and publications are explicit caller-owned effects.
//! This does not implement Kc.start selection, parent joins or the Game gate.
use crate::{
    presentation_instances::{self as instance, Handle, Metrics, Win},
    symbol_animation::{Name, Symbol},
};
use core::mem::MaybeUninit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell(u32);
impl Cell {
    pub fn value(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Duration {
    Undefined,
    Null,
    Seconds(f64),
}
impl Duration {
    fn value(self) -> Option<f64> {
        match self {
            Self::Seconds(v) => Some(v),
            _ => None,
        }
    }
    fn maximum(self, run: Option<f64>) -> f64 {
        let v = match self {
            Self::Undefined => f64::NAN,
            Self::Null => 0.,
            Self::Seconds(v) => v,
        };
        let r = run.unwrap_or(f64::NAN);
        if v.is_nan() || r.is_nan() {
            f64::NAN
        } else {
            v.max(r)
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub duration: Duration,
    pub name: Name,
    pub bring_to_front: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerKind {
    Publish,
    Race,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Callback {
    pub cell: Cell,
    pub kind: TimerKind,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Activate {
        cell: Cell,
        symbol: Symbol,
        front: bool,
    },
    /// Play through the real SymbolAnimator with this cell as observer token.
    /// Drain its callbacks, then supply play_result using its retained duration
    /// and the loop flag of the requested name, not the effective override.
    Play {
        cell: Cell,
        symbol: Symbol,
        name: Name,
        delay: f64,
    },
    Schedule {
        callback: Callback,
        reg: u8,
        seconds: f64,
    },
    Publish {
        cell: Cell,
        win: Win,
        position: u8,
    },
    Deactivate {
        cell: Cell,
        symbol: Symbol,
        front: bool,
    },
    /// The function returned its cell future. Parent-join observers attach only
    /// at the real source subscription point, using begin_observe.
    Returned(Cell),
    Complete(Cell),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Scope,
    Referenced,
    Owner(instance::Error),
}
impl From<instance::Error> for Error {
    fn from(e: instance::Error) -> Self {
        Self::Owner(e)
    }
}

/// Facade over the actual common owner, not a second instance dictionary.
pub trait InstanceStore {
    fn view(&self, h: Handle) -> Result<instance::View, instance::Error>;
    fn current(&self, h: Handle) -> Result<Option<Handle>, instance::Error>;
    fn config(&self, reg: u8) -> Result<instance::Config, instance::Error>;
    fn set_indefinite(&mut self, reg: u8, value: bool) -> Result<(), instance::Error>;
    fn set_metrics(&mut self, h: Handle, m: Metrics) -> Result<(), instance::Error>;
    fn retain(&mut self, h: Handle) -> Result<(), instance::Error>;
    fn unretain(&mut self, h: Handle) -> Result<(), instance::Error>;
}
impl<
    const N: usize,
    const K: usize,
    const V: usize,
    const C: usize,
    const B: usize,
    const R: usize,
    const Q: usize,
> InstanceStore for instance::Instances<N, K, V, C, B, R, Q>
{
    fn view(&self, h: Handle) -> Result<instance::View, instance::Error> {
        self.view(h)
    }
    fn current(&self, h: Handle) -> Result<Option<Handle>, instance::Error> {
        let v = self.view(h)?;
        self.lookup(v.reg, self.key(h)?)
    }
    fn config(&self, r: u8) -> Result<instance::Config, instance::Error> {
        self.config(r)
    }
    fn set_indefinite(&mut self, r: u8, v: bool) -> Result<(), instance::Error> {
        self.set_indefinite(r, v)
    }
    fn set_metrics(&mut self, h: Handle, m: Metrics) -> Result<(), instance::Error> {
        self.set_metrics(h, m)
    }
    fn retain(&mut self, h: Handle) -> Result<(), instance::Error> {
        self.retain(h)
    }
    fn unretain(&mut self, h: Handle) -> Result<(), instance::Error> {
        self.unretain(h)
    }
}
const SYMBOL_READY: u16 = 1;
const TIMER_READY: u16 = 2;
const ARMED: u16 = 4;
const RESOLVED: u16 = 8;
const SETTLED: u16 = 16;
const RETURNED: u16 = 32;
const SUBSCRIBED: u16 = 64;
const EMITTED: u16 = 128;
const PUBLISH_PENDING: u16 = 256;
const RACE_PENDING: u16 = 512;
const FRONT: u16 = 1024;
const PUBLISH: u16 = 2048;
#[derive(Clone, Copy)]
struct Record {
    id: Cell,
    win: Win,
    symbol: Symbol,
    delay: f64,
    flags: u16,
    reg: u8,
    position: u8,
}
#[derive(Clone, Copy)]
enum Op {
    Present {
        anchor: Handle,
        config: Config,
        played: bool,
        duration: Option<f64>,
        requested_loop: bool,
        race_delay: f64,
    },
    Symbol,
    Timer(TimerKind),
    Observe,
    Resolve,
}
#[derive(Clone, Copy)]
struct Call {
    scope: Scope,
    root: bool,
    cell: Cell,
    op: Op,
    stage: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub returned: bool,
    pub resolved: bool,
    pub settled: bool,
    pub subscribed: bool,
    pub publish_pending: bool,
    pub race_pending: bool,
}
/// N bounds live cell continuations; C bounds suspended callback calls. Cell
/// IDs are monotonic and never reused, so late losing-arm signals are harmless.
pub struct Presentations<const N: usize, const C: usize = 16> {
    entries: [Option<Record>; N],
    calls: [Option<Call>; C],
    len: usize,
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
                core::ptr::addr_of_mut!((*p).entries)
                    .cast::<Option<Record>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).calls)
                    .cast::<Option<Call>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).len).write(0);
            core::ptr::addr_of_mut!((*p).next_cell).write(1);
            core::ptr::addr_of_mut!((*p).next_scope).write(1);
            Ok(&mut *p)
        }
    }
    fn slot(&self, c: Cell) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.is_some_and(|e| e.id == c))
    }
    fn reserve(&self) -> Result<(), Error> {
        if self.len == C || self.next_scope == u32::MAX {
            Err(Error::Capacity)
        } else {
            Ok(())
        }
    }
    fn push(&mut self, cell: Cell, op: Op) -> Scope {
        let s = Scope(self.next_scope);
        self.next_scope += 1;
        self.calls[self.len] = Some(Call {
            scope: s,
            root: true,
            cell,
            op,
            stage: 0,
        });
        self.len += 1;
        s
    }
    pub fn begin_present(
        &mut self,
        owner: &mut impl InstanceStore,
        anchor: Handle,
        symbol: Symbol,
        position: u8,
        delay: f64,
        config: Config,
        publish: bool,
    ) -> Result<(Cell, Scope), Error> {
        if position >= 25
            || !delay.is_finite()
            || delay < 0.
            || config
                .duration
                .value()
                .is_some_and(|v| !v.is_finite() || v < 0.)
        {
            return Err(Error::Input);
        }
        self.reserve()?;
        if self.next_cell == u32::MAX {
            return Err(Error::Capacity);
        }
        let i = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let v = owner.view(anchor)?;
        if owner.config(v.reg)?.duration != config.duration.value() {
            return Err(Error::Input);
        }
        owner.retain(anchor)?;
        let cell = Cell(self.next_cell);
        self.next_cell += 1;
        self.entries[i] = Some(Record {
            id: cell,
            win: v.win,
            symbol,
            delay,
            flags: if config.bring_to_front { FRONT } else { 0 }
                | if publish { PUBLISH } else { 0 },
            reg: v.reg,
            position,
        });
        let scope = self.push(
            cell,
            Op::Present {
                anchor,
                config,
                played: false,
                duration: None,
                requested_loop: false,
                race_delay: f64::NAN,
            },
        );
        Ok((cell, scope))
    }
    pub fn current_call(&self) -> Option<Scope> {
        self.len
            .checked_sub(1)
            .and_then(|i| self.calls[i].map(|c| c.scope))
    }
    /// Supply only after draining the actual playAnimation call and all of its
    /// nested callbacks. None is the source animator's unset duration.
    pub fn play_result(
        &mut self,
        s: Scope,
        duration: Option<f64>,
        requested_loop: bool,
    ) -> Result<(), Error> {
        if self.current_call() != Some(s) {
            return Err(Error::Scope);
        }
        let c = self.calls[self.len - 1].as_mut().unwrap();
        let Op::Present {
            played,
            duration: d,
            requested_loop: l,
            ..
        } = &mut c.op
        else {
            return Err(Error::State);
        };
        if c.stage != 2 || *played {
            return Err(Error::State);
        }
        *played = true;
        *d = duration;
        *l = requested_loop;
        Ok(())
    }
    fn begin(&mut self, c: Cell, op: Op) -> Result<Option<Scope>, Error> {
        if self.slot(c).is_none() {
            return Ok(None);
        }
        self.reserve()?;
        Ok(Some(self.push(c, op)))
    }
    pub fn begin_symbol_done(&mut self, c: Cell) -> Result<Option<Scope>, Error> {
        self.begin(c, Op::Symbol)
    }
    pub fn begin_timer(&mut self, c: Callback) -> Result<Option<Scope>, Error> {
        self.begin(c.cell, Op::Timer(c.kind))
    }
    pub fn begin_observe(&mut self, c: Cell) -> Result<Scope, Error> {
        self.begin(c, Op::Observe)?.ok_or(Error::State)
    }
    fn child_resolve(&mut self, p: Call) -> Result<(), Error> {
        self.reserve()?;
        self.calls[self.len] = Some(Call {
            scope: p.scope,
            root: false,
            cell: p.cell,
            op: Op::Resolve,
            stage: 0,
        });
        self.len += 1;
        Ok(())
    }
    pub fn next_event(
        &mut self,
        s: Scope,
        owner: &mut impl InstanceStore,
    ) -> Result<Option<Event>, Error> {
        if self.current_call() != Some(s) {
            return Err(Error::Scope);
        }
        loop {
            let at = self.len - 1;
            let mut c = self.calls[at].unwrap();
            let i = self.slot(c.cell).ok_or(Error::State)?;
            let e = self.entries[i].unwrap();
            let mut finished = false;
            match c.op {
                Op::Present {
                    anchor,
                    config,
                    played,
                    duration,
                    requested_loop,
                    race_delay,
                } => match c.stage {
                    0 => {
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Activate {
                            cell: e.id,
                            symbol: e.symbol,
                            front: e.flags & FRONT != 0,
                        }));
                    }
                    1 => {
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Play {
                            cell: e.id,
                            symbol: e.symbol,
                            name: config.name,
                            delay: e.delay,
                        }));
                    }
                    2 => {
                        if !played {
                            return Err(Error::State);
                        }
                        owner.set_indefinite(e.reg, requested_loop)?;
                        c.stage = 3;
                        if let Some(current) = owner.current(anchor)? {
                            let mut m = owner.view(current)?.metrics;
                            m.run = config.duration.value().or(duration);
                            m.max = Some(config.duration.maximum(m.run) + e.delay);
                            owner.set_metrics(current, m)?;
                            c.op = Op::Present {
                                anchor,
                                config,
                                played,
                                duration,
                                requested_loop,
                                race_delay: m.run.unwrap_or(f64::NAN) + e.delay,
                            };
                        } else {
                            self.entries[i].as_mut().unwrap().flags |= RESOLVED | SETTLED;
                            c.stage = 6
                        }
                        self.calls[at] = Some(c)
                    }
                    3 => {
                        self.entries[i].as_mut().unwrap().flags |= PUBLISH_PENDING;
                        c.stage = 4;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Schedule {
                            callback: Callback {
                                cell: e.id,
                                kind: TimerKind::Publish,
                            },
                            reg: e.reg,
                            seconds: e.delay,
                        }));
                    }
                    4 => {
                        self.entries[i].as_mut().unwrap().flags |= RACE_PENDING;
                        c.stage = 5;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Schedule {
                            callback: Callback {
                                cell: e.id,
                                kind: TimerKind::Race,
                            },
                            reg: e.reg,
                            seconds: race_delay,
                        }));
                    }
                    5 => {
                        self.entries[i].as_mut().unwrap().flags |= ARMED;
                        c.stage = 6;
                        self.calls[at] = Some(c);
                        if e.flags & (SYMBOL_READY | TIMER_READY) != 0 {
                            self.child_resolve(c)?
                        }
                    }
                    6 => {
                        self.entries[i].as_mut().unwrap().flags |= RETURNED;
                        owner.unretain(anchor)?;
                        c.stage = 7;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Returned(e.id)));
                    }
                    _ => finished = true,
                },
                Op::Symbol => {
                    if c.stage == 0 {
                        self.entries[i].as_mut().unwrap().flags |= SYMBOL_READY;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if e.flags & ARMED != 0 {
                            self.child_resolve(c)?
                        }
                    } else {
                        finished = true
                    }
                }
                Op::Timer(kind) => {
                    if c.stage == 0 {
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        let flag = if kind == TimerKind::Publish {
                            PUBLISH_PENDING
                        } else {
                            RACE_PENDING
                        };
                        if e.flags & flag != 0 {
                            self.entries[i].as_mut().unwrap().flags &= !flag;
                            if kind == TimerKind::Publish {
                                if e.flags & PUBLISH != 0 {
                                    return Ok(Some(Event::Publish {
                                        cell: e.id,
                                        win: e.win,
                                        position: e.position,
                                    }));
                                }
                            } else {
                                self.entries[i].as_mut().unwrap().flags |= TIMER_READY;
                                if e.flags & ARMED != 0 {
                                    self.child_resolve(c)?
                                }
                            }
                        }
                    } else {
                        finished = true
                    }
                }
                Op::Observe => {
                    if c.stage == 0 {
                        self.entries[i].as_mut().unwrap().flags |= SUBSCRIBED;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if e.flags & SETTLED != 0 && e.flags & EMITTED == 0 {
                            self.entries[i].as_mut().unwrap().flags |= EMITTED;
                            return Ok(Some(Event::Complete(e.id)));
                        }
                    } else {
                        finished = true
                    }
                }
                Op::Resolve => match c.stage {
                    0 => {
                        if e.flags & RESOLVED != 0 {
                            finished = true
                        } else {
                            self.entries[i].as_mut().unwrap().flags |= RESOLVED;
                            c.stage = 1;
                            self.calls[at] = Some(c);
                            if !owner.config(e.reg)?.indefinite {
                                return Ok(Some(Event::Deactivate {
                                    cell: e.id,
                                    symbol: e.symbol,
                                    front: e.flags & FRONT != 0,
                                }));
                            }
                        }
                    }
                    1 => {
                        self.entries[i].as_mut().unwrap().flags |= SETTLED;
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        if e.flags & SUBSCRIBED != 0 && e.flags & EMITTED == 0 {
                            self.entries[i].as_mut().unwrap().flags |= EMITTED;
                            return Ok(Some(Event::Complete(e.id)));
                        }
                    }
                    _ => finished = true,
                },
            }
            if finished {
                self.calls[at] = None;
                self.len -= 1;
                if c.root {
                    return Ok(None);
                }
            }
        }
    }
    pub fn view(&self, c: Cell) -> Result<View, Error> {
        let e = self.entries[self.slot(c).ok_or(Error::State)?].unwrap();
        Ok(View {
            returned: e.flags & RETURNED != 0,
            resolved: e.flags & RESOLVED != 0,
            settled: e.flags & SETTLED != 0,
            subscribed: e.flags & SUBSCRIBED != 0,
            publish_pending: e.flags & PUBLISH_PENDING != 0,
            race_pending: e.flags & RACE_PENDING != 0,
        })
    }
    pub fn release(&mut self, c: Cell) -> Result<(), Error> {
        let i = self.slot(c).ok_or(Error::State)?;
        let e = self.entries[i].unwrap();
        if e.flags & (RETURNED | SETTLED) != (RETURNED | SETTLED)
            || e.flags & (PUBLISH_PENDING | RACE_PENDING) != 0
            || self.calls[..self.len].iter().flatten().any(|v| v.cell == c)
        {
            return Err(Error::Referenced);
        }
        self.entries[i] = None;
        Ok(())
    }
}

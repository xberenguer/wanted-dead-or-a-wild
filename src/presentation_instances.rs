//! Shared Kc instance construction/end/clear and one-shot signal lifetimes.
//! Cell selection, animation/tween bodies, timers and the Game gate are driven
//! by their real backends. Keys are exact source strings, internally leased.
use crate::win_key::{self, Id, Key, Keys};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(u32);
impl Handle {
    pub const EMPTY: Self = Self(0);
    pub fn value(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Win(pub u64);
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub duration: Option<f64>,
    pub has_end_duration: bool,
    pub indefinite: bool,
}
#[derive(Clone, Copy)]
struct Registration {
    config: Config,
    map: u32,
}
const GATE_ALIVE: u8 = 1;
const GATE: u8 = 2;
const SHOW: u8 = 4;
const COMPLETE: u8 = 8;
const ACTIVE: u8 = 16;
const END_WAIT: u8 = 32;
const END_DELAY: u8 = 64;
const CUSTOM_END: u8 = 128;
const NO_RUN: u16 = u16::MAX;
#[derive(Clone, Copy)]
struct Header {
    handle: Handle,
    key: Id,
    win: Win,
    map: u32,
    runtime: u16,
    leases: u16,
    reg: u8,
    phase: Option<u8>,
    flags: u8,
}
#[derive(Clone, Copy)]
struct Runtime {
    owner: Handle,
    run: f64,
    max: f64,
    end: f64,
    delay: f64,
    valid: u8,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Metrics {
    pub run: Option<f64>,
    pub max: Option<f64>,
    pub end: Option<f64>,
    pub delay: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub handle: Handle,
    pub key: Id,
    pub win: Win,
    pub reg: u8,
    pub phase: Option<u8>,
    pub mapped: bool,
    pub active: bool,
    pub gate_alive: bool,
    pub gate: bool,
    pub shown: bool,
    pub complete: bool,
    pub end_waiting: bool,
    pub end_delay: bool,
    pub leases: u16,
    pub metrics: Metrics,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Gate(Handle),
    Show(Handle),
    Complete(Handle),
    /// Synchronous operation return, not an extra source callback boundary.
    Created(Handle),
    EndResult(Option<Handle>),
    /// Invoke the subclass's actual clear() body before dictionary replacement.
    ClearBody(u8),
    /// ReelPresentationTween overrides end: after Show, run its actual body,
    /// then trigger Complete from its real joined end futures. No base delay.
    EndBody(Handle),
    /// Schedule the actual Component.after future. Keep the handle until its
    /// callback calls begin_finish_end; no guessed wall-clock completion.
    EndDelay {
        handle: Handle,
        seconds: f64,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Duplicate,
    Scope,
    Referenced,
    Key(win_key::Error),
}
impl From<win_key::Error> for Error {
    fn from(e: win_key::Error) -> Self {
        Self::Key(e)
    }
}
#[derive(Clone, Copy)]
enum Signal {
    Gate,
    Show,
    Complete,
}
#[derive(Clone, Copy)]
enum Op {
    Create { win: Win, phase: Option<u8> },
    End { custom: bool },
    Clear,
    Signal(Signal),
    FinishEnd,
}
#[derive(Clone, Copy)]
struct Call<const Q: usize> {
    scope: Scope,
    root: bool,
    reg: u8,
    op: Op,
    stage: u8,
    key: Option<Id>,
    handle: Option<Handle>,
    map: u32,
    keys: [Option<Id>; Q],
    len: usize,
    at: usize,
}
/// N bounds live/retired instances, K leased source keys, V sparse nonempty
/// metrics, C suspended calls and Q keys captured by a single clear. R defaults
/// to the complete captured renderer namespace. Resource limits never evict.
pub struct Instances<
    const N: usize,
    const K: usize,
    const V: usize,
    const C: usize,
    const B: usize = 192,
    const R: usize = 147,
    const Q: usize = 32,
> {
    entries: [Option<Header>; N],
    keys: Keys<K, B>,
    runtime: [Option<Runtime>; V],
    registrations: [Option<Registration>; R],
    calls: [Option<Call<Q>>; C],
    len: usize,
    next_handle: u32,
    next_scope: u32,
}
fn jsmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0. && b == 0. {
        0.
    } else {
        a.max(b)
    }
}
impl<
    const N: usize,
    const K: usize,
    const V: usize,
    const C: usize,
    const B: usize,
    const R: usize,
    const Q: usize,
> Instances<N, K, V, C, B, R, Q>
{
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if N == 0
            || N > u16::MAX as usize
            || V > u16::MAX as usize
            || C < 2
            || R == 0
            || R > 256
            || Q == 0
        {
            return Err(Error::Capacity);
        }
        let p = storage.as_mut_ptr();
        unsafe {
            for i in 0..N {
                core::ptr::addr_of_mut!((*p).entries)
                    .cast::<Option<Header>>()
                    .add(i)
                    .write(None)
            }
            Keys::initialize(
                &mut *core::ptr::addr_of_mut!((*p).keys).cast::<MaybeUninit<Keys<K, B>>>(),
            )?;
            for i in 0..V {
                core::ptr::addr_of_mut!((*p).runtime)
                    .cast::<Option<Runtime>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..R {
                core::ptr::addr_of_mut!((*p).registrations)
                    .cast::<Option<Registration>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).calls)
                    .cast::<Option<Call<Q>>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).len).write(0);
            core::ptr::addr_of_mut!((*p).next_handle).write(1);
            core::ptr::addr_of_mut!((*p).next_scope).write(1);
            Ok(&mut *p)
        }
    }
    pub fn register(&mut self, reg: u8, config: Config) -> Result<(), Error> {
        if reg as usize >= R || config.duration.is_some_and(|v| !v.is_finite() || v < 0.) {
            return Err(Error::Input);
        }
        if self.registrations[reg as usize].is_some() {
            return Err(Error::Duplicate);
        }
        self.registrations[reg as usize] = Some(Registration { config, map: 1 });
        Ok(())
    }
    fn registration(&self, r: u8) -> Result<Registration, Error> {
        self.registrations
            .get(r as usize)
            .copied()
            .flatten()
            .ok_or(Error::Input)
    }
    pub fn config(&self, r: u8) -> Result<Config, Error> {
        Ok(self.registration(r)?.config)
    }
    pub fn set_indefinite(&mut self, r: u8, value: bool) -> Result<(), Error> {
        self.registration(r)?;
        self.registrations[r as usize]
            .as_mut()
            .unwrap()
            .config
            .indefinite = value;
        Ok(())
    }
    fn slot(&self, h: Handle) -> Result<usize, Error> {
        self.entries
            .iter()
            .position(|e| e.is_some_and(|e| e.handle == h))
            .ok_or(Error::State)
    }
    fn lookup_id(&self, r: u8, map: u32, key: Id) -> Option<Handle> {
        self.entries
            .iter()
            .flatten()
            .find(|e| e.reg == r && e.map == map && e.key == key)
            .map(|e| e.handle)
    }
    pub fn lookup(&self, r: u8, key: &Key<B>) -> Result<Option<Handle>, Error> {
        let reg = self.registration(r)?;
        Ok(self
            .keys
            .lookup(key)
            .and_then(|id| self.lookup_id(r, reg.map, id)))
    }
    pub fn key(&self, h: Handle) -> Result<&Key<B>, Error> {
        Ok(self.keys.key(self.entries[self.slot(h)?].unwrap().key)?)
    }
    pub fn metrics(&self, h: Handle) -> Result<Metrics, Error> {
        let e = self.entries[self.slot(h)?].unwrap();
        if e.runtime == NO_RUN {
            return Ok(Metrics::default());
        }
        let v = self.runtime[e.runtime as usize].ok_or(Error::State)?;
        Ok(Metrics {
            run: if v.valid & 1 != 0 { Some(v.run) } else { None },
            max: if v.valid & 2 != 0 { Some(v.max) } else { None },
            end: if v.valid & 4 != 0 { Some(v.end) } else { None },
            delay: v.delay,
        })
    }
    pub fn set_metrics(&mut self, h: Handle, m: Metrics) -> Result<(), Error> {
        if !m.delay.is_finite() || m.delay < 0. {
            return Err(Error::Input);
        }
        let s = self.slot(h)?;
        let e = self.entries[s].unwrap();
        if e.runtime == NO_RUN
            && m.run.is_none()
            && m.max.is_none()
            && m.end.is_none()
            && m.delay == 0.
        {
            return Ok(());
        }
        let i = if e.runtime == NO_RUN {
            self.runtime
                .iter()
                .position(Option::is_none)
                .ok_or(Error::Capacity)?
        } else {
            e.runtime as usize
        };
        self.runtime[i] = Some(Runtime {
            owner: h,
            run: m.run.unwrap_or(0.),
            max: m.max.unwrap_or(0.),
            end: m.end.unwrap_or(0.),
            delay: m.delay,
            valid: u8::from(m.run.is_some())
                | u8::from(m.max.is_some()) << 1
                | u8::from(m.end.is_some()) << 2,
        });
        self.entries[s].as_mut().unwrap().runtime = i as u16;
        Ok(())
    }
    pub fn view(&self, h: Handle) -> Result<View, Error> {
        let e = self.entries[self.slot(h)?].unwrap();
        Ok(View {
            handle: h,
            key: e.key,
            win: e.win,
            reg: e.reg,
            phase: e.phase,
            mapped: e.map != 0 && e.map == self.registration(e.reg)?.map,
            active: e.flags & ACTIVE != 0,
            gate_alive: e.flags & GATE_ALIVE != 0,
            gate: e.flags & GATE != 0,
            shown: e.flags & SHOW != 0,
            complete: e.flags & COMPLETE != 0,
            end_waiting: e.flags & END_WAIT != 0,
            end_delay: e.flags & END_DELAY != 0,
            leases: e.leases,
            metrics: self.metrics(h)?,
        })
    }
    pub fn max_duration(&self, r: u8) -> Result<f64, Error> {
        let reg = self.registration(r)?;
        let mut max = 0.;
        for e in self
            .entries
            .iter()
            .flatten()
            .filter(|e| e.reg == r && e.map == reg.map)
        {
            let m = self.metrics(e.handle)?;
            max = jsmax(max, m.run.unwrap_or(0.) + m.delay)
        }
        Ok(reg.config.duration.map_or(max, |v| jsmax(v, max)))
    }
    pub fn active_after(&self, after: u32) -> Option<Handle> {
        self.entries
            .iter()
            .flatten()
            .filter(|e| e.flags & ACTIVE != 0 && e.handle.0 > after)
            .min_by_key(|e| e.handle.0)
            .map(|e| e.handle)
    }
    pub fn mapped_after(&self, r: u8, after: u32) -> Result<Option<Handle>, Error> {
        let map = self.registration(r)?.map;
        Ok(self
            .entries
            .iter()
            .flatten()
            .filter(|e| e.reg == r && e.map == map && e.handle.0 > after)
            .min_by_key(|e| e.handle.0)
            .map(|e| e.handle))
    }
    pub fn retain(&mut self, h: Handle) -> Result<(), Error> {
        let i = self.slot(h)?;
        let e = self.entries[i].as_mut().unwrap();
        e.leases = e.leases.checked_add(1).ok_or(Error::Capacity)?;
        Ok(())
    }
    pub fn unretain(&mut self, h: Handle) -> Result<(), Error> {
        let i = self.slot(h)?;
        let e = self.entries[i].as_mut().unwrap();
        e.leases = e.leases.checked_sub(1).ok_or(Error::State)?;
        Ok(())
    }
    fn reserve(&self) -> Result<(), Error> {
        if self.len == C || self.next_scope == u32::MAX {
            return Err(Error::Capacity);
        }
        Ok(())
    }
    fn push(&mut self, r: u8, op: Op, key: Option<Id>, handle: Option<Handle>) -> Scope {
        let scope = Scope(self.next_scope);
        self.next_scope += 1;
        self.calls[self.len] = Some(Call {
            scope,
            root: true,
            reg: r,
            op,
            stage: 0,
            key,
            handle,
            map: 0,
            keys: [None; Q],
            len: 0,
            at: 0,
        });
        self.len += 1;
        scope
    }
    pub fn begin_create(
        &mut self,
        r: u8,
        key: &Key<B>,
        win: Win,
        phase: Option<u8>,
    ) -> Result<Scope, Error> {
        self.registration(r)?;
        self.reserve()?;
        if self.entries.iter().all(Option::is_some) || self.next_handle == u32::MAX {
            return Err(Error::Capacity);
        }
        let id = self.keys.intern(key)?;
        Ok(self.push(r, Op::Create { win, phase }, Some(id), None))
    }
    pub fn begin_end(&mut self, r: u8, key: &Key<B>) -> Result<Scope, Error> {
        self.registration(r)?;
        self.reserve()?;
        let id = self.keys.intern(key)?;
        Ok(self.push(r, Op::End { custom: false }, Some(id), None))
    }
    /// Same source lookup/null-trigger/detach boundary as base end, but its
    /// subclass continuation receives EndBody after Show instead of a timer.
    pub fn begin_custom_end(&mut self, r: u8, key: &Key<B>) -> Result<Scope, Error> {
        self.registration(r)?;
        self.reserve()?;
        let id = self.keys.intern(key)?;
        Ok(self.push(r, Op::End { custom: true }, Some(id), None))
    }
    pub fn begin_clear(&mut self, r: u8) -> Result<Scope, Error> {
        self.registration(r)?;
        self.reserve()?;
        let map = self.registration(r)?.map;
        if self
            .entries
            .iter()
            .flatten()
            .filter(|e| e.reg == r && e.map == map)
            .count()
            > Q
        {
            return Err(Error::Capacity);
        }
        Ok(self.push(r, Op::Clear, None, None))
    }
    fn begin_signal(&mut self, h: Handle, signal: Signal) -> Result<Scope, Error> {
        let r = self.entries[self.slot(h)?].unwrap().reg;
        self.reserve()?;
        Ok(self.push(r, Op::Signal(signal), None, Some(h)))
    }
    pub fn begin_gate(&mut self, h: Handle) -> Result<Scope, Error> {
        self.begin_signal(h, Signal::Gate)
    }
    pub fn begin_show(&mut self, h: Handle) -> Result<Scope, Error> {
        self.begin_signal(h, Signal::Show)
    }
    pub fn begin_complete(&mut self, h: Handle) -> Result<Scope, Error> {
        self.begin_signal(h, Signal::Complete)
    }
    pub fn begin_finish_end(&mut self, h: Handle) -> Result<Scope, Error> {
        let e = self.entries[self.slot(h)?].unwrap();
        if e.flags & END_DELAY == 0 {
            return Err(Error::State);
        }
        self.reserve()?;
        Ok(self.push(e.reg, Op::FinishEnd, None, Some(h)))
    }
    pub fn current_call(&self) -> Option<Scope> {
        self.len
            .checked_sub(1)
            .and_then(|i| self.calls[i].map(|c| c.scope))
    }
    fn signal_child(&mut self, parent: Call<Q>, h: Handle, s: Signal) -> Result<(), Error> {
        self.reserve()?;
        let r = self.entries[self.slot(h)?].unwrap().reg;
        self.calls[self.len] = Some(Call {
            scope: parent.scope,
            root: false,
            reg: r,
            op: Op::Signal(s),
            stage: 0,
            key: None,
            handle: Some(h),
            map: 0,
            keys: [None; Q],
            len: 0,
            at: 0,
        });
        self.len += 1;
        Ok(())
    }
    fn finish_entry(&mut self, parent: Call<Q>, h: Handle) -> Result<Option<Event>, Error> {
        let i = self.slot(h)?;
        let e = self.entries[i].unwrap();
        if e.flags & CUSTOM_END != 0 {
            self.entries[i].as_mut().unwrap().flags &= !CUSTOM_END;
            return Ok(Some(Event::EndBody(h)));
        }
        let reg = self.registration(e.reg)?;
        let end = self.metrics(h)?.end.unwrap_or(0.);
        if reg.config.has_end_duration && end > 0. {
            self.entries[i].as_mut().unwrap().flags |= END_DELAY;
            Ok(Some(Event::EndDelay {
                handle: h,
                seconds: end,
            }))
        } else {
            if !reg.config.indefinite {
                self.signal_child(parent, h, Signal::Complete)?
            }
            Ok(None)
        }
    }
    /// Resume only this call's source continuation. Public callbacks may open
    /// and fully drain child calls. Return/action events are marked separately.
    pub fn next_event(&mut self, scope: Scope) -> Result<Option<Event>, Error> {
        if self.current_call() != Some(scope) {
            return Err(Error::Scope);
        }
        loop {
            let at = self.len - 1;
            let mut c = self.calls[at].unwrap();
            let mut finished = false;
            match c.op {
                Op::Create { win, phase } => match c.stage {
                    0 => {
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if let Some(h) =
                            self.lookup_id(c.reg, self.registration(c.reg)?.map, c.key.unwrap())
                        {
                            self.signal_child(c, h, Signal::Complete)?
                        }
                    }
                    1 => {
                        let map = self.registration(c.reg)?.map;
                        if let Some(h) = self.lookup_id(c.reg, map, c.key.unwrap()) {
                            let i = self.slot(h)?;
                            self.entries[i].as_mut().unwrap().map = 0
                        }
                        if self.lookup_id(c.reg, map, c.key.unwrap()).is_some() {
                            return Err(Error::Duplicate);
                        }
                        let i = self
                            .entries
                            .iter()
                            .position(Option::is_none)
                            .ok_or(Error::Capacity)?;
                        if self.next_handle == u32::MAX {
                            return Err(Error::Capacity);
                        }
                        let h = Handle(self.next_handle);
                        self.next_handle += 1;
                        self.keys.retain(c.key.unwrap())?;
                        self.entries[i] = Some(Header {
                            handle: h,
                            key: c.key.unwrap(),
                            win,
                            map,
                            runtime: NO_RUN,
                            leases: 0,
                            reg: c.reg,
                            phase,
                            flags: GATE_ALIVE | ACTIVE,
                        });
                        c.handle = Some(h);
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Created(h)));
                    }
                    _ => finished = true,
                },
                Op::End { custom } => match c.stage {
                    0 => {
                        let h =
                            self.lookup_id(c.reg, self.registration(c.reg)?.map, c.key.unwrap());
                        c.handle = h;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if let Some(h) = h {
                            let i = self.slot(h)?;
                            let e = self.entries[i].as_mut().unwrap();
                            e.flags &= !GATE_ALIVE;
                            if custom {
                                e.flags |= CUSTOM_END;
                            }
                            e.map = 0;
                            if e.flags & SHOW != 0 {
                                if let Some(event) = self.finish_entry(c, h)? {
                                    return Ok(Some(event));
                                }
                            } else {
                                e.flags |= END_WAIT
                            }
                        }
                    }
                    1 => {
                        c.stage = 2;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::EndResult(c.handle)));
                    }
                    _ => finished = true,
                },
                Op::Clear => match c.stage {
                    0 => {
                        let map = self.registration(c.reg)?.map;
                        c.map = map;
                        let mut after = 0;
                        loop {
                            let next = self
                                .entries
                                .iter()
                                .flatten()
                                .filter(|e| e.reg == c.reg && e.map == map && e.handle.0 > after)
                                .min_by_key(|e| e.handle.0)
                                .copied();
                            let Some(e) = next else { break };
                            if c.len == Q {
                                return Err(Error::Capacity);
                            }
                            self.keys.retain(e.key)?;
                            c.keys[c.len] = Some(e.key);
                            c.len += 1;
                            after = e.handle.0
                        }
                        c.stage = 1;
                        self.calls[at] = Some(c)
                    }
                    1 => {
                        if c.at < c.len {
                            let key = c.keys[c.at].unwrap();
                            c.at += 1;
                            self.calls[at] = Some(c);
                            if let Some(h) = self.lookup_id(c.reg, c.map, key) {
                                self.signal_child(c, h, Signal::Complete)?
                            }
                        } else {
                            c.stage = 2;
                            self.calls[at] = Some(c);
                            return Ok(Some(Event::ClearBody(c.reg)));
                        }
                    }
                    _ => {
                        let r = self.registrations[c.reg as usize].as_mut().unwrap();
                        r.map = r.map.checked_add(1).ok_or(Error::Capacity)?;
                        finished = true
                    }
                },
                Op::Signal(signal) => {
                    let h = c.handle.unwrap();
                    let i = self.slot(h)?;
                    match signal {
                        Signal::Gate => {
                            if c.stage == 0 {
                                c.stage = 1;
                                self.calls[at] = Some(c);
                                let e = self.entries[i].as_mut().unwrap();
                                if e.flags & GATE_ALIVE != 0 && e.flags & GATE == 0 {
                                    e.flags |= GATE;
                                    return Ok(Some(Event::Gate(h)));
                                }
                            } else {
                                finished = true
                            }
                        }
                        Signal::Complete => {
                            if c.stage == 0 {
                                c.stage = 1;
                                self.calls[at] = Some(c);
                                let e = self.entries[i].as_mut().unwrap();
                                if e.flags & COMPLETE == 0 {
                                    e.flags = (e.flags | COMPLETE) & !ACTIVE;
                                    return Ok(Some(Event::Complete(h)));
                                }
                            } else {
                                finished = true
                            }
                        }
                        Signal::Show => match c.stage {
                            0 => {
                                c.stage = 1;
                                self.calls[at] = Some(c);
                                let e = self.entries[i].as_mut().unwrap();
                                if e.flags & SHOW != 0 {
                                    finished = true
                                } else {
                                    e.flags |= SHOW;
                                    return Ok(Some(Event::Show(h)));
                                }
                            }
                            1 => {
                                c.stage = 2;
                                self.calls[at] = Some(c);
                                if self.entries[i].unwrap().flags & END_WAIT != 0 {
                                    self.entries[i].as_mut().unwrap().flags &= !END_WAIT;
                                    if let Some(event) = self.finish_entry(c, h)? {
                                        return Ok(Some(event));
                                    }
                                }
                            }
                            _ => finished = true,
                        },
                    }
                }
                Op::FinishEnd => {
                    if c.stage == 0 {
                        let h = c.handle.unwrap();
                        let i = self.slot(h)?;
                        self.entries[i].as_mut().unwrap().flags &= !END_DELAY;
                        c.stage = 1;
                        self.calls[at] = Some(c);
                        if !self.registration(c.reg)?.config.indefinite {
                            self.signal_child(c, h, Signal::Complete)?
                        }
                    } else {
                        finished = true
                    }
                }
            }
            if finished {
                self.calls[at] = None;
                self.len -= 1;
                for id in c.keys[..c.len].iter().flatten() {
                    self.keys.release(*id)?
                }
                if c.root {
                    if let Some(id) = c.key {
                        self.keys.release(id)?
                    }
                    return Ok(None);
                }
            }
        }
    }
    fn referenced(&self, h: Handle) -> bool {
        let e = self.entries[self.slot(h).expect("known handle")].unwrap();
        self.calls[..self.len].iter().flatten().any(|c| {
            c.handle == Some(h)
                || matches!(c.op, Op::Clear) && c.reg == e.reg && c.map == e.map && e.map != 0
        })
    }
    pub fn next_releasable(&self) -> Option<Handle> {
        self.entries
            .iter()
            .flatten()
            .find(|e| {
                e.flags & COMPLETE != 0
                    && e.flags & (ACTIVE | END_DELAY | END_WAIT) == 0
                    && e.leases == 0
                    && (e.map == 0 || self.registration(e.reg).is_ok_and(|r| r.map != e.map))
                    && !self.referenced(e.handle)
            })
            .map(|e| e.handle)
    }
    pub fn release(&mut self, h: Handle) -> Result<(), Error> {
        let i = self.slot(h)?;
        let e = self.entries[i].unwrap();
        if e.flags & COMPLETE == 0
            || e.flags & (ACTIVE | END_DELAY | END_WAIT) != 0
            || e.leases != 0
            || (e.map != 0 && self.registration(e.reg)?.map == e.map)
            || self.referenced(h)
        {
            return Err(Error::Referenced);
        }
        if e.runtime != NO_RUN {
            let j = e.runtime as usize;
            if self.runtime[j].is_none_or(|r| r.owner != h) {
                return Err(Error::State);
            }
            self.runtime[j] = None
        }
        self.keys.release(e.key)?;
        self.entries[i] = None;
        Ok(())
    }
    pub fn key_count(&self) -> usize {
        self.keys.occupied()
    }
}

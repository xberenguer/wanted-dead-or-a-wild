//! Admitted native SymbolWin Kc.start selection/publication/marker/group flow.
//! Actual per-cell bodies, timer queues and renderer subscriptions stay with the
//! coordinator. No duration replaces the actual joined cell futures.
use crate::{
    animation_presentation as cell, presentation_instances as pi,
    presentation_marks::{Error as MarkError, Marks},
    symbol_animation::Symbol,
    win_key::Key,
};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group(u32);
impl Group {
    pub fn value(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selected {
    pub symbol: Symbol,
    pub position: u8,
    pub delay: f64,
}
const EMPTY: Selected = Selected {
    symbol: Symbol(0),
    position: 0,
    delay: 0.,
};
pub struct Selection {
    cells: [Selected; 25],
    len: usize,
}
impl Selection {
    pub fn as_slice(&self) -> &[Selected] {
        &self.cells[..self.len]
    }
}
/// Call at Select, after actual instance construction/replacement callbacks.
/// Delays sample the complete win mask before cell filtering/deduplication.
pub fn select(
    dispatcher: &crate::renderer_admission::Dispatcher,
    r: crate::renderer_admission::Registration,
    c: &crate::renderer_admission::Cursor,
    context: crate::renderer_admission::Context,
    grids: &crate::renderer_admission::Grids<'_>,
    sample: impl FnMut() -> f64,
) -> Result<Selection, Error> {
    use crate::renderer_admission::{Admission, Kind};
    if !matches!(
        r.spec().kind,
        Kind::Animation { .. } | Kind::Tween { .. } | Kind::GlobalTween(_)
    ) {
        return Err(Error::Input);
    }
    if c.summary == crate::win_sequence::SummaryBehavior::Summary {
        return Err(Error::Skipped);
    }
    let delays = crate::presentation_grid::Timing::registration(r)
        .map_err(|_| Error::Input)?
        .delays(c.win.mask, sample)
        .map_err(|_| Error::Input)?;
    let Admission::Start { cells } = dispatcher.admit(r, c, context, grids) else {
        return Err(Error::Skipped);
    };
    let mut s = Selection {
        cells: [EMPTY; 25],
        len: 0,
    };
    for (i, &delay) in delays.iter().enumerate() {
        if cells & (1 << i) != 0 {
            let object = grids
                .stickied
                .and_then(|g| g[i])
                .or(grids.visible[i])
                .ok_or(Error::Input)?;
            if object.object == 0 {
                return Err(Error::Input);
            }
            s.cells[s.len] = Selected {
                symbol: Symbol(object.object),
                position: i as u8,
                delay: delay.ok_or(Error::Input)?,
            };
            s.len += 1
        }
    }
    Ok(s)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    Column(u8),
    Gate(Group),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event<X = cell::Cell, F = cell::Config> {
    /// Created is an operation return, not an extra original callback boundary.
    Instance(pi::Event),
    Select {
        group: Group,
        instance: pi::Handle,
    },
    SymbolWin {
        group: Group,
        win: pi::Win,
        selected: Selected,
        idle: bool,
    },
    Schedule {
        callback: Callback,
        reg: u8,
        seconds: f64,
    },
    Present {
        group: Group,
        instance: pi::Handle,
        selected: Selected,
        config: F,
    },
    Observe {
        group: Group,
        cell: X,
    },
    /// Capture this returned gate identity after all inline join callbacks.
    Returned {
        group: Group,
        instance: pi::Handle,
        gate: Option<pi::Handle>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Skipped,
    Capacity,
    State,
    Scope,
    Referenced,
    Owner(pi::Error),
    Marks(MarkError),
}
impl From<pi::Error> for Error {
    fn from(e: pi::Error) -> Self {
        Self::Owner(e)
    }
}
impl From<MarkError> for Error {
    fn from(e: MarkError) -> Self {
        Self::Marks(e)
    }
}
pub trait Owner<const B: usize>: cell::InstanceStore {
    fn create(
        &mut self,
        r: u8,
        k: &Key<B>,
        w: pi::Win,
        p: Option<u8>,
    ) -> Result<pi::Scope, pi::Error>;
    fn next(&mut self, s: pi::Scope) -> Result<Option<pi::Event>, pi::Error>;
    fn gate(&mut self, h: pi::Handle) -> Result<pi::Scope, pi::Error>;
    fn show(&mut self, h: pi::Handle) -> Result<pi::Scope, pi::Error>;
    fn max_duration(&self, r: u8) -> Result<f64, pi::Error>;
}
impl<
    const N: usize,
    const K: usize,
    const V: usize,
    const C: usize,
    const B: usize,
    const R: usize,
    const Q: usize,
> Owner<B> for pi::Instances<N, K, V, C, B, R, Q>
{
    fn create(
        &mut self,
        r: u8,
        k: &Key<B>,
        w: pi::Win,
        p: Option<u8>,
    ) -> Result<pi::Scope, pi::Error> {
        self.begin_create(r, k, w, p)
    }
    fn next(&mut self, s: pi::Scope) -> Result<Option<pi::Event>, pi::Error> {
        self.next_event(s)
    }
    fn gate(&mut self, h: pi::Handle) -> Result<pi::Scope, pi::Error> {
        self.begin_gate(h)
    }
    fn show(&mut self, h: pi::Handle) -> Result<pi::Scope, pi::Error> {
        self.begin_show(h)
    }
    fn max_duration(&self, r: u8) -> Result<f64, pi::Error> {
        self.max_duration(r)
    }
}
/// Concrete body configuration; shared Kc.start never invents animation names
/// for Tween classes. Cell identity and body dispatch remain strongly typed.
pub trait StartBody: Copy {
    fn duration(self) -> Result<cell::Duration, Error>;
}
impl StartBody for cell::Config {
    fn duration(self) -> Result<cell::Duration, Error> {
        Ok(self.duration)
    }
}
impl StartBody for crate::renderer_admission::Registration {
    fn duration(self) -> Result<cell::Duration, Error> {
        if matches!(
            self.spec().kind,
            crate::renderer_admission::Kind::Animation { .. }
        ) {
            return crate::cell_presentation::animation_config(self)
                .map(|c| c.duration)
                .map_err(|_| Error::Input);
        }
        use crate::symbol_tween::Duration;
        Ok(
            match crate::symbol_tween::registration(self)
                .map_err(|_| Error::Input)?
                .duration
            {
                Duration::Undefined => cell::Duration::Undefined,
                Duration::Null => cell::Duration::Null,
                Duration::Seconds(v) => cell::Duration::Seconds(v),
            },
        )
    }
}
const JOIN: u8 = 1;
const FINISHING: u8 = 2;
const FINISHED: u8 = 4;
const RETURNED: u8 = 8;
const GATE_PENDING: u8 = 16;
#[derive(Clone, Copy)]
struct State {
    id: Group,
    instance: Option<pi::Handle>,
    reg: u8,
    remaining: u8,
    flags: u8,
    override_duration: Option<f64>,
}
#[derive(Clone, Copy)]
struct Child<X> {
    group: Group,
    cell: Option<X>,
    done: bool,
}
#[derive(Clone, Copy)]
enum Op<X> {
    Start,
    Done(X),
    GateTimer,
    Cleanup(u8),
}
#[derive(Clone, Copy)]
struct Call<X, F> {
    scope: Scope,
    group: Group,
    op: Op<X>,
    stage: u8,
    owner: Option<pi::Scope>,
    config: Option<F>,
    phase: Option<u8>,
}
// Large frozen selections stay in their arena slot across resumptions. Timer
// and future callbacks copy only Call's small continuation header.
struct SelectionFrame {
    selected: [Selected; 25],
    children: [u16; 25],
    len: usize,
    at: usize,
    selection_ready: bool,
    receipt: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub instance: Option<pi::Handle>,
    pub remaining: u8,
    pub finished: bool,
    pub returned: bool,
    pub gate_pending: bool,
}
pub struct Starts<
    const G: usize,
    const D: usize,
    const C: usize = 16,
    X = cell::Cell,
    F = cell::Config,
> {
    groups: [Option<State>; G],
    children: [Option<Child<X>>; D],
    calls: [Option<Call<X, F>>; C],
    selections: [Option<SelectionFrame>; C],
    len: usize,
    next_group: u32,
    next_scope: u32,
}
impl<const G: usize, const D: usize, const C: usize, X: Copy + Eq, F: StartBody>
    Starts<G, D, C, X, F>
{
    pub fn initialize(s: &mut MaybeUninit<Self>) -> Result<&mut Self, Error> {
        if G == 0 || D > u16::MAX as usize || C < 2 {
            return Err(Error::Capacity);
        }
        let p = s.as_mut_ptr();
        unsafe {
            for i in 0..G {
                core::ptr::addr_of_mut!((*p).groups)
                    .cast::<Option<State>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).selections)
                    .cast::<Option<SelectionFrame>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..D {
                core::ptr::addr_of_mut!((*p).children)
                    .cast::<Option<Child<X>>>()
                    .add(i)
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).calls)
                    .cast::<Option<Call<X, F>>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).len).write(0);
            core::ptr::addr_of_mut!((*p).next_group).write(1);
            core::ptr::addr_of_mut!((*p).next_scope).write(1);
            Ok(&mut *p)
        }
    }
    fn reserve(&self) -> Result<(), Error> {
        if self.len == C || self.next_scope == u32::MAX {
            Err(Error::Capacity)
        } else {
            Ok(())
        }
    }
    fn group(&self, g: Group) -> Result<usize, Error> {
        self.groups
            .iter()
            .position(|e| e.is_some_and(|e| e.id == g))
            .ok_or(Error::State)
    }
    fn push(&mut self, g: Group, op: Op<X>) -> Scope {
        let s = Scope(self.next_scope);
        self.next_scope += 1;
        self.calls[self.len] = Some(Call {
            scope: s,
            group: g,
            op,
            stage: 0,
            owner: None,
            config: None,
            phase: None,
        });
        self.len += 1;
        s
    }
    pub fn begin_start<const B: usize>(
        &mut self,
        o: &mut impl Owner<B>,
        r: u8,
        k: &Key<B>,
        w: pi::Win,
        p: Option<u8>,
        config: F,
    ) -> Result<(Group, Scope), Error> {
        self.reserve()?;
        if self.next_group == u32::MAX {
            return Err(Error::Capacity);
        }
        let i = self
            .groups
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let d = match config.duration()? {
            cell::Duration::Seconds(v) if v.is_finite() && v >= 0. => Some(v),
            cell::Duration::Undefined | cell::Duration::Null => None,
            _ => return Err(Error::Input),
        };
        if o.config(r)?.duration != d {
            return Err(Error::Input);
        }
        let owner = o.create(r, k, w, p)?;
        let g = Group(self.next_group);
        self.next_group += 1;
        self.groups[i] = Some(State {
            id: g,
            instance: None,
            reg: r,
            remaining: 0,
            flags: 0,
            override_duration: d,
        });
        let s = self.push(g, Op::Start);
        let c = self.calls[self.len - 1].as_mut().unwrap();
        c.owner = Some(owner);
        c.config = Some(config);
        c.phase = p;
        self.selections[self.len - 1] = Some(SelectionFrame {
            selected: [EMPTY; 25],
            children: [0; 25],
            len: 0,
            at: 0,
            selection_ready: false,
            receipt: false,
        });
        Ok((g, s))
    }
    pub fn current_call(&self) -> Option<Scope> {
        self.len
            .checked_sub(1)
            .and_then(|i| self.calls[i].map(|c| c.scope))
    }
    pub fn select_result(&mut self, s: Scope, cells: &[Selected]) -> Result<(), Error> {
        if self.current_call() != Some(s) {
            return Err(Error::Scope);
        }
        let at = self.len - 1;
        let c = self.calls[at].unwrap();
        if !matches!(c.op, Op::Start)
            || c.stage != 1
            || self.selections[at].as_ref().unwrap().selection_ready
        {
            return Err(Error::State);
        }
        if cells.len() > 25 || self.children.iter().filter(|c| c.is_none()).count() < cells.len() {
            return Err(Error::Capacity);
        }
        for (i, e) in cells.iter().enumerate() {
            if e.symbol.0 == 0
                || e.position >= 25
                || !e.delay.is_finite()
                || e.delay < 0.
                || cells[..i]
                    .iter()
                    .any(|p| p.symbol == e.symbol || p.position == e.position)
            {
                return Err(Error::Input);
            }
        }
        let v = self.selections[at].as_mut().unwrap();
        v.len = cells.len();
        for (i, &e) in cells.iter().enumerate() {
            let slot = self.children.iter().position(Option::is_none).unwrap();
            self.children[slot] = Some(Child {
                group: c.group,
                cell: None,
                done: false,
            });
            v.selected[i] = e;
            v.children[i] = slot as u16
        }
        v.selection_ready = true;
        let gi = self.group(c.group)?;
        self.groups[gi].as_mut().unwrap().remaining = cells.len() as u8;
        Ok(())
    }
    pub fn presented_result(&mut self, s: Scope, cell: X) -> Result<(), Error> {
        if self.current_call() != Some(s) {
            return Err(Error::Scope);
        }
        let at = self.len - 1;
        let c = self.calls[at].unwrap();
        if !matches!(c.op, Op::Start) || c.stage != 5 {
            return Err(Error::State);
        }
        let v = self.selections[at].as_mut().unwrap();
        if v.receipt {
            return Err(Error::State);
        }
        if self.children.iter().flatten().any(|v| v.cell == Some(cell)) {
            return Err(Error::Input);
        }
        self.children[v.children[v.at] as usize]
            .as_mut()
            .unwrap()
            .cell = Some(cell);
        v.receipt = true;
        Ok(())
    }
    pub fn begin_cell_done(&mut self, cell: X) -> Result<Option<Scope>, Error> {
        let Some(g) = self
            .children
            .iter()
            .flatten()
            .find(|c| c.cell == Some(cell))
            .map(|c| c.group)
        else {
            return Ok(None);
        };
        self.reserve()?;
        Ok(Some(self.push(g, Op::Done(cell))))
    }
    pub fn begin_timer(&mut self, callback: Callback) -> Result<Option<Scope>, Error> {
        let (g, op) = match callback {
            Callback::Column(c) if c < 5 => (Group(0), Op::Cleanup(c)),
            Callback::Column(_) => return Err(Error::Input),
            Callback::Gate(g) => {
                if self.group(g).is_err() {
                    return Ok(None);
                }
                (g, Op::GateTimer)
            }
        };
        self.reserve()?;
        Ok(Some(self.push(g, op)))
    }
    fn finish<const B: usize>(&mut self, at: usize, o: &mut impl Owner<B>) -> Result<(), Error> {
        let c = self.calls[at].unwrap();
        let gi = self.group(c.group)?;
        let g = self.groups[gi].as_mut().unwrap();
        if g.flags & (FINISHING | FINISHED) != 0 {
            return Ok(());
        }
        g.flags |= FINISHING;
        let h = g.instance.ok_or(Error::State)?;
        self.calls[at].as_mut().unwrap().stage = 20;
        if g.override_duration.is_none() {
            self.calls[at].as_mut().unwrap().owner = Some(o.gate(h)?)
        }
        Ok(())
    }
    pub fn next_event<const B: usize, const O: usize, const T: usize>(
        &mut self,
        s: Scope,
        o: &mut impl Owner<B>,
        marks: &mut Marks<O, T>,
    ) -> Result<Option<Event<X, F>>, Error> {
        if self.current_call() != Some(s) {
            return Err(Error::Scope);
        }
        loop {
            let at = self.len - 1;
            let mut c = self.calls[at].unwrap();
            if let Some(owner) = c.owner {
                if let Some(e) = o.next(owner)? {
                    if let pi::Event::Created(h) = e {
                        let gi = self.group(c.group)?;
                        self.groups[gi].as_mut().unwrap().instance = Some(h);
                        o.retain(h)?
                    }
                    return Ok(Some(Event::Instance(e)));
                }
                self.calls[at].as_mut().unwrap().owner = None;
                c = self.calls[at].unwrap()
            }
            if c.stage == 20 {
                let gi = self.group(c.group)?;
                let h = self.groups[gi].unwrap().instance.unwrap();
                self.calls[at].as_mut().unwrap().stage = 21;
                self.calls[at].as_mut().unwrap().owner = Some(o.show(h)?);
                continue;
            }
            if c.stage == 21 {
                let gi = self.group(c.group)?;
                self.groups[gi].as_mut().unwrap().flags |= FINISHED;
                self.calls[at].as_mut().unwrap().stage =
                    if matches!(c.op, Op::Start) { 12 } else { 99 };
                continue;
            }
            let mut done = false;
            match c.op {
                Op::Cleanup(col) => {
                    marks.remove_column(col, crate::presentation_marks::Type::SYMBOL_WIN)?;
                    done = true
                }
                Op::GateTimer => {
                    let gi = self.group(c.group)?;
                    let g = self.groups[gi].unwrap();
                    if c.stage == 0 && g.flags & GATE_PENDING != 0 {
                        self.groups[gi].as_mut().unwrap().flags &= !GATE_PENDING;
                        self.calls[at].as_mut().unwrap().stage = 1;
                        self.calls[at].as_mut().unwrap().owner = Some(o.gate(g.instance.unwrap())?)
                    } else {
                        done = true
                    }
                }
                Op::Done(cell) => {
                    if c.stage == 0 {
                        let child = self
                            .children
                            .iter_mut()
                            .flatten()
                            .find(|v| v.cell == Some(cell))
                            .ok_or(Error::State)?;
                        if !child.done {
                            child.done = true;
                            let gi = self.group(c.group)?;
                            let g = self.groups[gi].as_mut().unwrap();
                            g.remaining = g.remaining.checked_sub(1).ok_or(Error::State)?;
                            if g.remaining == 0 && g.flags & JOIN != 0 {
                                self.finish(at, o)?;
                                continue;
                            }
                        }
                    }
                    done = true
                }
                Op::Start => {
                    let gi = self.group(c.group)?;
                    let g = self.groups[gi].unwrap();
                    let h = g.instance.ok_or(Error::State)?;
                    let v = self.selections[at].as_ref().unwrap();
                    let (len, index, selection_ready, receipt) =
                        (v.len, v.at, v.selection_ready, v.receipt);
                    match c.stage {
                        0 => {
                            self.calls[at].as_mut().unwrap().stage = 1;
                            return Ok(Some(Event::Select {
                                group: c.group,
                                instance: h,
                            }));
                        }
                        1 => {
                            if !selection_ready {
                                return Err(Error::State);
                            }
                            self.calls[at].as_mut().unwrap().stage = 2
                        }
                        2 => {
                            if index == len {
                                self.calls[at].as_mut().unwrap().stage = 6;
                                continue;
                            }
                            let selected = self.selections[at].as_ref().unwrap().selected[index];
                            let mut m = o.view(h)?.metrics;
                            m.delay = m.delay.max(selected.delay);
                            o.set_metrics(h, m)?;
                            self.calls[at].as_mut().unwrap().stage = 3;
                            if matches!(c.phase, Some(4 | 9)) {
                                return Ok(Some(Event::SymbolWin {
                                    group: c.group,
                                    win: o.view(h)?.win,
                                    selected,
                                    idle: c.phase == Some(9),
                                }));
                            }
                        }
                        3 => {
                            let selected = self.selections[at].as_ref().unwrap().selected[index];
                            marks.push(
                                selected.symbol,
                                selected.position % 5,
                                crate::presentation_marks::Type::SYMBOL_WIN,
                            )?;
                            let seconds = o.max_duration(g.reg)?;
                            self.calls[at].as_mut().unwrap().stage = 4;
                            return Ok(Some(Event::Schedule {
                                callback: Callback::Column(selected.position % 5),
                                reg: g.reg,
                                seconds,
                            }));
                        }
                        4 => {
                            self.calls[at].as_mut().unwrap().stage = 5;
                            return Ok(Some(Event::Present {
                                group: c.group,
                                instance: h,
                                selected: self.selections[at].as_ref().unwrap().selected[index],
                                config: c.config.ok_or(Error::State)?,
                            }));
                        }
                        5 => {
                            if !receipt {
                                return Err(Error::State);
                            }
                            let v = self.selections[at].as_mut().unwrap();
                            v.receipt = false;
                            v.at += 1;
                            self.calls[at].as_mut().unwrap().stage = 2
                        }
                        6 => {
                            self.calls[at].as_mut().unwrap().stage = 7;
                            if let Some(seconds) = g.override_duration {
                                if len == 0 {
                                    self.calls[at].as_mut().unwrap().owner = Some(o.gate(h)?)
                                } else {
                                    self.groups[gi].as_mut().unwrap().flags |= GATE_PENDING;
                                    return Ok(Some(Event::Schedule {
                                        callback: Callback::Gate(c.group),
                                        reg: g.reg,
                                        seconds,
                                    }));
                                }
                            }
                        }
                        7 => {
                            self.groups[gi].as_mut().unwrap().flags |= JOIN;
                            self.selections[at].as_mut().unwrap().at = 0;
                            self.calls[at].as_mut().unwrap().stage = 8;
                            if g.remaining == 0 {
                                self.finish(at, o)?
                            }
                        }
                        8 => {
                            if index < len {
                                let slot = self.selections[at].as_ref().unwrap().children[index];
                                let child = self.children[slot as usize].unwrap();
                                self.selections[at].as_mut().unwrap().at += 1;
                                return Ok(Some(Event::Observe {
                                    group: c.group,
                                    cell: child.cell.ok_or(Error::State)?,
                                }));
                            }
                            self.calls[at].as_mut().unwrap().stage = 12
                        }
                        12 => {
                            self.groups[gi].as_mut().unwrap().flags |= RETURNED;
                            self.calls[at].as_mut().unwrap().stage = 13;
                            return Ok(Some(Event::Returned {
                                group: c.group,
                                instance: h,
                                gate: if o.view(h)?.gate_alive { Some(h) } else { None },
                            }));
                        }
                        _ => done = true,
                    }
                }
            }
            if done {
                self.calls[at] = None;
                self.selections[at] = None;
                self.len -= 1;
                return Ok(None);
            }
        }
    }
    pub fn view(&self, g: Group) -> Result<View, Error> {
        let v = self.groups[self.group(g)?].unwrap();
        Ok(View {
            instance: v.instance,
            remaining: v.remaining,
            finished: v.flags & FINISHED != 0,
            returned: v.flags & RETURNED != 0,
            gate_pending: v.flags & GATE_PENDING != 0,
        })
    }
    pub fn release<const B: usize>(
        &mut self,
        g: Group,
        o: &mut impl Owner<B>,
    ) -> Result<(), Error> {
        let i = self.group(g)?;
        let v = self.groups[i].unwrap();
        if v.flags & (RETURNED | FINISHED) != (RETURNED | FINISHED)
            || v.flags & GATE_PENDING != 0
            || self.calls[..self.len]
                .iter()
                .flatten()
                .any(|c| c.group == g)
        {
            return Err(Error::Referenced);
        }
        o.unretain(v.instance.unwrap())?;
        for c in &mut self.children {
            if c.is_some_and(|c| c.group == g) {
                *c = None
            }
        }
        self.groups[i] = None;
        Ok(())
    }
}

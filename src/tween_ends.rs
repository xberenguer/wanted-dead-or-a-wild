//! xd.end's after-Show continuation. Grid leases and actual target futures are
//! caller-owned; traversal is live, row-major, masked, and never deduplicated.
use crate::{
    animation_presentation::InstanceStore, presentation_instances as pi,
    renderer_admission::Registration, symbol_animation::Symbol, symbol_tween,
    tween_presentation::Cell,
};
use core::mem::MaybeUninit;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End(u32);
impl End {
    pub fn value(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
/// Identity of the actual phase-selected, center-resized grid. Preserve this
/// grid even if a model property is replaced; read its cells live at Read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid(pub u32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Capture getSymbolGrid(instance.phase).getCenterResized(5,5,null) now,
    /// then calculate ALL mask delays before returning grid_result. Even a
    /// zero random coefficient consumes one visual sample per selected cell.
    Select {
        end: End,
        instance: pi::Handle,
        registration: Registration,
        phase: Option<u8>,
        mask: u32,
    },
    Read {
        end: End,
        grid: Grid,
        position: u8,
    },
    /// Call the actual begin_end_cell and drain its return before cell_return.
    Present {
        end: End,
        instance: pi::Handle,
        registration: Registration,
        win: pi::Win,
        symbol: Symbol,
        position: u8,
        delay: f64,
    },
    /// Subscribe to the RAW actual end-cell future, after collecting all cells.
    Observe {
        end: End,
        cell: Cell,
    },
    Instance(pi::Event),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Scope,
    Referenced,
    Owner(pi::Error),
}
impl From<pi::Error> for Error {
    fn from(e: pi::Error) -> Self {
        Self::Owner(e)
    }
}
pub trait Owner: InstanceStore {
    fn complete(&mut self, h: pi::Handle) -> Result<pi::Scope, pi::Error>;
    fn next(&mut self, s: pi::Scope) -> Result<Option<pi::Event>, pi::Error>;
}
impl<
    const N: usize,
    const K: usize,
    const V: usize,
    const C: usize,
    const B: usize,
    const R: usize,
    const Q: usize,
> Owner for pi::Instances<N, K, V, C, B, R, Q>
{
    fn complete(&mut self, h: pi::Handle) -> Result<pi::Scope, pi::Error> {
        self.begin_complete(h)
    }
    fn next(&mut self, s: pi::Scope) -> Result<Option<pi::Event>, pi::Error> {
        self.next_event(s)
    }
}
#[derive(Clone, Copy)]
struct Record {
    id: End,
    instance: pi::Handle,
    registration: Registration,
    win: pi::Win,
    mask: u32,
    grid: Option<Grid>,
    grid_replied: bool,
    read: Option<Option<(Symbol, f64)>>,
    cells: [Cell; 25],
    len: u8,
    pending: u32,
    observed: u32,
    armed: bool,
    finished: bool,
}
#[derive(Clone, Copy)]
struct Call {
    id: Scope,
    end: End,
    stage: u8,
    position: u8,
    at: u8,
    body: bool,
    owner: Option<pi::Scope>,
}
pub struct Ends<const N: usize, const C: usize = 16> {
    records: [Option<Record>; N],
    calls: [Option<Call>; C],
    depth: usize,
    next_end: u32,
    next_scope: u32,
}
impl<const N: usize, const C: usize> Ends<N, C> {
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
                    .write(None)
            }
            for i in 0..C {
                core::ptr::addr_of_mut!((*p).calls)
                    .cast::<Option<Call>>()
                    .add(i)
                    .write(None)
            }
            core::ptr::addr_of_mut!((*p).depth).write(0);
            core::ptr::addr_of_mut!((*p).next_end).write(1);
            core::ptr::addr_of_mut!((*p).next_scope).write(1);
            Ok(&mut *p)
        }
    }
    fn slot(&self, e: End) -> Result<usize, Error> {
        self.records
            .iter()
            .position(|r| r.is_some_and(|r| r.id == e))
            .ok_or(Error::State)
    }
    fn reserve(&self) -> Result<(), Error> {
        if self.depth == C || self.next_scope == u32::MAX {
            Err(Error::Capacity)
        } else {
            Ok(())
        }
    }
    fn push(&mut self, e: End, body: bool) -> Scope {
        let id = Scope(self.next_scope);
        self.next_scope += 1;
        self.calls[self.depth] = Some(Call {
            id,
            end: e,
            stage: if body { 0 } else { 6 },
            position: 0,
            at: 0,
            body,
            owner: None,
        });
        self.depth += 1;
        id
    }
    /// Call only at the shared owner's EndBody event, after actual Show. The
    /// mask/win are the original end argument, not a new current-map lookup.
    pub fn begin_body(
        &mut self,
        o: &mut impl Owner,
        h: pi::Handle,
        r: Registration,
        w: pi::Win,
        mask: u32,
    ) -> Result<(End, Scope), Error> {
        self.reserve()?;
        if mask & !((1 << 25) - 1) != 0 || symbol_tween::registration(r).is_err() {
            return Err(Error::Input);
        }
        let v = o.view(h)?;
        if v.reg != r.index() || !v.shown || v.mapped || v.gate_alive || v.end_waiting {
            return Err(Error::Input);
        }
        let i = self
            .records
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Capacity)?;
        let next = self.next_end.checked_add(1).ok_or(Error::Capacity)?;
        o.retain(h)?;
        let id = End(self.next_end);
        self.next_end = next;
        self.records[i] = Some(Record {
            id,
            instance: h,
            registration: r,
            win: w,
            mask,
            grid: None,
            grid_replied: false,
            read: None,
            cells: [Cell::EMPTY; 25],
            len: 0,
            pending: 0,
            observed: 0,
            armed: false,
            finished: false,
        });
        Ok((id, self.push(id, true)))
    }
    fn current(&self, e: End, stage: u8) -> Result<(usize, usize), Error> {
        let i = self.slot(e)?;
        let at = self.depth.checked_sub(1).ok_or(Error::State)?;
        let c = self.calls[at].ok_or(Error::State)?;
        if c.end != e || c.stage != stage || !c.body {
            return Err(Error::State);
        }
        Ok((i, at))
    }
    pub fn grid_result(&mut self, e: End, g: Grid) -> Result<(), Error> {
        let (i, _) = self.current(e, 1)?;
        let r = self.records[i].as_mut().unwrap();
        if r.grid_replied {
            return Err(Error::State);
        }
        r.grid = Some(g);
        r.grid_replied = true;
        Ok(())
    }
    /// Supply the asset from the captured grid and its already-calculated
    /// delay. No symbol filter or distinct/alias suppression applies to end.
    pub fn read_result(&mut self, e: End, v: Option<(Symbol, f64)>) -> Result<(), Error> {
        let (i, _) = self.current(e, 3)?;
        if v.is_some_and(|(_, d)| !d.is_finite() || d < 0.) {
            return Err(Error::Input);
        }
        let r = self.records[i].as_mut().unwrap();
        if r.read.is_some() {
            return Err(Error::State);
        }
        r.read = Some(v);
        Ok(())
    }
    pub fn cell_return(&mut self, e: End, cell: Cell) -> Result<(), Error> {
        let (i, _) = self.current(e, 8)?;
        let r = self.records[i].as_mut().unwrap();
        if r.len == 25 || r.cells[..r.len as usize].contains(&cell) {
            return Err(Error::Input);
        }
        // Only one return is accepted for this specific suspended call.
        if r.read.is_none() {
            return Err(Error::State);
        }
        r.read = None;
        r.cells[r.len as usize] = cell;
        r.len += 1;
        Ok(())
    }
    pub fn begin_done(&mut self, e: End, cell: Cell) -> Result<Option<Scope>, Error> {
        let Ok(i) = self.slot(e) else { return Ok(None) };
        let r = self.records[i].unwrap();
        let Some(at) = r.cells[..r.len as usize].iter().position(|c| *c == cell) else {
            return Err(Error::Input);
        };
        let bit = 1 << at;
        if r.pending & bit == 0 {
            return Ok(None);
        }
        if !r.armed || r.observed & bit == 0 {
            return Err(Error::State);
        }
        self.reserve()?;
        self.records[i].as_mut().unwrap().pending &= !bit;
        Ok(Some(self.push(e, false)))
    }
    pub fn next_event(&mut self, s: Scope, o: &mut impl Owner) -> Result<Option<Event>, Error> {
        loop {
            let at = self.depth.checked_sub(1).ok_or(Error::Scope)?;
            let mut c = self.calls[at].ok_or(Error::Scope)?;
            if c.id != s {
                return Err(Error::Scope);
            }
            let i = self.slot(c.end)?;
            let r = self.records[i].unwrap();
            match c.stage {
                0 => {
                    if symbol_tween::registration(r.registration)
                        .map_err(|_| Error::Input)?
                        .end
                        .is_none()
                    {
                        c.stage = 6;
                        self.calls[at] = Some(c);
                        continue;
                    }
                    c.stage = 1;
                    self.calls[at] = Some(c);
                    return Ok(Some(Event::Select {
                        end: r.id,
                        instance: r.instance,
                        registration: r.registration,
                        phase: o.view(r.instance)?.phase,
                        mask: r.mask,
                    }));
                }
                1 => {
                    if !r.grid_replied {
                        return Err(Error::State);
                    }
                    c.stage = 2;
                    self.calls[at] = Some(c)
                }
                2 => {
                    if c.position == 25 {
                        let r = self.records[i].as_mut().unwrap();
                        r.pending = (1 << r.len) - 1;
                        r.armed = true;
                        c.stage = 4;
                        self.calls[at] = Some(c);
                        continue;
                    }
                    let position = c.position;
                    c.position += 1;
                    if r.mask & (1 << position) == 0 {
                        self.calls[at] = Some(c);
                        continue;
                    }
                    c.stage = 3;
                    self.calls[at] = Some(c);
                    return Ok(Some(Event::Read {
                        end: r.id,
                        grid: r.grid.ok_or(Error::State)?,
                        position,
                    }));
                }
                3 => {
                    let v = r.read.ok_or(Error::State)?;
                    if let Some((symbol, delay)) = v {
                        c.stage = 8;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Present {
                            end: r.id,
                            instance: r.instance,
                            registration: r.registration,
                            win: r.win,
                            symbol,
                            position: c.position - 1,
                            delay,
                        }));
                    }
                    self.records[i].as_mut().unwrap().read = None;
                    c.stage = 2;
                    self.calls[at] = Some(c)
                }
                8 => {
                    if r.read.is_some() {
                        return Err(Error::State);
                    }
                    c.stage = 2;
                    self.calls[at] = Some(c)
                }
                4 => {
                    if c.at < r.len {
                        let cell = r.cells[c.at as usize];
                        self.records[i].as_mut().unwrap().observed |= 1 << c.at;
                        c.at += 1;
                        self.calls[at] = Some(c);
                        return Ok(Some(Event::Observe { end: r.id, cell }));
                    }
                    c.stage = 6;
                    self.calls[at] = Some(c)
                }
                6 => {
                    if r.finished || r.pending != 0 {
                        c.stage = 9;
                        self.calls[at] = Some(c);
                        continue;
                    }
                    let completion = o.complete(r.instance)?;
                    self.records[i].as_mut().unwrap().finished = true;
                    c.owner = Some(completion);
                    c.stage = 7;
                    self.calls[at] = Some(c)
                }
                7 => {
                    if let Some(e) = o.next(c.owner.ok_or(Error::State)?)? {
                        return Ok(Some(Event::Instance(e)));
                    }
                    c.owner = None;
                    c.stage = 9;
                    self.calls[at] = Some(c)
                }
                _ => {
                    self.calls[at] = None;
                    self.depth -= 1;
                    return Ok(None);
                }
            }
        }
    }
    pub fn finished(&self, e: End) -> Result<bool, Error> {
        Ok(self.records[self.slot(e)?].unwrap().finished)
    }
    pub fn release(&mut self, e: End, o: &mut impl Owner) -> Result<(), Error> {
        let i = self.slot(e)?;
        let r = self.records[i].unwrap();
        if !r.finished || r.pending != 0 || self.calls.iter().flatten().any(|c| c.end == e) {
            return Err(Error::Referenced);
        }
        o.unretain(r.instance)?;
        self.records[i] = None;
        Ok(())
    }
}

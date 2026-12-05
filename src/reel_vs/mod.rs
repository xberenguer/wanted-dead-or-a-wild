//! Source-backed VS ownership reducer; native firmware integration pending. Inputs are explicit actual native
//! action/future/reset events, not recovered server actions or fabricated IDs.
pub use crate::reel_objects::{self as objects, Bindings, Handle, Retained};
pub use crate::reel_producer::{self as producer, Boundary, Hooks, NoHooks, Producer};
pub mod native;
pub mod quick_stop;
pub mod render_bridge;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Missing,
    Model,
    Producer,
    Unsupported,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementId(u32);
impl ElementId {
    pub const fn key(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayId(u32);
impl PlayId {
    pub const fn key(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchId(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub row: u8,
    pub column: u8,
    pub bottom_wins: bool,
    pub winner: u16,
    pub loser: u16,
}
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    owner: Handle,
    action: Action,
    element_slot: usize,
    existing: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Triggered {
    pub play: PlayId,
    pub element: ElementId,
    pub owner: Handle,
}
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    pub element: ElementId,
    pub from_alpha: f32,
    pub to_alpha: f32,
    pub duration: f64,
    pub linear: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub element: ElementId,
    pub owner: Handle,
    pub action: Action,
    pub delta_x: f64,
    pub delta_y: f64,
    pub holder_z: f64,
    pub attached: bool,
    pub complete: bool,
    pub disposed: bool,
    pub rate: u16,
}
#[derive(Clone, Copy, Debug)]
struct Element {
    pub id: ElementId,
    owner: Handle,
    action: Action,
    anchor_x: f64,
    anchor_y: f64,
    member: bool,
    attached: bool,
    complete: bool,
    disposed: bool,
    tracked: bool,
    order: u32,
    rate: u16,
    batch: Option<BatchId>,
    tween_done: bool,
}
#[derive(Clone, Copy, Debug)]
struct Play {
    id: PlayId,
    element: ElementId,
    done: bool,
}
/// Fixed NativePolicy scope: one result at a time, at most5 trigger calls. A
/// completed context may close, but pending old plays are never silently lost.
/// Registry/model handles and physical overlay element identities are separate.
pub struct Vs<const N: usize, const E: usize> {
    overrides: [bool; N],
    elements: [Option<Element>; E],
    plays: [Option<Play>; 5],
    run: u64,
    columns: u8,
    play_len: usize,
    next_element: u32,
    next_play: u32,
    next_batch: u32,
}
impl<const N: usize, const E: usize> Vs<N, E> {
    pub const fn new() -> Self {
        Self {
            overrides: [false; N],
            elements: [None; E],
            plays: [None; 5],
            run: 0,
            columns: 0,
            play_len: 0,
            next_element: 0,
            next_play: 0,
            next_batch: 0,
        }
    }
    pub fn begin_result(&mut self, run: u64) -> Result<(), Error> {
        if run <= self.run || self.plays.iter().flatten().any(|p| !p.done) {
            return Err(Error::State);
        }
        self.collect();
        self.run = run;
        self.columns = 0;
        self.play_len = 0;
        self.plays = [None; 5];
        Ok(())
    }
    pub fn override_duel(&self, h: Handle) -> Result<bool, Error> {
        self.overrides
            .get(usize::from(h.key() - 1))
            .copied()
            .ok_or(Error::Input)
    }
    pub fn columns(&self) -> u8 {
        self.columns
    }
    /// Literal c.forEach column marking is BEFORE activation/eager callbacks.
    /// A real original action kind mapping/position must be supplied by caller.
    pub fn prepare<const K: usize>(
        &mut self,
        m: &Retained<N, K>,
        a: Action,
        vs_kind: u8,
    ) -> Result<Plan, Error> {
        if self.run == 0
            || a.row >= 5
            || a.column >= 5
            || self.play_len == 5
            || self.columns & (1 << a.column) != 0
        {
            return Err(Error::Input);
        }
        let owner = m
            .grid()
            .at(a.column as usize, a.row as usize)
            .ok_or(Error::Missing)?;
        if m.state(owner).map_err(|_| Error::Model)?.kind != vs_kind {
            return Err(Error::Input);
        }
        // Original animator active map is keyed by animation NAME (row/side), not
        // multiplier values. A disposed entry can remain until animator reset.
        let existing = self.elements.iter().position(|e| {
            e.is_some_and(|e| {
                e.member
                    && e.owner == owner
                    && e.action.row == a.row
                    && e.action.bottom_wins == a.bottom_wins
            })
        });
        if existing.is_none()
            && self
                .elements
                .iter()
                .flatten()
                .any(|e| e.owner == owner && e.member && e.attached && !e.disposed)
        {
            return Err(Error::Unsupported);
        }
        if existing.is_some_and(|i| self.elements[i].unwrap().batch.is_some()) {
            return Err(Error::Unsupported);
        }
        let slot = existing
            .or_else(|| self.elements.iter().position(Option::is_none))
            .ok_or(Error::Capacity)?;
        self.columns |= 1 << a.column;
        Ok(Plan {
            owner,
            action: a,
            element_slot: slot,
            existing: existing.is_some(),
        })
    }
    pub fn owner(plan: Plan) -> Handle {
        plan.owner
    }
    /// Call AFTER literal activateSymbolPresentation and at actual play admission.
    /// No activity is inferred or automatically completed by this metadata peer.
    pub fn played<const K: usize>(
        &mut self,
        m: &Retained<N, K>,
        p: Plan,
        rate: u16,
    ) -> Result<Triggered, Error> {
        if self.play_len >= 5 || p.element_slot >= E {
            return Err(Error::State);
        }
        let s = m.state(p.owner).map_err(|_| Error::Model)?;
        if s.references.is_none_or(|v| v <= 0) || ![1, 5, 500].contains(&rate) {
            return Err(Error::State);
        }
        let next = self.next_play.checked_add(1).ok_or(Error::Capacity)?;
        let id = if p.existing {
            let e = self.elements[p.element_slot]
                .as_mut()
                .ok_or(Error::Missing)?;
            if !e.member || e.owner != p.owner {
                return Err(Error::State);
            }
            e.action = p.action;
            e.complete = false;
            e.tracked = true;
            e.order = next;
            e.rate = rate;
            e.id
        } else {
            if self.elements[p.element_slot].is_some() {
                return Err(Error::State);
            }
            let eid = self.next_element.checked_add(1).ok_or(Error::Capacity)?;
            self.next_element = eid;
            let id = ElementId(eid);
            self.elements[p.element_slot] = Some(Element {
                id,
                owner: p.owner,
                action: p.action,
                anchor_x: s.pose.x,
                anchor_y: s.pose.y,
                member: true,
                attached: true,
                complete: false,
                disposed: false,
                tracked: true,
                order: next,
                rate,
                batch: None,
                tween_done: false,
            });
            id
        };
        self.next_play = next;
        let play = PlayId(next);
        self.plays[self.play_len] = Some(Play {
            id: play,
            element: id,
            done: false,
        });
        self.play_len += 1;
        Ok(Triggered {
            play,
            element: id,
            owner: p.owner,
        })
    }
    /// Actual original callback: the cumulative result mask addresses CURRENT raw
    /// visibleSymbols rows0..4, even if the view now has7 rows. Do not retarget via
    /// frozen Award bindings or discard only because its holder was reused.
    pub fn completed<const K: usize>(
        &mut self,
        m: &Retained<N, K>,
        play: PlayId,
    ) -> Result<bool, Error> {
        let i = self
            .plays
            .iter()
            .position(|p| p.is_some_and(|p| p.id == play))
            .ok_or(Error::Missing)?;
        let p = self.plays[i].unwrap();
        if p.done {
            return Ok(false);
        }
        for row in 0..5 {
            for col in 0..5 {
                if self.columns & (1 << col) != 0 {
                    let h = m.grid().at(col, row).ok_or(Error::Missing)?;
                    let idx = usize::from(h.key() - 1);
                    *self.overrides.get_mut(idx).ok_or(Error::Input)? = true;
                }
            }
        }
        self.plays[i].as_mut().unwrap().done = true;
        if let Some(e) = self
            .elements
            .iter_mut()
            .flatten()
            .find(|e| e.id == p.element)
        {
            e.complete = true;
        }
        Ok(true)
    }
    pub fn set_rate(&mut self, element: ElementId, rate: u16) -> Result<(), Error> {
        if ![1, 5, 500].contains(&rate) {
            return Err(Error::Input);
        }
        self.element_mut(element)?.rate = rate;
        Ok(())
    }
    /// RR sets override=null before actual SymbolAnimator.cancel callbacks.
    pub fn before_cancel(&mut self, h: Handle) -> Result<(), Error> {
        *self
            .overrides
            .get_mut(usize::from(h.key() - 1))
            .ok_or(Error::Input)? = false;
        Ok(())
    }
    /// Native unique-holder/no-tile-peer subset has one owned Spine child. Ja
    /// clears its active map; the literal live-child removal loop is NOT a
    /// universal remove-all for arbitrary adjacent actor children. This helper
    /// must be extended with actual child-order events for full actor peers.
    /// Reset never manufactures a completion callback or releases activity.
    pub fn after_cancel(&mut self, h: Handle) {
        for e in self.elements.iter_mut().flatten().filter(|e| e.owner == h) {
            e.attached = false;
            e.member = false;
        }
        self.collect();
    }
    /// Literal zc creates a whole group of linear alpha1→0 requests then clears
    /// game.duelAnimators immediately. Caller owns actual source Tween futures.
    pub fn cleanup(
        &mut self,
        turbo: bool,
        out: &mut [Option<Tween>; 5],
    ) -> Result<Option<BatchId>, Error> {
        out.fill(None);
        let mut slots = [0usize; 5];
        let mut n = 0;
        for (i, e) in self.elements.iter().enumerate() {
            if e.is_some_and(|e| e.tracked && e.member) {
                if n == 5 {
                    return Err(Error::Capacity);
                }
                slots[n] = i;
                n += 1;
            }
        }
        if n == 0 {
            for e in self.elements.iter_mut().flatten() {
                e.tracked = false;
            }
            return Ok(None);
        }
        self.next_batch = self.next_batch.checked_add(1).ok_or(Error::Capacity)?;
        let batch = BatchId(self.next_batch);
        for i in 1..n {
            let mut j = i;
            while j > 0
                && self.elements[slots[j - 1]].unwrap().order
                    > self.elements[slots[j]].unwrap().order
            {
                slots.swap(j - 1, j);
                j -= 1;
            }
        }
        for (i, slot) in slots[..n].iter().enumerate() {
            let e = self.elements[*slot].as_mut().unwrap();
            e.batch = Some(batch);
            e.tween_done = false;
            out[i] = Some(Tween {
                element: e.id,
                from_alpha: 1.,
                to_alpha: 0.,
                duration: if turbo { 0. } else { 0.2 },
                linear: true,
            });
        }
        for e in self.elements.iter_mut().flatten() {
            e.tracked = false;
        }
        Ok(Some(batch))
    }

    /// Group disposal waits for ALL tween futures, preserving original G.ofMany.
    /// A detached/reset child can still receive its real old disposal callback.
    pub fn tween_completed(&mut self, id: ElementId) -> Result<bool, Error> {
        let batch = {
            let e = self.element_mut(id)?;
            let batch = e.batch.ok_or(Error::State)?;
            e.tween_done = true;
            batch
        };
        if self
            .elements
            .iter()
            .flatten()
            .any(|e| e.batch == Some(batch) && !e.tween_done)
        {
            return Ok(false);
        }
        for e in self
            .elements
            .iter_mut()
            .flatten()
            .filter(|e| e.batch == Some(batch))
        {
            e.attached = false;
            e.disposed = true;
            e.batch = None;
        }
        self.collect();
        Ok(true)
    }
    pub fn pose<const K: usize>(&self, m: &Retained<N, K>, id: ElementId) -> Result<Pose, Error> {
        let e = self.element(id)?;
        let s = m.state(e.owner).map_err(|_| Error::Model)?;
        Ok(Pose {
            element: id,
            owner: e.owner,
            action: e.action,
            delta_x: s.pose.x - e.anchor_x,
            delta_y: s.pose.y - e.anchor_y,
            holder_z: s.pose.z,
            attached: e.attached && s.pose.attached && s.pose.visible && !e.disposed,
            complete: e.complete,
            disposed: e.disposed,
            rate: e.rate,
        })
    }
    pub fn tracked_count(&self) -> usize {
        self.elements.iter().flatten().filter(|e| e.tracked).count()
    }
    pub fn animator_member(&self, id: ElementId) -> Result<bool, Error> {
        Ok(self.element(id)?.member)
    }
    pub fn element_count(&self) -> usize {
        self.elements.iter().flatten().count()
    }
    pub fn pending_plays(&self) -> usize {
        self.plays.iter().flatten().filter(|p| !p.done).count()
    }
    fn element(&self, id: ElementId) -> Result<&Element, Error> {
        self.elements
            .iter()
            .flatten()
            .find(|e| e.id == id)
            .ok_or(Error::Missing)
    }
    fn element_mut(&mut self, id: ElementId) -> Result<&mut Element, Error> {
        self.elements
            .iter_mut()
            .flatten()
            .find(|e| e.id == id)
            .ok_or(Error::Missing)
    }
    fn collect(&mut self) {
        for e in &mut self.elements {
            if e.is_some_and(|e| {
                e.disposed
                    && !e.member
                    && !self
                        .plays
                        .iter()
                        .flatten()
                        .any(|p| p.element == e.id && !p.done)
            }) {
                *e = None
            }
        }
    }
}
impl<const N: usize, const E: usize> Default for Vs<N, E> {
    fn default() -> Self {
        Self::new()
    }
}
/// Source reset boundary adapter. Actual peer callbacks are external; no source
/// callback is synthesized by a reset, and no generation condition is added.
pub struct ResetHooks<'a, H, const N: usize, const E: usize> {
    pub state: &'a mut Vs<N, E>,
    pub peer: &'a mut H,
}
impl<const N: usize, const K: usize, const E: usize, H: Hooks<N, K>> Hooks<N, K>
    for ResetHooks<'_, H, N, E>
{
    fn parent_written(&mut self, h: Handle, m: &mut Retained<N, K>) -> Result<(), producer::Error> {
        self.peer.parent_written(h, m)
    }
    fn at(&mut self, e: Boundary, m: &mut Retained<N, K>) -> Result<(), producer::Error> {
        if let Boundary::AnimatorCancel(h) = e {
            self.state
                .before_cancel(h)
                .map_err(|_| producer::Error::Callback)?;
            self.peer.at(e, m)?;
            self.state.after_cancel(h);
            Ok(())
        } else {
            self.peer.at(e, m)
        }
    }
}

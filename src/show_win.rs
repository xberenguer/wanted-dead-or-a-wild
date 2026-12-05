//! ReelGridRenderer.showWin's parent future, with real caller-owned actors.
//!
//! Supply registrations in the actual renderer's selected/sorted order. Start
//! and end callbacks come from those actors, never an inferred duration. The
//! Returned/observe boundary matters: a synchronously triggered future cannot
//! notify its caller until showWin has returned. This is not the registration
//! selector, symbol callback publisher, renderer or Game Award timeout bridge.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    Reveal = 0,
    React = 1,
    GridInit = 2,
    Init = 3,
    Wins = 4,
    Exit = 5,
    GridExit = 6,
    IdleGridInit = 7,
    IdleInit = 8,
    Idle = 9,
    IdleExit = 10,
    IdleGridExit = 11,
    Special = 12,
    Lock = 13,
}
impl Phase {
    pub fn ordinary(p: crate::win_sequence::Phase) -> Option<Self> {
        use crate::win_sequence::Phase as P;
        Some(match p {
            P::GridInit => Self::GridInit,
            P::Init => Self::Init,
            P::Wins => Self::Wins,
            P::Exit => Self::Exit,
            P::GridExit => Self::GridExit,
            P::IdleGridInit => Self::IdleGridInit,
            P::IdleInit => Self::IdleInit,
            P::Idle => Self::Idle,
            P::TrainMinimum | P::IdleGap => return None,
        })
    }
    pub fn whole_grid(self) -> bool {
        matches!(
            self,
            Self::GridInit | Self::GridExit | Self::IdleGridInit | Self::IdleGridExit
        )
    }
    pub fn symbol_publications(self) -> bool {
        matches!(
            self,
            Self::Reveal | Self::React | Self::Wins | Self::Idle | Self::Special | Self::Lock
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Summary {
    None,
    Individual,
    Summary,
}
impl From<crate::win_sequence::SummaryBehavior> for Summary {
    fn from(v: crate::win_sequence::SummaryBehavior) -> Self {
        match v {
            crate::win_sequence::SummaryBehavior::None => Self::None,
            crate::win_sequence::SummaryBehavior::Individual => Self::Individual,
            crate::win_sequence::SummaryBehavior::Summary => Self::Summary,
        }
    }
}
/// Opaque caller-owned registration identity; not a Haxe UID or inferred key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actor(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Start,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Callback {
    invocation: u64,
    index: u8,
    kind: Kind,
}
impl Callback {
    pub fn index(self) -> usize {
        usize::from(self.index)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Future {
    Null,
    Pending,
    Ready,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event<A = Actor> {
    /// Fire-and-forget showStickies before any registration selection work.
    Stick,
    PresentWin {
        summary: bool,
    },
    Start {
        actor: A,
        callback: Callback,
        /// Clone the win with all25 mask bits and symbol=null for grid phases.
        whole_grid: bool,
        symbol_publications: bool,
    },
    HideSymbols,
    ShowLine,
    End {
        actor: A,
        callback: Callback,
    },
    /// The actual outer B1.trigger. This is distinct from its caller observing it.
    Signal,
    ShowSymbols,
    /// The source function has returned its future; the caller may subscribe now.
    Returned,
    /// The subscribed parent future's callback. It can reenter the sequencer
    /// before this same invocation's remaining ShowSymbols side effect.
    Complete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    State,
    Callback,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Stick,
    Prefix,
    Start,
    StartReturn,
    Hide,
    Line,
    JoinStart,
    End,
    EndReturn,
    JoinEnd,
    Signal,
    Show,
    WaitEnd,
    Done,
}
pub struct Invocation<const N: usize, A = Actor> {
    id: u64,
    phase: Phase,
    summary: Summary,
    suppress_end: bool,
    stick: bool,
    actors: [A; N],
    count: usize,
    index: usize,
    required: u128,
    started: u128,
    ends: u128,
    ended: u128,
    streamed: bool,
    actor_bound: bool,
    stage: Stage,
    returned: bool,
    subscribed: bool,
    signalled: bool,
    notified: bool,
}
impl<const N: usize, A: Copy + Default> Invocation<N, A> {
    /// `id` is a unique caller-issued callback generation, separate from the
    /// captured native Award.token. Null actor starts do not join or receive end.
    pub fn new(
        id: u64,
        phase: Phase,
        summary: Summary,
        suppress_end: bool,
        stick: bool,
        actors: &[A],
    ) -> Result<Self, Error> {
        let mut out = Self::streamed(id, phase, summary, suppress_end, stick, actors.len())?;
        out.actors[..actors.len()].copy_from_slice(actors);
        out.streamed = false;
        out.actor_bound = true;
        Ok(out)
    }
    /// The containing live dispatcher supplies each actual registration only
    /// when its Start call is reached. Nested calls may sort the shared list.
    pub(crate) fn streamed(
        id: u64,
        phase: Phase,
        summary: Summary,
        suppress_end: bool,
        stick: bool,
        count: usize,
    ) -> Result<Self, Error> {
        if N == 0 || N > 128 {
            return Err(Error::Input);
        }
        if matches!(phase, Phase::Reveal | Phase::React) && count != 0 {
            return Err(Error::Input);
        }
        if count > N {
            return Err(Error::Capacity);
        }
        Ok(Self {
            id,
            phase,
            summary,
            suppress_end,
            stick,
            actors: [A::default(); N],
            count,
            index: 0,
            required: 0,
            started: 0,
            ends: 0,
            ended: 0,
            streamed: true,
            actor_bound: false,
            stage: Stage::Stick,
            returned: false,
            subscribed: false,
            signalled: false,
            notified: false,
        })
    }
    fn callback(&self, kind: Kind) -> Callback {
        Callback {
            invocation: self.id,
            index: self.index as u8,
            kind,
        }
    }
    fn check(&self, c: Callback, kind: Kind) -> Result<u128, Error> {
        if c.invocation != self.id || c.kind != kind || c.index() >= self.count {
            return Err(Error::Callback);
        }
        Ok(1 << c.index)
    }
    pub(crate) fn bind_actor(&mut self, c: Callback, actor: A) -> Result<(), Error> {
        self.check(c, Kind::Start)?;
        if !self.streamed
            || self.actor_bound
            || self.stage != Stage::StartReturn
            || c.index() != self.index
        {
            return Err(Error::State);
        }
        self.actors[self.index] = actor;
        self.actor_bound = true;
        Ok(())
    }
    pub fn start_return(&mut self, c: Callback, future: Future) -> Result<(), Error> {
        let bit = self.check(c, Kind::Start)?;
        if self.stage != Stage::StartReturn || c.index() != self.index || !self.actor_bound {
            return Err(Error::State);
        }
        if future != Future::Null {
            self.required |= bit;
        }
        if future == Future::Ready {
            self.started |= bit;
        }
        self.index += 1;
        self.stage = Stage::Start;
        Ok(())
    }
    pub fn start_ready(&mut self, c: Callback) -> Result<bool, Error> {
        let bit = self.check(c, Kind::Start)?;
        if self.required & bit == 0 {
            return Err(Error::Callback);
        }
        let changed = self.started & bit == 0;
        self.started |= bit;
        Ok(changed)
    }
    pub fn end_return(&mut self, c: Callback, future: Future) -> Result<(), Error> {
        let bit = self.check(c, Kind::End)?;
        if self.stage != Stage::EndReturn || c.index() != self.index {
            return Err(Error::State);
        }
        if future != Future::Null {
            self.ends |= bit;
        }
        if future == Future::Ready {
            self.ended |= bit;
        }
        self.index += 1;
        self.stage = Stage::End;
        Ok(())
    }
    pub fn end_ready(&mut self, c: Callback) -> Result<bool, Error> {
        let bit = self.check(c, Kind::End)?;
        if self.ends & bit == 0 {
            return Err(Error::Callback);
        }
        let changed = self.ended & bit == 0;
        self.ended |= bit;
        Ok(changed)
    }
    pub fn begin_observe(&mut self) -> Result<(), Error> {
        if !self.returned || self.subscribed {
            return Err(Error::State);
        }
        self.subscribed = true;
        Ok(())
    }
    pub fn signalled(&self) -> bool {
        self.signalled
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn returned(&self) -> bool {
        self.returned
    }
    pub fn completed(&self) -> bool {
        self.notified
    }
    /// The original returned array retains selected actor order, independent of
    /// callback completion order, and excludes only null start futures.
    pub fn result_actor(&self, index: usize) -> Option<A> {
        if !self.signalled {
            return None;
        }
        (0..self.count)
            .filter(|&i| self.required & (1 << i) != 0)
            .nth(index)
            .map(|i| self.actors[i])
    }
    /// Resume after each actual callback and after handling every yielded event.
    /// No event or draw invents a timer completion. Start/End return boundaries
    /// suspend this invocation until its matching actual call returns.
    pub fn next_event(&mut self) -> Option<Event<A>> {
        loop {
            if self.signalled && self.subscribed && !self.notified {
                self.notified = true;
                return Some(Event::Complete);
            }
            match self.stage {
                Stage::Stick => {
                    self.stage = Stage::Prefix;
                    if self.stick {
                        return Some(Event::Stick);
                    }
                }
                Stage::Prefix => {
                    if self.count == 0 {
                        self.stage = Stage::Signal;
                        continue;
                    }
                    self.stage = Stage::Start;
                    if self.phase == Phase::Wins && self.summary != Summary::Individual {
                        return Some(Event::PresentWin {
                            summary: self.summary == Summary::Summary,
                        });
                    }
                }
                Stage::Start => {
                    if self.index == self.count {
                        self.stage = if self.required == 0 {
                            Stage::Signal
                        } else {
                            Stage::Hide
                        };
                        continue;
                    }
                    self.stage = Stage::StartReturn;
                    self.actor_bound = !self.streamed;
                    return Some(Event::Start {
                        actor: self.actors[self.index],
                        callback: self.callback(Kind::Start),
                        whole_grid: self.phase.whole_grid(),
                        symbol_publications: self.phase.symbol_publications(),
                    });
                }
                Stage::StartReturn | Stage::EndReturn => return None,
                Stage::Hide => {
                    self.stage = Stage::Line;
                    return Some(Event::HideSymbols);
                }
                Stage::Line => {
                    self.stage = Stage::JoinStart;
                    if self.phase == Phase::Wins && self.summary != Summary::Summary {
                        return Some(Event::ShowLine);
                    }
                }
                Stage::JoinStart => {
                    if self.started != self.required {
                        if !self.returned {
                            self.returned = true;
                            return Some(Event::Returned);
                        }
                        return None;
                    }
                    self.index = 0;
                    self.stage = if self.suppress_end {
                        Stage::Signal
                    } else {
                        Stage::End
                    };
                }
                Stage::End => {
                    while self.index < self.count && self.required & (1 << self.index) == 0 {
                        self.index += 1;
                    }
                    if self.index == self.count {
                        self.stage = Stage::JoinEnd;
                        continue;
                    }
                    self.stage = Stage::EndReturn;
                    return Some(Event::End {
                        actor: self.actors[self.index],
                        callback: self.callback(Kind::End),
                    });
                }
                Stage::JoinEnd => {
                    self.stage = if self.phase == Phase::Idle && self.ends != self.ended {
                        Stage::Show
                    } else {
                        Stage::Signal
                    };
                }
                Stage::Signal => {
                    self.signalled = true;
                    self.stage = if self.required == 0 {
                        Stage::Done
                    } else {
                        Stage::Show
                    };
                    return Some(Event::Signal);
                }
                Stage::Show => {
                    self.stage =
                        if self.phase == Phase::Idle && !self.suppress_end && !self.signalled {
                            Stage::WaitEnd
                        } else {
                            Stage::Done
                        };
                    return Some(Event::ShowSymbols);
                }
                Stage::WaitEnd => {
                    if self.ends == self.ended {
                        // ShowSymbols already happened while waiting for ends.
                        self.stage = Stage::Done;
                        self.signalled = true;
                        return Some(Event::Signal);
                    }
                    if !self.returned {
                        self.returned = true;
                        return Some(Event::Returned);
                    }
                    return None;
                }
                Stage::Done => {
                    if !self.returned {
                        self.returned = true;
                        return Some(Event::Returned);
                    }
                    return None;
                }
            }
        }
    }
}

//! Original shared phase-list traversal connected to actual Show parent gates.
//! Registrations are fetched at each call, not frozen before nested callbacks.
//! Per-cell admission stays at the actual Kc Select boundary; live flags/grids
//! are supplied then. Bodies, owner clocks/drawing and Game continuation remain
//! the containing scene's responsibility.
use crate::{
    renderer_admission::{
        self as admission, Admission, Catalog, Context, Cursor, Dispatcher, Grids, Phase,
        Registration,
    },
    show_win::{self as parent, Callback, Future},
    win_run::{self, Run, Step, Win},
    win_sequence::{Command, SummaryBehavior},
};

#[derive(Debug, PartialEq)]
pub enum Error {
    Input,
    State,
    Owner,
    Admission(admission::Error),
    Parent(parent::Error),
    Run(win_run::Error),
    Selection(crate::animation_starts::Error),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Start {
        registration: Registration,
        callback: Callback,
        win: Win,
        position: Option<[u8; 2]>,
        symbol_publications: bool,
    },
    End {
        registration: Registration,
        callback: Callback,
    },
    /// Every original non-Start/End side effect, return and callback boundary.
    Parent(parent::Event<Registration>),
}
pub struct Show<const N: usize> {
    renderer: u64,
    inner: win_run::Show<N, Registration>,
    phase: Phase,
    summary: SummaryBehavior,
    input: admission::Win,
    cursor: Option<Cursor>,
    stick_pending: bool,
    starting: Option<(Registration, Callback)>,
}
pub struct Renderer {
    id: u64,
    dispatcher: Dispatcher,
}
impl Renderer {
    /// IDs identify this native renderer arena, not a Haxe UID. Supply unique
    /// renderer IDs and globally unique invocation generations across arenas.
    pub fn new(id: u64, catalog: Catalog) -> Result<Self, Error> {
        Ok(Self {
            id,
            dispatcher: Dispatcher::new(catalog).map_err(Error::Admission)?,
        })
    }
    pub fn phase_len(&self, phase: Phase) -> usize {
        self.dispatcher.phase_len(phase)
    }
    pub fn begin<const N: usize>(
        &self,
        invocation_id: u64,
        step: Step,
        position: Option<[u8; 2]>,
        stick: bool,
    ) -> Result<Show<N>, Error> {
        let Command::Show { phase, summary, .. } = step.command else {
            return Err(Error::Input);
        };
        let phase = Phase::ordinary(phase).ok_or(Error::Input)?;
        let inner: win_run::Show<N, Registration> = step
            .show_streamed(invocation_id, stick, self.dispatcher.phase_len(phase))
            .map_err(Error::Run)?;
        let input = admission::Win::native(&inner.win(), position);
        if input.mask & !((1 << 25) - 1) != 0 {
            return Err(Error::Admission(admission::Error::Mask));
        }
        Ok(Show {
            renderer: self.id,
            inner,
            phase,
            summary,
            input,
            cursor: None,
            stick_pending: stick,
            starting: None,
        })
    }
    fn check<const N: usize>(&self, show: &Show<N>) -> Result<(), Error> {
        if show.renderer != self.id {
            return Err(Error::Owner);
        }
        Ok(())
    }
    pub fn next<const N: usize>(&mut self, show: &mut Show<N>) -> Result<Option<Event>, Error> {
        self.check(show)?;
        if show.cursor.is_none() {
            // In original showWin, showStickies precedes phase-list selection /
            // in-place sort. Let that real call and its reentrancy finish first.
            if show.stick_pending {
                if show.inner.parent.next_event() != Some(parent::Event::Stick) {
                    return Err(Error::State);
                }
                show.stick_pending = false;
                return Ok(Some(Event::Parent(parent::Event::Stick)));
            }
            show.cursor = Some(
                self.dispatcher
                    .begin(show.phase, show.summary, show.input)
                    .map_err(Error::Admission)?,
            );
        }
        let Some(event) = show.inner.parent.next_event() else {
            return Ok(None);
        };
        Ok(Some(match event {
            parent::Event::Start {
                callback,
                symbol_publications,
                ..
            } => {
                let cursor = show.cursor.as_mut().ok_or(Error::State)?;
                let registration = self.dispatcher.next(cursor).ok_or(Error::State)?;
                show.inner
                    .parent
                    .bind_actor(callback, registration)
                    .map_err(Error::Parent)?;
                show.starting = Some((registration, callback));
                let mut win = show.inner.win();
                win.mask = cursor.win.mask;
                win.symbol = cursor.win.symbol;
                Event::Start {
                    registration,
                    callback,
                    win,
                    position: cursor.win.position,
                    symbol_publications,
                }
            }
            parent::Event::End { actor, callback } => Event::End {
                registration: actor,
                callback,
            },
            other => Event::Parent(other),
        }))
    }
    /// Text/line/action callers use this at their source pre-construction
    /// filter. Symbol/tween callers must wait for the actual Select event after
    /// instance construction/replacement; an empty cell selection still starts.
    pub fn admit<const N: usize>(
        &self,
        show: &Show<N>,
        context: Context,
        grids: &Grids<'_>,
    ) -> Result<Admission, Error> {
        self.check(show)?;
        let (registration, _) = show.starting.ok_or(Error::State)?;
        Ok(self.dispatcher.admit(
            registration,
            show.cursor.as_ref().ok_or(Error::State)?,
            context,
            grids,
        ))
    }
    pub fn select_animation<const N: usize>(
        &self,
        show: &Show<N>,
        context: Context,
        grids: &Grids<'_>,
        sample: impl FnMut() -> f64,
    ) -> Result<crate::animation_starts::Selection, Error> {
        self.check(show)?;
        let (registration, _) = show.starting.ok_or(Error::State)?;
        crate::animation_starts::select(
            &self.dispatcher,
            registration,
            show.cursor.as_ref().ok_or(Error::State)?,
            context,
            grids,
            sample,
        )
        .map_err(Error::Selection)
    }
}
impl<const N: usize> Show<N> {
    pub fn win(&self) -> Win {
        self.inner.win()
    }
    pub fn start_return(&mut self, callback: Callback, future: Future) -> Result<(), Error> {
        if self
            .starting
            .is_none_or(|(_, expected)| expected != callback)
        {
            return Err(Error::State);
        }
        self.inner
            .parent
            .start_return(callback, future)
            .map_err(Error::Parent)?;
        self.starting = None;
        Ok(())
    }
    pub fn start_ready(&mut self, callback: Callback) -> Result<bool, Error> {
        self.inner
            .parent
            .start_ready(callback)
            .map_err(Error::Parent)
    }
    pub fn end_return(&mut self, callback: Callback, future: Future) -> Result<(), Error> {
        self.inner
            .parent
            .end_return(callback, future)
            .map_err(Error::Parent)
    }
    pub fn end_ready(&mut self, callback: Callback) -> Result<bool, Error> {
        self.inner.parent.end_ready(callback).map_err(Error::Parent)
    }
    pub fn begin_observe(&mut self) -> Result<(), Error> {
        self.inner.parent.begin_observe().map_err(Error::Parent)
    }
    pub fn result_registration(&self, index: usize) -> Option<Registration> {
        self.inner.parent.result_actor(index)
    }
    pub fn resolve(&mut self, run: &mut Run) -> Result<(), Error> {
        self.inner.resolve(run).map_err(Error::Run)
    }
    pub fn completed(&self) -> bool {
        self.inner.parent.completed()
    }
}

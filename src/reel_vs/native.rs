//! Connected native Base/Train backing + Base VS ownership producer. Native
//! Sequence events are observed, never retimed or used to alter payment/RNG.
//! Fade future endpoints use the existing native Fade clock as explicit local
//! policy; the pure Vs reducer itself only accepts actual supplied completions.
use super::*;
use crate::game::{Game, Mode, Phase};
#[derive(Clone, Copy, Debug)]
enum Pending {
    Start { index: u8, rate: u16 },
    Complete(u8),
    Rate { index: u8, rate: u16 },
}
#[derive(Clone, Copy, Debug)]
pub struct Award {
    pub token: u64,
    pub bindings: Bindings,
    pub landed: producer::Grid,
    pub total: u64,
    pub vs_columns: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub element: ElementId,
    pub dx_world: f64,
    pub dy_world: f64,
    pub attached: bool,
    pub action: Action,
}
pub struct Session<const N: usize, const E: usize> {
    pub producer: Producer,
    pub vs: Vs<N, E>,
    valid: bool,
    run: u64,
    phase: Phase,
    since: Option<u32>,
    landed: producer::Grid,
    last_now: u32,
    last_traversal: u64,
    pending: [Option<Pending>; 16],
    pending_len: usize,
    count: u8,
    completed: u8,
    rate: u16,
    actions: [crate::duel::Duel; 5],
    plays: [Option<PlayId>; 5],
    elements: [Option<ElementId>; 5],
    outgoing: [Option<ElementId>; 5],
    fade_requests: [Option<Tween>; 5],
    fade_since: u32,
    fade_duration: u32,
    fade_pending: bool,
    pub award: Option<Award>,
}
impl<const N: usize, const E: usize> Session<N, E> {
    pub fn seed(m: &mut Retained<N, 17>, g: &Game, now: u32) -> Result<Self, Error> {
        if g.phase != Phase::Ready {
            return Err(Error::State);
        }
        // A new registry cannot recover prior overlay ownership from a landed grid.
        if g.duels.count != 0 || g.outgoing_duels.sequence.count != 0 || g.vs_reels != 0 {
            return Err(Error::Unsupported);
        }
        let mut producer =
            Producer::new(producer::Config::wanted_backings()).map_err(|_| Error::Producer)?;
        producer
            .seed(m, g.grid, &mut NoHooks)
            .map_err(|_| Error::Producer)?;
        Ok(Self {
            producer,
            vs: Vs::new(),
            valid: true,
            run: 0,
            phase: g.phase,
            since: None,
            landed: g.grid,
            last_now: now,
            last_traversal: 0,
            pending: [None; 16],
            pending_len: 0,
            count: 0,
            completed: 0,
            rate: 1,
            actions: [crate::duel::Duel::EMPTY; 5],
            plays: [None; 5],
            elements: [None; 5],
            outgoing: [None; 5],
            fade_requests: [None; 5],
            fade_since: 0,
            fade_duration: 0,
            fade_pending: false,
            award: None,
        })
    }
    pub fn usable(&self) -> bool {
        self.valid && !self.producer.faulted()
    }
    pub fn invalidate(&mut self) {
        self.valid = false;
    }
    pub fn token(&self) -> u64 {
        self.run
    }
    fn queue(&mut self, e: Pending) -> Result<(), Error> {
        if self.pending_len == 16 {
            return Err(Error::Capacity);
        }
        self.pending[self.pending_len] = Some(e);
        self.pending_len += 1;
        Ok(())
    }
    /// Every actual mutation, including each button/USB command and App.tick.
    /// Dispatches actual source admissions/callbacks if bindings are ready, but
    /// never ages clocks, flushes after(0), or fabricates unobserved completions.
    pub fn observe(&mut self, m: &mut Retained<N, 17>, g: &Game) -> Result<(), Error> {
        if !self.usable() {
            return Err(Error::State);
        }
        let result = self.observe_inner(m, g);
        if result.is_err() {
            self.valid = false
        }
        result
    }
    fn observe_inner(&mut self, m: &mut Retained<N, 17>, g: &Game) -> Result<(), Error> {
        if !matches!(g.mode, Mode::Base | Mode::Train) {
            return Err(Error::Unsupported);
        }
        if g.phase == Phase::Award && (g.max_win || g.last_win != g.result.total) {
            return Err(Error::Unsupported);
        }
        if g.phase == Phase::Spin && self.phase == Phase::Spin && self.since != Some(g.since) {
            return Err(Error::Unsupported);
        } // source fast-stop motion bridge still required
        if g.phase == Phase::Spin && self.phase != Phase::Spin {
            if self.producer.running() || self.pending_len != 0 || self.vs.pending_plays() != 0 {
                return Err(Error::State);
            }
            self.outgoing = self.elements;
            self.vs.cleanup(g.turbo, &mut self.fade_requests)?;
            self.fade_pending = self.fade_requests.iter().any(Option::is_some);
            self.fade_since = g.outgoing_duels.since;
            self.fade_duration = g.outgoing_duels.duration_ms;
            self.run = self.run.checked_add(1).ok_or(Error::Capacity)?;
            self.vs.begin_result(self.run)?;
            let mut hooks = ResetHooks {
                state: &mut self.vs,
                peer: &mut NoHooks,
            };
            self.producer
                .begin(m, producer::native::native_policy(g), self.run, &mut hooks)
                .map_err(|_| Error::Producer)?;
            self.since = Some(g.since);
            self.landed = g.grid;
            self.count = 0;
            self.completed = 0;
            self.rate = 1;
            self.actions = [crate::duel::Duel::EMPTY; 5];
            self.plays = [None; 5];
            self.elements = [None; 5];
            self.award = None;
        }
        if g.vs_reels != 0 && g.duels.count == 0 && matches!(g.phase, Phase::Duel | Phase::Award) {
            return Err(Error::Missing);
        }
        if g.duels.count > 0 {
            if g.duels.count > 5 || g.duels.completed > g.duels.count {
                return Err(Error::Input);
            }
            if self.count == 0 {
                if g.duels.completed != 0 {
                    return Err(Error::Missing);
                } // never infer missed start/complete history
                let mut cols = 0u8;
                for a in &g.duels.actions[..g.duels.count as usize] {
                    if a.row >= 5 || a.column >= 5 || cols & (1 << a.column) != 0 {
                        return Err(Error::Input);
                    }
                    cols |= 1 << a.column;
                }
                if cols != g.vs_reels {
                    return Err(Error::Input);
                }
                self.actions = g.duels.actions;
                self.count = g.duels.count;
                let rate = if g.turbo && self.count != 5 { 5 } else { 1 };
                self.queue(Pending::Start { index: 0, rate })?;
                self.rate = rate;
            } else if self.count != g.duels.count || self.actions != g.duels.actions {
                return Err(Error::Missing);
            }
            if g.duels.completed < self.completed || g.duels.completed > self.completed + 1 {
                return Err(Error::Missing);
            }
            if g.duels.completed > self.completed {
                let old = self.completed;
                self.queue(Pending::Complete(old))?;
                self.completed += 1;
                if self.completed < self.count {
                    let rate = if g.turbo && self.count != 5 { 5 } else { 1 };
                    self.queue(Pending::Start {
                        index: self.completed,
                        rate,
                    })?;
                    self.rate = rate;
                }
            }
            if self.completed < self.count && g.duels.rate != self.rate {
                if ![1, 5, 500].contains(&g.duels.rate) {
                    return Err(Error::Input);
                }
                self.queue(Pending::Rate {
                    index: self.completed,
                    rate: g.duels.rate,
                })?;
                self.rate = g.duels.rate;
            }
        } else if self.count != 0 && g.phase != Phase::Spin {
            return Err(Error::Missing);
        }
        self.phase = g.phase;
        self.flush(m)?;
        Ok(())
    }
    fn flush(&mut self, m: &mut Retained<N, 17>) -> Result<(), Error> {
        if self.producer.completed_token() != Some(self.run) || m.grid().height() != 5 {
            return Ok(());
        }
        while self.pending_len > 0 {
            let e = self.pending[0].take().unwrap();
            self.pending.copy_within(1..self.pending_len, 0);
            self.pending_len -= 1;
            self.pending[self.pending_len] = None;
            match e {
                Pending::Start { index, rate } => {
                    let a = self.actions[index as usize];
                    let plan = self.vs.prepare(
                        m,
                        Action {
                            row: a.row,
                            column: a.column,
                            bottom_wins: a.bottom_wins,
                            winner: a.winner,
                            loser: a.loser,
                        },
                        crate::game::VS,
                    )?;
                    let owner = Vs::<N, E>::owner(plan);
                    let mut hooks = ResetHooks {
                        state: &mut self.vs,
                        peer: &mut NoHooks,
                    };
                    self.producer
                        .activate(m, owner, true, &mut hooks)
                        .map_err(|_| Error::Producer)?;
                    let t = self.vs.played(m, plan, rate)?;
                    self.plays[index as usize] = Some(t.play);
                    self.elements[index as usize] = Some(t.element);
                }
                Pending::Complete(index) => {
                    self.vs
                        .completed(m, self.plays[index as usize].ok_or(Error::Missing)?)?;
                }
                Pending::Rate { index, rate } => self
                    .vs
                    .set_rate(self.elements[index as usize].ok_or(Error::Missing)?, rate)?,
            }
        }
        Ok(())
    }
    /// Exactly one actual >=25ms traversal token; repeated clocks are permitted,
    /// repeated tokens are not. No drawing/audio poll invokes this method.
    pub fn update(
        &mut self,
        m: &mut Retained<N, 17>,
        g: &Game,
        now: u32,
        traversal: u64,
    ) -> Result<(), Error> {
        if !self.usable() || traversal <= self.last_traversal {
            return Err(Error::State);
        }
        self.last_traversal = traversal;
        let result = self.update_inner(m, g, now);
        if result.is_err() {
            self.valid = false
        }
        result
    }
    fn update_inner(&mut self, m: &mut Retained<N, 17>, g: &Game, now: u32) -> Result<(), Error> {
        self.observe_inner(m, g)?;
        let dt = now.wrapping_sub(self.last_now) as f64 / 1000.;
        self.last_now = now;
        let mut hooks = ResetHooks {
            state: &mut self.vs,
            peer: &mut NoHooks,
        };
        if self.producer.running() {
            let age = now.wrapping_sub(self.since.ok_or(Error::State)?);
            let cfg = g.spin_motion_config();
            let samples = core::array::from_fn(|c| {
                let t = g.reel_travel(age, c);
                producer::Sample {
                    symbols: t.symbols as f64,
                    started: age >= cfg.reel_start_ms(c as u32),
                    finished: t.finished,
                    movement: if t.finished {
                        objects::depth::Movement::EndReel
                    } else if age >= t.bounce_start_ms {
                        objects::depth::Movement::Bounce
                    } else if age < cfg.reel_start_ms(c as u32) + cfg.start_duration_ms {
                        objects::depth::Movement::Start
                    } else {
                        objects::depth::Movement::Spin
                    },
                }
            });
            self.producer
                .advance(m, samples, dt, &mut hooks)
                .map_err(|_| Error::Producer)?;
            if !self.producer.running() {
                self.producer
                    .complete_view(m, &mut hooks)
                    .map_err(|_| Error::Producer)?;
            }
        } else {
            self.producer
                .advance(
                    m,
                    [producer::Sample {
                        symbols: 0.,
                        started: false,
                        finished: false,
                        movement: objects::depth::Movement::Spin,
                    }; 5],
                    dt,
                    &mut hooks,
                )
                .map_err(|_| Error::Producer)?;
        }
        self.flush(m)?;
        // Explicit existing NativePolicy fade endpoint; this is not an inferred
        // original ECS/Tween future schedule. Pure reducer accepts supplied futures.
        if self.fade_pending && now.wrapping_sub(self.fade_since) >= self.fade_duration {
            for request in self.fade_requests.iter().flatten() {
                self.vs.tween_completed(request.element)?;
            }
            self.fade_pending = false;
        }
        if g.phase == Phase::Award {
            if self.pending_len != 0 || self.vs.pending_plays() != 0 || g.grid != self.landed {
                return Err(Error::State);
            }
            let bindings = self
                .producer
                .freeze_award(m, self.run)
                .map_err(|_| Error::Producer)?;
            self.award = Some(Award {
                token: self.run,
                bindings,
                landed: self.landed,
                total: g.last_win,
                vs_columns: self.vs.columns(),
            });
        }
        Ok(())
    }
    pub fn draw_coherent(&self, g: &Game) -> bool {
        if !self.usable()
            || g.stopped > 5
            || !matches!(g.mode, Mode::Base | Mode::Train)
            || g.grid != self.landed
            || self.pending_len != 0
        {
            return false;
        }
        if g.phase == Phase::Award && (g.max_win || g.last_win != g.result.total) {
            return false;
        }
        match g.phase {
            Phase::Spin => {
                self.phase == Phase::Spin
                    && self.since == Some(g.since)
                    && self.producer.stopped_mask() == ((1u8 << g.stopped) - 1)
            }
            Phase::Duel => {
                self.producer.completed_token() == Some(self.run)
                    && self.count == g.duels.count
                    && self.completed == g.duels.completed
                    && self.vs.columns() == g.duels.mask()
            }
            Phase::Award | Phase::Ready => {
                !self.producer.running()
                    && (self.run == 0 || self.producer.completed_token() == Some(self.run))
                    && self.vs.pending_plays() == 0
            }
            _ => false,
        }
    }
    /// Exact retained-world translation/attachment. Native CPU rasterization may
    /// quantize to integer pixels; it must not claim subpixel GPU equivalence.
    pub fn placement(
        &self,
        m: &Retained<N, 17>,
        outgoing: bool,
        index: usize,
    ) -> Option<Placement> {
        let id = if outgoing {
            *self.outgoing.get(index)?
        } else {
            *self.elements.get(index)?
        }?;
        let p = self.vs.pose(m, id).ok()?;
        Some(Placement {
            element: id,
            dx_world: p.delta_x,
            dy_world: p.delta_y,
            attached: p.attached,
            action: p.action,
        })
    }
    pub fn element(&self, outgoing: bool, index: usize) -> Option<ElementId> {
        if outgoing {
            *self.outgoing.get(index)?
        } else {
            *self.elements.get(index)?
        }
    }
}

//! Actual unchanged Rust Game adapter. Native outcome/strip scheduling remains
//! explicitly local; all mutation is to presentation-owned state only.
use super::*;
use crate::{
    game::{Game, Mode, Phase},
    reel_motion,
};
#[derive(Clone, Copy, Debug)]
pub struct AwardView {
    pub token: u64,
    pub bindings: Bindings,
    pub landed: Grid,
    pub mode: Mode,
    pub stake: u32,
    pub total: u64,
    pub rng_at_admission: u64,
}
pub struct NativeSession {
    pub producer: Producer,
    last_since: Option<u32>,
    observed_phase: Phase,
    next_token: u64,
    spin_mode: Mode,
    landed: Grid,
    last_now: u32,
    last_traversal: u64,
    valid: bool,
    pub award: Option<AwardView>,
}
impl NativeSession {
    pub fn seed<const N: usize, const K: usize, H: Hooks<N, K>>(
        m: &mut Retained<N, K>,
        g: &Game,
        now: u32,
        hooks: &mut H,
    ) -> Result<Self, Error> {
        if g.phase != Phase::Ready {
            return Err(Error::State);
        }
        let mut producer = Producer::new(Config::wanted_backings())?;
        producer.seed(m, g.grid, hooks)?;
        Ok(Self {
            producer,
            last_since: None,
            observed_phase: g.phase,
            next_token: 0,
            spin_mode: g.mode,
            landed: g.grid,
            last_now: now,
            last_traversal: 0,
            valid: true,
            award: None,
        })
    }
    /// Admission-only observation after EACH real App mutation, before another
    /// mutation can hide a spin boundary. No deferred queue or source time moves.
    pub fn observe<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        g: &Game,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if !self.valid {
            return Err(Error::State);
        }
        let result = (|| {
            // A menu-paused producer may complete before Game admits Award.
            // Refuse capped/mismatched ownership before the next effect tick.
            if g.phase == Phase::Award && (g.max_win || g.last_win != g.result.total) {
                return Err(Error::Unsupported);
            }
            if matches!(g.mode, Mode::Duel | Mode::Collect | Mode::Showdown)
                || g.phase == Phase::Duel
            {
                return Err(Error::Unsupported);
            }
            // Existing native fast-stop rewrites since in place. Original stop/skip
            // future choreography is not connected here; refuse without new identities.
            if g.phase == Phase::Spin
                && self.observed_phase == Phase::Spin
                && self.last_since != Some(g.since)
            {
                return Err(Error::Unsupported);
            }
            if g.phase == Phase::Spin && self.observed_phase != Phase::Spin {
                if !matches!(g.mode, Mode::Base | Mode::Train) {
                    return Err(Error::Unsupported);
                }
                self.next_token = self.next_token.checked_add(1).ok_or(Error::State)?;
                self.producer
                    .begin(m, native_policy(g), self.next_token, hooks)?;
                self.last_since = Some(g.since);
                self.spin_mode = g.mode;
                self.landed = g.grid;
            }
            if g.phase == Phase::Spin {
                self.last_since = Some(g.since);
            }
            self.observed_phase = g.phase;
            Ok(())
        })();
        if result.is_err() {
            self.valid = false
        }
        result
    }
    /// Permanent opt-out: registry/queued callbacks are retained, not reseeded.
    pub fn invalidate(&mut self) {
        self.valid = false;
    }
    /// Read-only publication gate. App can change phase/stop mask between actual
    /// effect traversals; use full legacy rendering until the retained snapshot
    /// catches up at the next real traversal. Never flush clocks from draw.
    pub fn draw_coherent(&self, g: &Game) -> bool {
        if g.phase == Phase::Award && (g.max_win || g.last_win != g.result.total) {
            return false;
        }
        if !self.usable()
            || !matches!(g.mode, Mode::Base | Mode::Train)
            || g.vs_reels != 0
            || g.stopped > 5
        {
            return false;
        }
        match g.phase {
            Phase::Spin => {
                self.observed_phase == Phase::Spin
                    && self.last_since == Some(g.since)
                    && self.producer.stopped_mask() == ((1u8 << g.stopped) - 1)
            }
            Phase::Award | Phase::Ready => {
                !self.producer.running()
                    && (self.next_token == 0
                        || self.producer.completed_token() == Some(self.next_token))
                    && g.grid == self.landed
            }
            _ => false,
        }
    }
    pub fn usable(&self) -> bool {
        self.valid && !self.producer.faulted()
    }
    /// Exactly ONE call for the native engine's actual update traversal. An
    /// explicit monotonic traversal token is independent of timestamps. Repeated
    /// input observations/draws/polls cannot flush after(0) or age objects twice.
    pub fn update<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        g: &Game,
        now: u32,
        traversal: u64,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if !self.usable() || traversal <= self.last_traversal {
            return Err(Error::State);
        }
        self.last_traversal = traversal;
        let result = self.update_inner(m, g, now, hooks);
        if result.is_err() {
            self.valid = false
        }
        result
    }
    fn update_inner<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        g: &Game,
        now: u32,
        hooks: &mut H,
    ) -> Result<(), Error> {
        self.observe(m, g, hooks)?;
        let dt = now.wrapping_sub(self.last_now) as f64 / 1000.;
        self.last_now = now;
        if self.producer.running() {
            let age = now.wrapping_sub(self.last_since.ok_or(Error::State)?);
            let cfg = g.spin_motion_config();
            let samples = core::array::from_fn(|c| {
                let t = g.reel_travel(age, c);
                Sample {
                    symbols: t.symbols as f64,
                    started: age >= cfg.reel_start_ms(c as u32),
                    finished: t.finished,
                    movement: if t.finished {
                        depth::Movement::EndReel
                    } else if age >= t.bounce_start_ms {
                        depth::Movement::Bounce
                    } else if age < cfg.reel_start_ms(c as u32) + cfg.start_duration_ms {
                        depth::Movement::Start
                    } else {
                        depth::Movement::Spin
                    },
                }
            });
            self.producer.advance(m, samples, dt, hooks)?;
            if !self.producer.running() {
                self.producer.complete_view(m, hooks)?;
            }
        } else {
            // Flush original queued after(0) stencils even after margin reset/reuse.
            self.producer.advance(
                m,
                [Sample {
                    symbols: 0.,
                    started: false,
                    finished: false,
                    movement: depth::Movement::Spin,
                }; 5],
                dt,
                hooks,
            )?;
        }
        if g.phase == Phase::Award && self.award.is_none_or(|a| a.token != self.next_token) {
            // VS needs its own object/overlay lifecycle. Game keeps the landed
            // visual grid and expands a separate copy only for evaluation;
            // that grid alone cannot reconstruct the presentation history.
            if !matches!(self.spin_mode, Mode::Base | Mode::Train)
                || g.vs_reels != 0
                || g.grid != self.landed
                || g.max_win
                || g.last_win != g.result.total
            {
                return Err(Error::Unsupported);
            }
            self.award = Some(AwardView {
                token: self.next_token,
                bindings: self.producer.freeze_award(m, self.next_token)?,
                landed: self.landed,
                mode: self.spin_mode,
                stake: g.bet(),
                total: g.last_win,
                rng_at_admission: g.rng,
            });
        }
        Ok(())
    }
}
/// Borrowed hot-path drawing input. Native renderer must sort the actual holder
/// pass and project source x/y through live reel translation; never derive a
/// z/handle from the final cell or reorder newborns to normalized row depths.
pub fn draw_backings<const N: usize, const K: usize>(
    m: &Retained<N, K>,
    camera: depth::Camera,
    parent: depth::Parent,
    out: &mut [depth::Draw],
    scope: &mut [Handle],
) -> Result<usize, Error> {
    Ok(m.draw_order(camera, parent, out, scope)?)
}
/// Native procedural symbol lookup is byte-for-byte the current stateless
/// renderer policy; the persistent SOURCE replacement times/order are new.
pub fn native_policy(g: &Game) -> NativePolicy {
    NativePolicy {
        previous: g.previous_grid,
        landed: g.grid,
        filler_seed: g.rng,
        targets: core::array::from_fn(|c| g.reel_travel(0, c).final_symbols),
    }
}
// Keep this import visibly checked against the real source-backed motion enum.
const _: reel_motion::Phase = reel_motion::Phase::Cruising;

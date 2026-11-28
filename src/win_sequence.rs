//! Literal-source orchestration for the original ordinary Base / Train path.
//!
//! This module coordinates futures; it does not replace actual visual actors
//! with wall-clock durations. `Show` completion means the original selected
//! start futures (and, for Idle, end futures) have resolved. The host retains
//! live tile/tween/text/line tails after that gate. See `source-evidence.json`
//! and `sequence-source-traces.json` in the portable audit for exact methods.
//!
//! No payout mutation, source RNG, Collector/Showdown, beat sync, execution
//! grouping, arbitrary Parallel delay, or multiplied text approximation occurs.

/// The ordinary contexts actually selected by the audited game handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Base,
    Train,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Execution {
    Serial,
    Summarized,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryBehavior {
    None,
    Individual,
    Summary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    GridInit,
    Init,
    Wins,
    Exit,
    GridExit,
    TrainMinimum,
    IdleGridInit,
    IdleInit,
    Idle,
    IdleGap,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Win(u8),
    Summary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    run: u32,
    generation: u32,
    id: u8,
}
impl Token {
    pub fn run(self) -> u32 {
        self.run
    }
    pub fn generation(self) -> u32 {
        self.generation
    }
    pub fn id(self) -> u8 {
        self.id
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    TooManyWins,
    UnknownToken,
    InvalidState,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub mode: Mode,
    pub turbo: bool,
    pub super_turbo: bool,
    pub any_win_multipliers: bool,
}
impl Context {
    pub const fn execution(self) -> Execution {
        match self.mode {
            Mode::Base if self.super_turbo || !self.any_win_multipliers => Execution::Summarized,
            Mode::Train if self.turbo || self.super_turbo => Execution::Summarized,
            _ => Execution::Serial,
        }
    }
    /// Source allows a forced ordinary idle after autoplay ends. Feature mode
    /// remains excluded, including a forced request.
    pub const fn idle_allowed(feature_mode: bool, autoplay: bool, forced: bool) -> bool {
        !feature_mode && (forced || !autoplay)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Invoke the actual renderer showWin. Ordinary `Wins` also invokes the
    /// game handler's onWin (immediate in this game) and publishes lineWin.
    /// Per-win/Summary start requests in a summarized phase are emitted in
    /// input order without waiting for preceding requests to complete.
    Show {
        token: Token,
        phase: Phase,
        selection: Selection,
        summary: SummaryBehavior,
        wait_for_end_effects: bool,
        emit_line_win: bool,
    },
    /// The actual source Component.after(seconds) future. Even zero is queued
    /// until an update; do not synchronously resolve it merely because zero.
    After {
        token: Token,
        phase: Phase,
        seconds: f64,
    },
    /// All ordinary phase futures and the concurrent Train minimum completed.
    /// Tile/tween/line/text tails may still be visible; this is not teardown.
    Complete,
    /// Fire-and-forget original halfColor special, before showWins. Its future
    /// is deliberately not joined by the ordinary game handler.
    HalfColor { seconds: f64 },
    /// Explicit cancellation of the sequencer. Existing normal presentation
    /// tails remain host-owned until their completeTrigger futures finish.
    Cancelled { cleanup: Cleanup },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cleanup {
    Immediate,
    AfterActivePresentations,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    Ordinary,
    Idle,
}

/// Capacity comes from the 15 actual configured paylines, not a source timing
/// assumption. A coordinator borrows no mutable Game state or asset buffers.
#[derive(Clone, Debug)]
pub struct Sequence {
    run_id: u32,
    half_color_emitted: bool,
    train_gate_emitted: bool,
    train_gate_done: bool,
    context: Context,
    count: u8,
    run: Run,
    phase: Phase,
    generation: u32,
    emitted: u8,
    resolved: u32,
    waiting: u32,
    terminal: bool,
    final_emitted: bool,
    cancelled: Option<Cleanup>,
    idle_large: bool,
    idle_bonus_feature_won: bool,
}
impl Sequence {
    pub const MAX_WINS: usize = 15;
    pub fn ordinary(run_id: u32, context: Context, count: usize) -> Result<Self, Error> {
        if count > Self::MAX_WINS {
            return Err(Error::TooManyWins);
        }
        Ok(Self {
            run_id,
            half_color_emitted: false,
            train_gate_emitted: false,
            train_gate_done: context.mode != Mode::Train,
            context,
            count: count as u8,
            run: Run::Ordinary,
            phase: Phase::GridInit,
            generation: 0,
            emitted: 0,
            resolved: 0,
            waiting: 0,
            terminal: count == 0 && context.mode == Mode::Base,
            final_emitted: false,
            cancelled: None,
            idle_large: false,
            idle_bonus_feature_won: false,
        })
    }
    /// Creates only the source's manual-idle actor sequence. `large_win` is
    /// isLargeWin(casinoModel.win), supplied by the real countup-tier predicate.
    /// The source's caller must first pass `Context::idle_allowed` and remain
    /// idle throughout; starting a reveal uses `reveal_started`.
    pub fn idle(
        run_id: u32,
        context: Context,
        count: usize,
        large_win: bool,
        bonus_feature_won: bool,
    ) -> Result<Self, Error> {
        let mut s = Self::ordinary(run_id, context, count)?;
        s.run = Run::Idle;
        s.half_color_emitted = true;
        s.train_gate_emitted = true;
        s.train_gate_done = true;
        s.terminal = count == 0;
        s.phase = Phase::IdleGridInit;
        s.idle_large = large_win;
        s.idle_bonus_feature_won = bonus_feature_won;
        Ok(s)
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn finished(&self) -> bool {
        self.terminal && self.cancelled.is_none()
    }
    pub fn cancelled(&self) -> bool {
        self.cancelled.is_some()
    }
    pub fn execution(&self) -> Execution {
        self.context.execution()
    }
    fn all_resolved(&self) -> bool {
        self.waiting == self.resolved
    }
    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.generation = self.generation.wrapping_add(1);
        self.emitted = 0;
        self.waiting = 0;
        self.resolved = 0;
    }
    fn token(&mut self) -> Token {
        let id = self.emitted;
        self.emitted += 1;
        self.waiting |= 1u32 << id;
        Token {
            run: self.run_id,
            generation: self.generation,
            id,
        }
    }
    /// Accept a renderer start/idle-complete or timer future exactly once.
    /// Late tokens from old/cancelled phases are harmless errors and cannot
    /// finish a new round. No `had_presentations` guess is needed: all covered
    /// ordinary/Init/Idle futures continue regardless of an empty selection.
    pub fn resolve(&mut self, t: Token) -> Result<(), Error> {
        if t.run != self.run_id {
            return Err(Error::UnknownToken);
        }
        if self.run == Run::Ordinary
            && self.context.mode == Mode::Train
            && t.generation == u32::MAX
            && t.id == 31
            && self.train_gate_emitted
        {
            self.train_gate_done = true;
            return Ok(());
        }
        if self.terminal
            || self.cancelled.is_some()
            || t.generation != self.generation
            || t.id >= 32
            || self.waiting & (1u32 << t.id) == 0
        {
            return Err(Error::UnknownToken);
        }
        self.resolved |= 1u32 << t.id;
        Ok(())
    }
    /// Mirrors reveal()->cancelWins() without discarding normal live tails.
    /// Supply whether the source has any active Idle/Special presentation;
    /// that predicate, or CURRENT model superturbo, requests immediate resetWinLines.
    /// reveal() updates its model flags from the new spin before cancelWins;
    /// do not implicitly reuse the previous award context flag here.
    /// The ordinary request marks AfterActivePresentations even when the host
    /// has zero tails, in which case its join naturally resolves immediately.
    pub fn reveal_started(&mut self, active_idle_or_special: bool, super_turbo_now: bool) {
        if self.cancelled.is_none() {
            self.cancelled = Some(if active_idle_or_special || super_turbo_now {
                Cleanup::Immediate
            } else {
                Cleanup::AfterActivePresentations
            });
            self.final_emitted = false;
        }
    }
    /// Drain commands before advancing any component again. Callback order is
    /// important: an immediately completed `Show` can enable the next serial
    /// line in this same engine update. `After(0)` still awaits a real future.
    pub fn next_command(&mut self) -> Option<Command> {
        if let Some(cleanup) = self.cancelled {
            if !self.final_emitted {
                self.final_emitted = true;
                return Some(Command::Cancelled { cleanup });
            }
            return None;
        }
        if self.run == Run::Ordinary && !self.half_color_emitted {
            self.half_color_emitted = true;
            return Some(Command::HalfColor {
                seconds: if self.context.turbo || self.context.super_turbo {
                    0.01
                } else {
                    0.25
                },
            });
        }
        if self.run == Run::Ordinary && self.context.mode == Mode::Train && !self.train_gate_emitted
        {
            self.train_gate_emitted = true;
            return Some(Command::After {
                token: Token {
                    run: self.run_id,
                    generation: u32::MAX,
                    id: 31,
                },
                phase: Phase::TrainMinimum,
                seconds: if self.context.turbo || self.context.super_turbo {
                    0.
                } else {
                    0.25
                },
            });
        }
        if self.count == 0 && self.run == Run::Ordinary && self.context.mode == Mode::Train {
            if !self.train_gate_done {
                return None;
            }
            self.terminal = true;
        }
        if self.terminal {
            if !self.final_emitted {
                self.final_emitted = true;
                return Some(Command::Complete);
            }
            return None;
        }
        loop {
            match self.phase {
                Phase::GridInit
                | Phase::Exit
                | Phase::GridExit
                | Phase::IdleInit
                | Phase::IdleGap => {
                    if self.emitted == 0 {
                        let seconds = match self.phase {
                            Phase::IdleGap => 1.,
                            _ => 0.,
                        };
                        let phase = self.phase;
                        let token = self.token();
                        return Some(Command::After {
                            token,
                            phase,
                            seconds,
                        });
                    }
                    if !self.all_resolved() {
                        return None;
                    }
                    match self.phase {
                        Phase::GridInit => self.enter(Phase::Init),
                        Phase::Exit => self.enter(Phase::GridExit),
                        Phase::GridExit if self.context.mode == Mode::Train => {
                            self.enter(Phase::TrainMinimum)
                        }
                        Phase::GridExit => {
                            self.terminal = true;
                            return self.next_command();
                        }
                        Phase::IdleInit => self.enter(Phase::Idle),
                        Phase::IdleGap => self.enter(Phase::Idle),
                        _ => return None,
                    }
                }
                Phase::TrainMinimum => {
                    if !self.train_gate_done {
                        return None;
                    }
                    self.terminal = true;
                    return self.next_command();
                }
                Phase::IdleGridInit => {
                    // Nonempty source registrations exist, but the only
                    // selected action is a real duration gate. When filtered
                    // out by bonusfeaturewon the empty show future is immediate.
                    if self.emitted == 0 {
                        if self.idle_bonus_feature_won {
                            self.enter(Phase::IdleInit);
                            continue;
                        }
                        let token = self.token();
                        return Some(Command::After {
                            token,
                            phase: Phase::IdleGridInit,
                            seconds: if self.idle_large { 1. } else { 1.6 },
                        });
                    }
                    if !self.all_resolved() {
                        return None;
                    }
                    self.enter(Phase::IdleInit);
                }
                Phase::Init | Phase::Wins | Phase::Idle => {
                    let summarized =
                        self.phase == Phase::Wins && self.execution() == Execution::Summarized;
                    let limit = self.count + u8::from(summarized);
                    let simultaneous = self.phase == Phase::Init || summarized;
                    if self.emitted < limit && (simultaneous || self.all_resolved()) {
                        let index = self.emitted;
                        let selection = if index == self.count {
                            Selection::Summary
                        } else {
                            Selection::Win(index)
                        };
                        let summary = if summarized {
                            if index == self.count {
                                SummaryBehavior::Summary
                            } else {
                                SummaryBehavior::Individual
                            }
                        } else {
                            SummaryBehavior::None
                        };
                        let phase = self.phase;
                        let token = self.token();
                        return Some(Command::Show {
                            token,
                            phase,
                            selection,
                            summary,
                            wait_for_end_effects: phase == Phase::Idle,
                            emit_line_win: phase == Phase::Wins,
                        });
                    }
                    if self.emitted < limit || !self.all_resolved() {
                        return None;
                    }
                    match self.phase {
                        Phase::Init => self.enter(Phase::Wins),
                        Phase::Wins => self.enter(Phase::Exit),
                        Phase::Idle => self.enter(Phase::IdleGap),
                        _ => return None,
                    }
                }
            }
        }
    }
}

/// Actual ordinary turbo registration eligibility. The original registration
/// loop gives scatters their V animation (DUEL its special full_duel flashes),
/// and every non-scatter an ordinary flash filtered to non-sticky assets.
/// WILD is not excluded by its name. Supply the actual isScatter metadata;
/// do not infer it from a local symbol number.
pub const fn ordinary_flash_eligible(turbo: bool, is_scatter: bool, is_sticky: bool) -> bool {
    turbo && !is_scatter && !is_sticky
}

/// Exact registrations, not substitute numeric fonts. The renderer must bind
/// genuine digits / digits_winline resources and their literal tween lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextVariant {
    BaseManual,
    SuperLow,
    BaseAutoplayNormal,
    BaseAutoplayTurbo,
    TrainTurbo,
    TrainNormal,
    MultiplierNormal,
    MultiplierTurbo,
    IdleNormal,
    IdleTurbo,
    IdleSuper,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CountupStyle {
    Instant(f64),
    MultiplyAdd(f64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Digits {
    Digits,
    Winline,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBinding {
    pub variant: TextVariant,
    pub source_offset: u32,
    pub digits: Digits,
    /// Literal registration offset, before gd.start adds its separate +0.1 Z.
    pub offset: [f64; 3],
    pub delay: f64,
    pub completion_override: Option<f64>,
    pub countup: CountupStyle,
    pub multiplied_countup: CountupStyle,
    pub start_tween_duration: f64,
    pub end_tween_delay: f64,
    pub end_tween_duration: f64,
}
impl TextVariant {
    pub const fn binding(self) -> TextBinding {
        use TextVariant::*;
        let (
            source_offset,
            digits,
            delay,
            completion_override,
            countup,
            multiplied_countup,
            start,
            end_delay,
            end,
        ) = match self {
            BaseManual => (
                1237547,
                Digits::Digits,
                0.,
                Some(0.05),
                0.1,
                None,
                0.1,
                0.35,
                0.2,
            ),
            SuperLow => (
                1238658,
                Digits::Digits,
                0.,
                Some(0.),
                0.4,
                None,
                0.08,
                0.,
                0.08,
            ),
            BaseAutoplayNormal => (
                1239262,
                Digits::Digits,
                0.,
                Some(0.5),
                0.1,
                None,
                0.1,
                0.,
                0.2,
            ),
            BaseAutoplayTurbo => (
                1240273,
                Digits::Digits,
                0.,
                Some(0.1),
                0.1,
                None,
                0.1,
                0.,
                0.2,
            ),
            TrainTurbo => (
                1241285,
                Digits::Digits,
                0.,
                Some(0.05),
                0.1,
                None,
                0.1,
                0.,
                0.2,
            ),
            TrainNormal => (
                1243905,
                Digits::Winline,
                0.05,
                Some(0.45),
                0.3,
                Some(CountupStyle::MultiplyAdd(0.3)),
                0.3,
                0.,
                0.1,
            ),
            MultiplierNormal => (
                1246268,
                Digits::Winline,
                0.,
                None,
                0.2,
                Some(CountupStyle::MultiplyAdd(0.3)),
                0.2,
                0.,
                0.1,
            ),
            MultiplierTurbo => (
                1247137,
                Digits::Winline,
                0.,
                None,
                0.3,
                Some(CountupStyle::Instant(0.3)),
                0.3,
                0.,
                0.1,
            ),
            IdleNormal => (
                1255493,
                Digits::Winline,
                0.,
                Some(1.5),
                0.2,
                Some(CountupStyle::MultiplyAdd(0.3)),
                0.2,
                0.,
                0.1,
            ),
            IdleTurbo => (
                1257931,
                Digits::Winline,
                0.1,
                Some(1.5),
                0.2,
                Some(CountupStyle::MultiplyAdd(0.3)),
                0.2,
                0.,
                0.1,
            ),
            IdleSuper => (
                1260437,
                Digits::Winline,
                0.1,
                Some(1.5),
                0.2,
                Some(CountupStyle::MultiplyAdd(0.3)),
                0.2,
                0.,
                0.1,
            ),
        };
        TextBinding {
            variant: self,
            source_offset,
            digits,
            offset: [0., 0., 0.1],
            delay,
            completion_override,
            countup: CountupStyle::Instant(countup),
            multiplied_countup: match multiplied_countup {
                Some(s) => s,
                None => CountupStyle::MultiplyAdd(1.),
            },
            start_tween_duration: start,
            end_tween_delay: end_delay,
            end_tween_duration: end,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFilters {
    pub context: Context,
    pub autoplay: bool,
    pub large_win: bool,
    /// max(casinoModel.winFactor - winFactorTierOffset, 0), not each line factor.
    pub reduced_total_factor: f64,
    pub multiplier_presentation: bool,
    pub full_duel: bool,
    pub idle: bool,
}
impl TextFilters {
    /// All eligible literal registrations. SummaryBehavior::Individual rejects
    /// ALL text before filters; Summary and None permit the following filters.
    /// An array (not one winner) matters: e.g. turbo+superturbo are independent
    /// source flags, and no unwarranted mutual-exclusion default is invented.
    pub fn select(self, summary: SummaryBehavior) -> [Option<TextBinding>; 11] {
        let mut out = [None; 11];
        if summary == SummaryBehavior::Individual {
            return out;
        }
        let p = !self.context.turbo && !self.context.super_turbo;
        let m = self.context.turbo && !self.context.super_turbo;
        let j = self.context.super_turbo;
        let d = !self.multiplier_presentation;
        let train = self.context.mode == Mode::Train;
        use TextVariant::*;
        let enabled = if self.idle {
            [
                false, false, false, false, false, false, false, false, p, m, j,
            ]
        } else {
            [
                d && !self.large_win && !self.autoplay && !train && !j,
                j && self.reduced_total_factor >= 0. && self.reduced_total_factor <= 19.,
                d && !self.large_win && p && self.autoplay && !train,
                d && !self.large_win && m && self.autoplay && !train,
                d && m && !self.large_win && train,
                d && p && train,
                self.multiplier_presentation && !self.full_duel && p,
                self.multiplier_presentation && !self.full_duel && m,
                false,
                false,
                false,
            ]
        };
        for (i, v) in [
            BaseManual,
            SuperLow,
            BaseAutoplayNormal,
            BaseAutoplayTurbo,
            TrainTurbo,
            TrainNormal,
            MultiplierNormal,
            MultiplierTurbo,
            IdleNormal,
            IdleTurbo,
            IdleSuper,
        ]
        .into_iter()
        .enumerate()
        {
            if enabled[i] {
                out[i] = Some(v.binding())
            }
        }
        out
    }
}

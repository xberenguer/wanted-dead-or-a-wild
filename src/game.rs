//! Public rules reconstructed from the official 1.75.1 demo. Outcome weights
//! below are simulation parameters, NOT Hacksaw's proprietary reel/math model.
use crate::math_model as math;
use crate::reel_motion::{self, Config as MotionConfig, Speed};
pub type Grid = [[u8; 5]; 5]; // row, column
pub const WILD: u8 = 0;
pub const VS: u8 = 11;
pub const TRAIN: u8 = 12;
pub const DUEL: u8 = 13;
pub const DEAD: u8 = 14;
pub const MULT: u8 = 15;
pub const BLANK: u8 = 16;
pub const LINES: [[usize; 5]; 15] = [
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [2, 2, 2, 2, 2],
    [3, 3, 3, 3, 3],
    [4, 4, 4, 4, 4],
    [0, 1, 2, 3, 4],
    [4, 3, 2, 1, 0],
    [0, 1, 0, 1, 0],
    [1, 0, 1, 0, 1],
    [1, 2, 1, 2, 1],
    [2, 1, 2, 1, 2],
    [2, 3, 2, 3, 2],
    [3, 2, 3, 2, 3],
    [3, 4, 3, 4, 3],
    [4, 3, 4, 3, 4],
];
pub const MULTIPLIERS: [u16; 13] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 25, 50, 100];
// Payout in tenths of total stake, 3/4/5 matches. Wild pays for 5 only.
pub const PAY: [[u16; 3]; 11] = [
    [0, 0, 200],
    [1, 5, 10],
    [1, 5, 10],
    [1, 5, 10],
    [1, 5, 10],
    [1, 5, 10],
    [5, 25, 50],
    [5, 25, 50],
    [10, 50, 100],
    [10, 50, 100],
    [20, 100, 200],
];
// Supported simulator stakes, including observed8.00 and25.00 selections.
// This is not a claim to reproduce the complete server-configured ladder.
pub const BETS: [u32; 17] = [
    20, 40, 60, 80, 100, 120, 160, 200, 300, 400, 500, 800, 1000, 2000, 2500, 5000, 10000,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Base,
    Train,
    Duel,
    Collect,
    Showdown,
}
impl Mode {
    pub fn title(self) -> &'static str {
        match self {
            Self::Base => "WANTED",
            Self::Train => "THE GREAT TRAIN ROBBERY",
            Self::Duel => "DUEL AT DAWN",
            Self::Collect => "DEAD MAN'S HAND",
            Self::Showdown => "SHOWDOWN",
        }
    }
    pub fn price(self) -> u32 {
        match self {
            Self::Train => 80,
            Self::Duel => 200,
            Self::Collect => 400,
            _ => 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    Ready,
    Spin,
    Duel,
    Award,
    Intro,
    Summary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Spin,
    Stop,
    Vs,
    Gun,
    Win,
    Train,
    Duel,
    Dead,
    Collect,
    Mult,
    Showdown,
    Button,
    DuelTrigger,
    DuelCancel,
    DuelCocking,
    DuelSkull,
    StickyWild,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct LineWin {
    pub line: u8,
    pub len: u8,
    pub symbol: u8,
    pub value: u64,
    /// Local paytable/stake amount before reel or feature multipliers. Retained
    /// at evaluation, never recovered by dividing a rounded final payout.
    pub base_value: u64,
    pub multiplier: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Evaluation {
    pub total: u64,
    pub mask: u32,
    pub lines: [LineWin; 15],
    pub count: usize,
}
pub fn evaluate(grid: &Grid, mults: &[u16; 5], bet: u32, global: u16) -> Evaluation {
    let mut out = Evaluation {
        total: 0,
        mask: 0,
        lines: [LineWin::default(); 15],
        count: 0,
    };
    for (i, line) in LINES.iter().enumerate() {
        let mut best = LineWin::default();
        for target in 0..=10u8 {
            let mut len = 0usize;
            for c in 0..5 {
                let s = grid[line[c]][c];
                if s == target || (target != 0 && s == WILD) {
                    len += 1
                } else {
                    break;
                }
            }
            if len < 3 {
                continue;
            }
            let pay = PAY[target as usize][len - 3] as u64;
            let m = (0..len).map(|c| mults[c]).sum::<u16>().max(1);
            let base_numerator = pay * bet as u64;
            let value = base_numerator * m as u64 * global.max(1) as u64 / 10;
            if value > best.value {
                best = LineWin {
                    line: i as u8,
                    len: len as u8,
                    symbol: target,
                    value,
                    base_value: base_numerator / 10,
                    multiplier: m,
                }
            }
        }
        if best.value > 0 {
            out.total += best.value;
            for c in 0..best.len as usize {
                out.mask |= 1 << (line[c] * 5 + c)
            }
            out.lines[out.count] = best;
            out.count += 1;
        }
    }
    out
}
/// Authored-curve travel under the explicit offline result-ready policy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReelTravel {
    pub symbols: f32,
    pub final_symbols: u32,
    pub bounce_start_ms: u32,
    pub finished: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub grid: Grid,
    pub previous_grid: Grid,
    pub spin_turbo: bool,
    pub sticky: u32,
    pub mults: [u16; 5],
    pub opponents: [u16; 5],
    pub vs_reels: u8,
    pub mode: Mode,
    pub pending: Mode,
    pub phase: Phase,
    pub since: u32,
    pub stopped: u8,
    pub credits: u64,
    pub bet_index: usize,
    pub last_win: u64,
    pub round_win: u64,
    pub bonus_win: u64,
    pub remaining: u8,
    pub collected: u8,
    pub multiplier: u16,
    pub result: Evaluation,
    pub spins: u32,
    pub history: [u64; 12],
    pub history_at: usize,
    pub max_win: bool,
    /// Legacy replay state; injected outcome words never derive from it.
    pub rng: u64,
    /// Mirror of the next queued event, retained for legacy inspection.
    pub cue: Option<Cue>,
    cues: [Option<Cue>; 16],
    cue_head: usize,
    cue_count: usize,
    pub cue_overflows: u32,
    pub turbo: bool,
    pub duel_shot: bool,
    pub duels: crate::duel::Sequence,
    pub outgoing_duels: crate::duel::Fade,
    /// Independent presentation RNG: side choices never change outcome draws.
    pub visual_rng: u64,
}
impl Game {
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    #[cold]
    #[inline(never)]
    pub fn new(seed: u64) -> Self {
        let mut words = crate::outcome_random::Replay::new(seed);
        let mut game = crate::outcome_random::infallible(Self::new_with_words(seed, &mut words));
        game.rng = words.state();
        game
    }
    /// Initializes unpaid symbols from the supplied provider. The seed is
    /// replay/cosmetic state only; injected outcome draws do not use xorshift.
    pub fn new_with_words<W: crate::outcome_random::Words>(
        seed: u64,
        words: &mut W,
    ) -> Result<Self, W::Error> {
        words.check_ready()?;
        let mut g = Self::initial_state(seed);
        g.fill_with_words(words)?;
        g.previous_grid = g.grid;
        Ok(g)
    }
    /// Structural state only, with no generated symbols. A fault UI can use
    /// this while outcome admission is disabled; ordinary constructors fill it.
    pub(crate) fn initial_state(seed: u64) -> Self {
        Self {
            grid: [[1; 5]; 5],
            previous_grid: [[1; 5]; 5],
            spin_turbo: false,
            sticky: 0,
            mults: [0; 5],
            opponents: [0; 5],
            vs_reels: 0,
            mode: Mode::Base,
            pending: Mode::Base,
            phase: Phase::Ready,
            since: 0,
            stopped: 5,
            credits: 500000,
            bet_index: 7,
            last_win: 0,
            round_win: 0,
            bonus_win: 0,
            remaining: 0,
            collected: 0,
            multiplier: 1,
            result: evaluate(&[[1; 5]; 5], &[0; 5], 0, 1),
            spins: 0,
            history: [0; 12],
            history_at: 0,
            max_win: false,
            rng: seed.max(1),
            cue: None,
            cues: [None; 16],
            cue_head: 0,
            cue_count: 0,
            cue_overflows: 0,
            turbo: false,
            duel_shot: false,
            duels: crate::duel::Sequence::EMPTY,
            outgoing_duels: crate::duel::Fade::EMPTY,
            visual_rng: seed.rotate_left(29).wrapping_add(0x9e3779b97f4a7c15).max(1),
        }
    }
    pub fn random(&mut self, n: u32) -> u32 {
        self.replay(|_, words| crate::outcome_random::below(words, n))
    }
    fn replay<T>(
        &mut self,
        action: impl FnOnce(
            &mut Self,
            &mut crate::outcome_random::Replay,
        ) -> Result<T, core::convert::Infallible>,
    ) -> T {
        let mut words = crate::outcome_random::Replay::new(self.rng);
        let result = action(self, &mut words);
        self.rng = words.state();
        crate::outcome_random::infallible(result)
    }
    fn transaction<W: crate::outcome_random::Words, T>(
        &mut self,
        words: &mut W,
        action: impl FnOnce(&mut Self, &mut W) -> Result<T, W::Error>,
    ) -> Result<T, W::Error> {
        words.check_ready()?;
        let mut draft = self.clone();
        let result = action(&mut draft, words)?;
        *self = draft;
        Ok(result)
    }
    pub fn bet(&self) -> u32 {
        BETS[self.bet_index]
    }
    pub fn change_bet(&mut self, delta: i32) {
        if self.mode == Mode::Base && self.phase == Phase::Ready {
            self.bet_index = (self.bet_index as i32 + delta).rem_euclid(BETS.len() as i32) as usize;
            self.emit_cue(Cue::Button)
        }
    }
    fn set(&mut self, p: Phase, now: u32) {
        self.phase = p;
        self.since = now;
    }
    fn fill_with_words<W: crate::outcome_random::Words>(
        &mut self,
        words: &mut W,
    ) -> Result<(), W::Error> {
        let mut has_vs = 0u8;
        for c in 0..5 {
            for r in 0..5 {
                if self.mode == Mode::Train && self.sticky & (1 << (r * 5 + c)) != 0 {
                    self.grid[r][c] = WILD;
                    continue;
                }
                let x = crate::outcome_random::below(words, 10000)?;
                self.grid[r][c] = match self.mode {
                    Mode::Collect => {
                        if x < math::COLLECT_WILD {
                            WILD
                        } else if x < math::COLLECT_WILD + math::COLLECT_MULT {
                            MULT
                        } else {
                            BLANK
                        }
                    }
                    Mode::Train => {
                        if x < math::TRAIN_WILD {
                            WILD
                        } else {
                            self.regular_with_words(words)?
                        }
                    }
                    Mode::Showdown => self.regular_with_words(words)?,
                    _ => {
                        let vs = if self.mode == Mode::Duel { math::DUEL_VS } else { math::BASE_VS };
                        if x < vs && has_vs & (1 << c) == 0 {
                            has_vs |= 1 << c;
                            VS
                        } else if self.mode == Mode::Base && x >= vs && x < vs + 3 * math::SCATTER_EACH {
                            match (x - vs) / math::SCATTER_EACH {
                                0 => TRAIN,
                                1 => DUEL,
                                _ => DEAD,
                            }
                        } else if x > 9969 {
                            WILD
                        } else {
                            self.regular_with_words(words)?
                        }
                    }
                };
            }
        }
        if self.mode == Mode::Showdown {
            let mut positions = [0u8; 25];
            for (i, p) in positions.iter_mut().enumerate() {
                *p = i as u8
            }
            for i in 0..self.collected.min(25) as usize {
                let j = i + crate::outcome_random::below(words, (25 - i) as u32)? as usize;
                positions.swap(i, j);
                let p = positions[i] as usize;
                self.grid[p / 5][p % 5] = WILD;
            }
        }
        Ok(())
    }
    fn regular_with_words<W: crate::outcome_random::Words>(
        &mut self,
        words: &mut W,
    ) -> Result<u8, W::Error> {
        let x = crate::outcome_random::below(words, 100)?;
        Ok(if x < 65 {
            1 + crate::outcome_random::below(words, 5)? as u8
        } else if x < 85 {
            6 + crate::outcome_random::below(words, 2)? as u8
        } else if x < 97 {
            8 + crate::outcome_random::below(words, 2)? as u8
        } else {
            10
        })
    }
    pub fn buy_with_words<W: crate::outcome_random::Words>(
        &mut self,
        mode: Mode,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        self.transaction(words, |game, words| game.buy_words_inner(mode, now, words))
    }
    pub(crate) fn buy_words_inner<W: crate::outcome_random::Words>(
        &mut self,
        mode: Mode,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        words.prepare()?;
        Ok(self.buy(mode, now))
    }
    pub fn buy(&mut self, mode: Mode, now: u32) -> bool {
        if self.mode != Mode::Base || self.phase != Phase::Ready || mode.price() == 0 {
            return false;
        }
        let cost = self.bet() as u64 * mode.price() as u64;
        if self.credits < cost {
            return false;
        }
        self.credits -= cost;
        self.round_win = 0;
        self.max_win = false;
        self.enter(mode, now);
        true
    }
    fn enter(&mut self, mode: Mode, now: u32) {
        self.duels = crate::duel::Sequence::EMPTY;
        self.outgoing_duels = crate::duel::Fade::EMPTY;
        self.mode = mode;
        self.pending = Mode::Base;
        self.bonus_win = 0;
        self.sticky = 0;
        self.collected = 0;
        self.multiplier = 1;
        self.remaining = if mode == Mode::Collect { 3 } else { 10 };
        self.set(Phase::Intro, now);
        self.emit_cue(match mode {
            Mode::Train => Cue::Train,
            Mode::Duel => Cue::Duel,
            _ => Cue::Dead,
        });
    }
    pub fn activate(&mut self, now: u32) -> bool {
        self.replay(|game, words| game.activate_words_inner(now, words))
    }
    pub fn activate_with_words<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        self.transaction(words, |game, words| game.activate_words_inner(now, words))
    }
    pub(crate) fn activate_words_inner<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        Ok(match self.phase {
            Phase::Intro => {
                self.set(Phase::Ready, now);
                true
            }
            Phase::Summary => {
                // Base WIN retains the complete settled round on bonus exit,
                // including when the final free spin itself paid nothing.
                self.last_win = self.round_win;
                self.mode = Mode::Base;
                self.sticky = 0;
                self.mults = [0; 5];
                self.duels = crate::duel::Sequence::EMPTY;
                self.outgoing_duels = crate::duel::Fade::EMPTY;
                self.set(Phase::Ready, now);
                true
            }
            Phase::Ready => self.spin_words_inner(now, words)?,
            Phase::Spin => {
                self.since = now.wrapping_sub(self.spin_duration_ms());
                true
            }
            Phase::Award => {
                self.finish(now);
                true
            }
            Phase::Duel => {
                self.tick_duels(now);
                if self.phase == Phase::Duel {
                    self.duels.accelerate();
                    self.emit_cue(Cue::DuelCancel);
                }
                true
            }
        })
    }
    pub fn spin(&mut self, now: u32) -> bool {
        self.replay(|game, words| game.spin_words_inner(now, words))
    }
    pub fn spin_with_words<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        self.transaction(words, |game, words| game.spin_words_inner(now, words))
    }
    pub(crate) fn spin_words_inner<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        if self.phase != Phase::Ready {
            return Ok(false);
        }
        if self.mode == Mode::Base {
            if self.credits < self.bet() as u64 {
                return Ok(false);
            }
            self.credits -= self.bet() as u64;
            self.round_win = 0;
            self.bonus_win = 0;
            self.max_win = false;
            self.pending = Mode::Base;
            self.spins += 1;
        } else if self.remaining == 0 {
            return Ok(false);
        } else {
            self.remaining -= 1
        }
        self.outgoing_duels = crate::duel::Fade {
            sequence: self.duels,
            since: now,
            duration_ms: if self.turbo { 0 } else { crate::duel::FADE_MS },
        };
        self.duels = crate::duel::Sequence::EMPTY;
        self.duel_shot = false;
        self.last_win = 0;
        self.mults = [0; 5];
        self.opponents = [0; 5];
        self.vs_reels = 0;
        self.stopped = 0;
        self.result = evaluate(&[[BLANK; 5]; 5], &[0; 5], 0, 1);
        self.previous_grid = self.grid;
        self.spin_turbo = self.turbo;
        self.fill_with_words(words)?;
        self.set(Phase::Spin, now);
        self.emit_cue(Cue::Spin);
        Ok(true)
    }
    pub fn spin_motion_config(&self) -> MotionConfig {
        reel_motion::config(
            if self.spin_turbo {
                Speed::Turbo
            } else {
                Speed::Normal
            },
            false,
        )
    }
    /// The networked reference waits for results, then aligns a circular strip.
    /// Our offline policy requests stops only after all five authored starts
    /// complete, staggered by the reference reel delay. Each target is the next
    /// whole symbol after the bounce-begin position plus seven symbols. The
    /// seven-symbol padding is a local strip-placement policy, not a claim about
    /// original total-spin duration or its frame-dependent getStopTarget.
    pub fn reel_travel(&self, elapsed_ms: u32, column: usize) -> ReelTravel {
        let cfg = self.spin_motion_config();
        let bounce_start = cfg
            .all_started_ms(5)
            .saturating_add(cfg.reel_start_ms(column as u32));
        let begin = reel_motion::sample_start_cruise(cfg, bounce_start, column as u32).symbols;
        let whole = begin as u32;
        let target = whole + u32::from(begin > whole as f32) + 7;
        if elapsed_ms < bounce_start {
            ReelTravel {
                symbols: reel_motion::sample_start_cruise(cfg, elapsed_ms, column as u32).symbols,
                final_symbols: target,
                bounce_start_ms: bounce_start,
                finished: false,
            }
        } else {
            let sample =
                reel_motion::sample_bounce(cfg, elapsed_ms - bounce_start, begin, target as f32);
            ReelTravel {
                symbols: sample.symbols,
                final_symbols: target,
                bounce_start_ms: bounce_start,
                finished: sample.finished,
            }
        }
    }
    pub fn spin_duration_ms(&self) -> u32 {
        let cfg = self.spin_motion_config();
        cfg.all_started_ms(5)
            .saturating_add(cfg.reel_start_ms(4))
            .saturating_add(cfg.bounce_duration_ms)
    }
    pub fn tick(&mut self, now: u32) -> bool {
        self.replay(|game, words| game.tick_words_inner(now, words))
    }
    pub fn tick_with_words<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        self.transaction(words, |game, words| game.tick_words_inner(now, words))
    }
    pub(crate) fn tick_words_inner<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        let age = now.wrapping_sub(self.since);
        let speed = if self.turbo { 3 } else { 1 };
        let scaled_age = age.saturating_mul(speed);
        Ok(match self.phase {
            Phase::Spin => {
                let cfg = self.spin_motion_config();
                let first_end = cfg.all_started_ms(5) + cfg.bounce_duration_ms;
                let stop = if age < first_end {
                    0
                } else {
                    (1 + (age - first_end) / cfg.reel_stagger_ms.max(1)).min(5) as u8
                };
                if stop > self.stopped {
                    for column in self.stopped..stop {
                        self.emit_cue(Cue::Stop);
                        if (0..5).any(|row| self.grid[row][column as usize] == VS) {
                            self.emit_cue(Cue::Vs);
                        }
                    }
                    self.stopped = stop;
                }
                if age >= self.spin_duration_ms() {
                    self.reveal_with_words(now, words)?
                }
                true
            }
            Phase::Duel => {
                self.tick_duels(now);
                true
            }
            Phase::Award => {
                if scaled_age >= if self.last_win > 0 { 2000 } else { 650 } {
                    self.finish(now);
                    true
                } else {
                    false
                }
            }
            Phase::Ready if self.mode != Mode::Base && age > 500 => {
                self.spin_words_inner(now, words)?
            }
            _ => false,
        })
    }
    fn reveal_with_words<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<(), W::Error> {
        // Scatter triggers belong to the landed grid. A subsequent VS expansion
        // replaces every symbol on its reel, including landed scatters.
        if self.mode == Mode::Base {
            self.pending = [
                (TRAIN, Mode::Train),
                (DUEL, Mode::Duel),
                (DEAD, Mode::Collect),
            ]
            .into_iter()
            .find(|(symbol, _)| {
                self.grid
                    .iter()
                    .flatten()
                    .filter(|&&s| s == *symbol)
                    .count()
                    >= 3
            })
            .map_or(Mode::Base, |(_, mode)| mode);
        }
        if self.mode == Mode::Collect {
            let mut got = false;
            let mut got_wild = false;
            let mut got_mult = false;
            for r in 0..5 {
                for c in 0..5 {
                    if self.grid[r][c] == WILD {
                        self.collected = self.collected.saturating_add(1).min(25);
                        got = true;
                        got_wild = true;
                    } else if self.grid[r][c] == MULT {
                        let m = self.pick_mult_with_words(words)?;
                        self.multiplier = self.multiplier.saturating_add(m);
                        got = true;
                        got_mult = true;
                    }
                }
            }
            if got {
                self.remaining = 3;
                // Reference scatterStopped has distinct, overlapping pickup
                // sounds. One per type respects their shared 100ms max rate.
                if got_wild {
                    self.emit_cue(Cue::Collect);
                }
                if got_mult {
                    self.emit_cue(Cue::Mult);
                }
            }
            self.set(Phase::Award, now);
            return Ok(());
        }
        if self.mode == Mode::Train {
            for r in 0..5 {
                for c in 0..5 {
                    if self.grid[r][c] == WILD {
                        self.sticky |= 1 << (r * 5 + c)
                    }
                }
            }
        }
        let mut potential = self.grid;
        let mut reels = 0;
        for c in 0..5 {
            if (0..5).any(|r| self.grid[r][c] == VS) {
                reels |= 1 << c;
                for r in 0..5 {
                    potential[r][c] = WILD
                }
            }
        }
        if reels != 0 {
            let ev = evaluate(&potential, &[0; 5], self.bet(), 1);
            let mut participates = false;
            for c in 0..5 {
                if reels & (1 << c) != 0 && (0..5).any(|r| ev.mask & (1 << (r * 5 + c)) != 0) {
                    participates = true
                }
            }
            if participates {
                self.vs_reels = reels;
                for c in 0..5 {
                    if reels & (1 << c) != 0 {
                        self.mults[c] = self.pick_mult_with_words(words)?;
                        self.opponents[c] = self.pick_mult_with_words(words)?;
                    }
                }
                self.set(Phase::Duel, now);
                self.start_duels(now);
                return Ok(());
            }
        }
        self.award(now);
        Ok(())
    }
    fn pick_mult_with_words<W: crate::outcome_random::Words>(
        &mut self,
        words: &mut W,
    ) -> Result<u16, W::Error> {
        let n = crate::outcome_random::below(words, 1000)?;
        let i = if n < 850 {
            crate::outcome_random::below(words, 9)? as usize
        } else if n < 950 {
            9
        } else if n < 985 {
            10
        } else if n < 998 {
            11
        } else {
            12
        };
        Ok(MULTIPLIERS[i])
    }
    fn award(&mut self, now: u32) {
        let mut evaluation_grid = self.grid;
        for column in 0..5 {
            if self.vs_reels & (1 << column) != 0 {
                for row in &mut evaluation_grid {
                    row[column] = WILD;
                }
            }
        }
        self.result = evaluate(
            &evaluation_grid,
            &self.mults,
            self.bet(),
            if self.mode == Mode::Showdown {
                self.multiplier
            } else {
                1
            },
        );
        let cap = self.bet() as u64 * 12500;
        self.last_win = self.result.total.min(cap - self.round_win.min(cap));
        self.round_win += self.last_win;
        self.credits += self.last_win;
        if self.mode != Mode::Base {
            self.bonus_win += self.last_win
        }
        if self.round_win >= cap {
            self.max_win = true;
            self.remaining = 0;
            self.pending = Mode::Base;
        }
        if self.last_win > 0 {
            self.emit_cue(Cue::Win)
        }
        self.set(Phase::Award, now)
    }
    fn finish(&mut self, now: u32) {
        if self.pending != Mode::Base {
            let m = self.pending;
            self.enter(m, now);
            return;
        }
        if self.mode == Mode::Collect && self.remaining == 0 && !self.max_win {
            self.mode = Mode::Showdown;
            self.remaining = 3;
            self.set(Phase::Intro, now);
            self.emit_cue(Cue::Showdown);
            return;
        }
        if self.mode != Mode::Base && (self.remaining == 0 || self.max_win) {
            self.record();
            self.set(Phase::Summary, now);
            return;
        }
        if self.mode == Mode::Base {
            self.record()
        }
        self.set(Phase::Ready, now)
    }
    fn record(&mut self) {
        self.history[self.history_at % 12] = self.round_win;
        self.history_at = self.history_at.wrapping_add(1);
    }
    pub(crate) fn resume_legacy_duels(&mut self, now: u32) {
        self.start_duels(now);
    }
    fn start_duels(&mut self, now: u32) {
        let mut actions = [crate::duel::Duel::EMPTY; 5];
        let mut count = 0;
        for column in 0..5 {
            if self.vs_reels & (1 << column) == 0 {
                continue;
            }
            // Legacy expanded-WILD saves have lost this row. Do not invent one.
            let Some(row) = (0..5).find(|&r| self.grid[r][column] == VS) else {
                continue;
            };
            self.visual_rng ^= self.visual_rng >> 12;
            self.visual_rng ^= self.visual_rng << 25;
            self.visual_rng ^= self.visual_rng >> 27;
            actions[count] = crate::duel::Duel {
                column: column as u8,
                row: row as u8,
                bottom_wins: self.visual_rng.wrapping_mul(2685821657736338717) >> 63 != 0,
                winner: self.mults[column],
                loser: self.opponents[column],
            };
            count += 1;
        }
        self.duels = crate::duel::Sequence::new(&actions[..count], self.turbo, now);
        if count != 0 {
            self.emit_cue(Cue::DuelTrigger);
        } else {
            self.award(now);
        }
    }
    fn tick_duels(&mut self, now: u32) {
        let events = self.duels.tick(now, self.turbo);
        if events.shot {
            self.duel_shot = true;
            self.emit_cue(Cue::Gun);
        }
        if events.normal_shot {
            self.emit_cue(Cue::DuelCocking);
        }
        if events.skull {
            self.emit_cue(Cue::DuelSkull);
        }
        if events.next {
            self.emit_cue(Cue::DuelTrigger);
        }
        if events.finished || self.duels.count == 0 {
            self.award(now);
        }
    }
    /// Presentation controllers publish reference events without changing the
    /// committed grid, outcome RNG, or credit accounting.
    pub fn emit_cue(&mut self, cue: Cue) {
        if self.cue_count == self.cues.len() {
            // Simulation callers may leave audio undrained. Evict the oldest
            // stale event, with an observable counter rather than a panic or
            // silently replacing this frame's final Stop/Win/VS event.
            self.cues[self.cue_head] = None;
            self.cue_head = (self.cue_head + 1) % self.cues.len();
            self.cue_count -= 1;
            self.cue_overflows = self.cue_overflows.saturating_add(1);
        }
        let tail = (self.cue_head + self.cue_count) % self.cues.len();
        self.cues[tail] = Some(cue);
        self.cue_count += 1;
        self.cue = self.cues[self.cue_head];
    }
    pub fn take_cue(&mut self) -> Option<Cue> {
        if self.cue_count == 0 {
            return self.cue.take();
        }
        let cue = self.cues[self.cue_head].take();
        self.cue_head = (self.cue_head + 1) % self.cues.len();
        self.cue_count -= 1;
        self.cue = if self.cue_count > 0 {
            self.cues[self.cue_head]
        } else {
            None
        };
        cue
    }
}

//! Source 1.75.1 VS presentation clock, separate from outcome evaluation.
//! The offline generator supplies at most one action per column, left to right.
//! Original server action order/probabilities are not known by this simulator.
pub const DURATION_US: u32 = 4_633_300;
pub const SKULL_US: u32 = 4_233_300;
pub const FADE_MS: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duel {
    pub column: u8,
    pub row: u8,
    pub bottom_wins: bool,
    pub winner: u16,
    pub loser: u16,
}
impl Duel {
    pub const EMPTY: Self = Self {
        column: 0,
        row: 0,
        bottom_wins: false,
        winner: 2,
        loser: 3,
    };
    pub const fn shot_us(self) -> u32 {
        if self.bottom_wins {
            2_733_300
        } else {
            2_800_000
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sequence {
    pub actions: [Duel; 5],
    pub count: u8,
    /// Actions before this index are complete and retain their final pose.
    pub completed: u8,
    pub source_us: u32,
    pub rate: u16,
    pub clock_ms: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Events {
    pub shot: bool,
    pub normal_shot: bool,
    pub skull: bool,
    pub next: bool,
    pub finished: bool,
}
impl Sequence {
    pub const EMPTY: Self = Self {
        actions: [Duel::EMPTY; 5],
        count: 0,
        completed: 0,
        source_us: 0,
        rate: 1,
        clock_ms: 0,
    };
    pub fn new(actions: &[Duel], turbo: bool, now: u32) -> Self {
        assert!(actions.len() <= 5);
        let mut out = Self::EMPTY;
        out.count = actions.len() as u8;
        out.actions[..actions.len()].copy_from_slice(actions);
        out.rate = if turbo && actions.len() != 5 { 5 } else { 1 };
        out.clock_ms = now;
        out
    }
    pub fn active(&self) -> Option<Duel> {
        (self.completed < self.count).then(|| self.actions[self.completed as usize])
    }
    pub fn progress_at(&self, now: u32) -> u32 {
        if self.active().is_none() {
            return DURATION_US;
        }
        (u64::from(self.source_us)
            + u64::from(now.wrapping_sub(self.clock_ms)) * 1000 * u64::from(self.rate))
        .min(u64::from(DURATION_US)) as u32
    }
    pub fn started(&self) -> &[Duel] {
        &self.actions[..usize::from(
            (self.completed + u8::from(self.completed < self.count)).min(self.count),
        )]
    }
    pub fn mask(&self) -> u8 {
        self.started().iter().fold(0, |m, d| m | (1 << d.column))
    }
    pub fn tick(&mut self, now: u32, turbo: bool) -> Events {
        let Some(action) = self.active() else {
            return Events::default();
        };
        let old = self.source_us;
        self.source_us = self.progress_at(now);
        self.clock_ms = now;
        let mut events = Events {
            shot: old < action.shot_us() && self.source_us >= action.shot_us(),
            normal_shot: old < action.shot_us()
                && self.source_us >= action.shot_us()
                && self.rate == 1,
            skull: old < SKULL_US && self.source_us >= SKULL_US && self.rate == 1,
            ..Events::default()
        };
        if self.source_us == DURATION_US {
            self.completed += 1;
            events.finished = self.completed == self.count;
            events.next = !events.finished;
            if events.next {
                self.source_us = 0;
                self.rate = if turbo && self.count != 5 { 5 } else { 1 };
            }
        }
        events
    }
    /// Caller ticks first, preserving events crossed at the old speed.
    pub fn accelerate(&mut self) {
        self.rate = 500;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fade {
    pub sequence: Sequence,
    pub since: u32,
    pub duration_ms: u32,
}
impl Fade {
    pub const EMPTY: Self = Self {
        sequence: Sequence::EMPTY,
        since: 0,
        duration_ms: 0,
    };
    pub fn alpha(&self, now: u32) -> u8 {
        let elapsed = now.wrapping_sub(self.since);
        if self.duration_ms == 0 || elapsed >= self.duration_ms {
            0
        } else {
            (255 * (self.duration_ms - elapsed) / self.duration_ms) as u8
        }
    }
}

//! Wanted Dead or a Wild's authored reel curves, in symbol units.
//!
//! Reconstructed from the official public 1.75.1 client, not estimated from a
//! video. See `assets/reel-motion-reference.json` for source and timing evidence.
//! This module intentionally does not choose a whole-spin duration: the client
//! also waits for result arrival and aligns the reel strip before its bounce.

/// Normal/turbo modes have separate authored timings, not a shared time scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    Normal,
    Turbo,
}

/// Public client parameters. Times are integer milliseconds; travel is measured
/// in symbols so a caller can scale to the Waveshare's 65-pixel reel pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub reel_stagger_ms: u32,
    pub start_duration_ms: u32,
    pub configured_stop_duration_ms: u32,
    /// The reference ReelBehavior assigns `2 * configured_stop_duration`.
    pub bounce_duration_ms: u32,
    pub cruise_symbols_per_second: f32,
    /// Declared in SpinValues. No direct consumer was found in this client's
    /// ReelBehavior; exporting this value does not insert a synthetic delay.
    pub present_delay_ms: u32,
    pub attention_speed_factor: f32,
    /// `None` is unspecified, not an inferred duration of zero.
    pub attention_duration_ms: Option<u32>,
}

pub const NORMAL: Config = Config {
    reel_stagger_ms: 160,
    start_duration_ms: 400,
    configured_stop_duration_ms: 300,
    bounce_duration_ms: 600,
    cruise_symbols_per_second: 18.0,
    present_delay_ms: 250,
    attention_speed_factor: 0.62,
    attention_duration_ms: None,
};
pub const TURBO: Config = Config {
    reel_stagger_ms: 100,
    start_duration_ms: 200,
    configured_stop_duration_ms: 150,
    bounce_duration_ms: 300,
    cruise_symbols_per_second: 30.0,
    present_delay_ms: 150,
    // Inherited from the generic turbo SpinValues. The game disables the
    // attention duration in turbo, so this factor is normally inactive.
    attention_speed_factor: 0.6,
    attention_duration_ms: Some(0),
};

/// Bonus-buy reel reveals start together; normal-mode presentation metadata is
/// 150ms instead of 250ms. Ordinary free spins use their chosen speed config.
pub const fn config(speed: Speed, bonus_buy_reveal: bool) -> Config {
    let mut value = match speed {
        Speed::Normal => NORMAL,
        Speed::Turbo => TURBO,
    };
    if bonus_buy_reveal {
        value.reel_stagger_ms = 0;
        value.present_delay_ms = 150;
    }
    value
}

impl Config {
    pub const fn reel_start_ms(self, column: u32) -> u32 {
        self.reel_stagger_ms.saturating_mul(column)
    }

    /// Nominal start-animation completion; this is not a result/stop schedule.
    pub const fn reel_started_ms(self, column: u32) -> u32 {
        self.reel_start_ms(column)
            .saturating_add(self.start_duration_ms)
    }

    /// Earliest nominal completion of every start animation in a reel set.
    pub const fn all_started_ms(self, columns: u32) -> u32 {
        if columns == 0 {
            0
        } else {
            self.reel_started_ms(columns - 1)
        }
    }
}

fn progress(t: f32) -> f32 {
    // Callers normally supply elapsed/duration. Handle exceptional values
    // deterministically without introducing libm or a non-no_std dependency.
    if t.is_nan() || t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t
    }
}

/// Authored quadratic Bézier `[0, -1.3, 1]`. Its negative initial travel is the
/// characteristic backwards kick. Do not clamp the output to [0,1].
pub fn start_curve(t: f32) -> f32 {
    let t = progress(t);
    (3.6 * t - 2.6) * t
}

/// Authored stop curve: 12% of time reaches 38% of travel, then an OutBack
/// easing settles at the target. Values above 1 are intentional overshoot.
pub fn stop_curve(t: f32) -> f32 {
    let t = progress(t);
    if t == 0.0 || t == 1.0 {
        return t;
    }
    if t < 0.12 {
        0.38 * t / 0.12
    } else {
        let v = (t - 0.12) / 0.88 - 1.0;
        let out_back = v * v * (2.70158 * v + 1.70158) + 1.0;
        0.38 + 0.62 * out_back
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Waiting,
    Starting,
    Cruising,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelSample {
    pub phase: Phase,
    /// Signed forward travel from the reel's initial position. Positive is the
    /// same strip direction as cruise, so callers retain their chosen screen
    /// projection. This becomes negative during the initial backwards kick.
    pub symbols: f32,
}

/// Sample the start and subsequent cruise independently from result arrival.
/// `elapsed_ms` is relative to the global spin-start time, not the column start.
/// Once the game requests a stop, switch to `sample_bounce` with the actual
/// aligned endpoints; do not concatenate an invented fixed-length spin here.
pub fn sample_start_cruise(config: Config, elapsed_ms: u32, column: u32) -> TravelSample {
    let delay = config.reel_start_ms(column);
    if elapsed_ms < delay {
        return TravelSample {
            phase: Phase::Waiting,
            symbols: 0.0,
        };
    }
    let local_ms = elapsed_ms - delay;
    if local_ms < config.start_duration_ms {
        return TravelSample {
            phase: Phase::Starting,
            symbols: start_curve(local_ms as f32 / config.start_duration_ms as f32),
        };
    }
    TravelSample {
        phase: Phase::Cruising,
        symbols: 1.0
            + config.cruise_symbols_per_second * (local_ms - config.start_duration_ms) as f32
                / 1000.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BounceSample {
    pub symbols: f32,
    /// Signed travel still required to reach the target. This is negative
    /// during overshoot; a virtual-strip renderer must support signed offsets.
    pub remaining_symbols: f32,
    pub finished: bool,
}

/// Sample the authored final bounce between endpoints chosen by the reel-strip
/// alignment logic. Both endpoints use the caller's same absolute symbol units.
/// No total spin time or network wait is assumed by this helper.
pub fn sample_bounce(
    config: Config,
    elapsed_since_bounce_ms: u32,
    begin_symbols: f32,
    end_symbols: f32,
) -> BounceSample {
    let finished = elapsed_since_bounce_ms >= config.bounce_duration_ms;
    let symbols = if finished || config.bounce_duration_ms == 0 {
        end_symbols
    } else {
        let t = elapsed_since_bounce_ms as f32 / config.bounce_duration_ms as f32;
        begin_symbols + (end_symbols - begin_symbols) * stop_curve(t)
    };
    BounceSample {
        symbols,
        remaining_symbols: end_symbols - symbols,
        finished,
    }
}

//! Bounded GPIO-level TE timing only; no refresh programming or synchronization.
//! GPIO/time closures keep edge accounting independently host-testable.

pub const TARGET_PERIODS: usize = 32;
pub const WARMUP_CYCLES: u32 = 2;
pub const TIMEOUT_US: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub min: u32,
    pub average: u32,
    pub max: u32,
}

#[derive(Debug)]
pub struct Report {
    pub period_us: [u32; TARGET_PERIODS],
    pub high_us: [u32; TARGET_PERIODS],
    pub samples: usize,
    pub elapsed_us: u64,
    pub max_poll_gap_us: u64,
    pub rising_edges: u32,
    pub falling_edges: u32,
    pub rejected_cycles: u32,
    pub discarded_warmup: u32,
    pub initial_high: bool,
    pub final_high: bool,
    pub timed_out: bool,
}

impl Report {
    pub fn period_stats(&self) -> Stats {
        stats(&self.period_us[..self.samples])
    }

    pub fn high_stats(&self) -> Stats {
        stats(&self.high_us[..self.samples])
    }

    pub fn low_stats(&self) -> Stats {
        let mut low = [0; TARGET_PERIODS];
        for (i, slot) in low.iter_mut().enumerate().take(self.samples) {
            *slot = self.period_us[i] - self.high_us[i];
        }
        stats(&low[..self.samples])
    }
}

fn stats(values: &[u32]) -> Stats {
    if values.is_empty() {
        return Stats::default();
    }
    Stats {
        min: *values.iter().min().unwrap(),
        average: (values.iter().map(|&v| u64::from(v)).sum::<u64>() / values.len() as u64) as u32,
        max: *values.iter().max().unwrap(),
    }
}

struct Tracker {
    start: u64,
    previous_poll: u64,
    rising_at: Option<u64>,
    high_duration: Option<u64>,
    report: Report,
}

impl Tracker {
    fn new(start: u64, high: bool) -> Self {
        Self {
            start,
            previous_poll: start,
            rising_at: None,
            high_duration: None,
            report: Report {
                period_us: [0; TARGET_PERIODS],
                high_us: [0; TARGET_PERIODS],
                samples: 0,
                elapsed_us: 0,
                max_poll_gap_us: 0,
                rising_edges: 0,
                falling_edges: 0,
                rejected_cycles: 0,
                discarded_warmup: 0,
                initial_high: high,
                final_high: high,
                timed_out: false,
            },
        }
    }

    fn observe(&mut self, now: u64, high: bool) {
        self.report.max_poll_gap_us = self.report.max_poll_gap_us.max(now - self.previous_poll);
        self.previous_poll = now;
        if high == self.report.final_high {
            return;
        }
        self.report.final_high = high;
        if high {
            self.report.rising_edges += 1;
            if let (Some(rise), Some(width)) = (self.rising_at, self.high_duration) {
                let period = now - rise;
                // A complete cycle needs a positive high and low interval.
                if width == 0 || width >= period || period > u32::MAX as u64 {
                    self.report.rejected_cycles += 1;
                } else if self.report.discarded_warmup < WARMUP_CYCLES {
                    self.report.discarded_warmup += 1;
                } else if self.report.samples < TARGET_PERIODS {
                    let at = self.report.samples;
                    self.report.period_us[at] = period as u32;
                    self.report.high_us[at] = width as u32;
                    self.report.samples += 1;
                }
            }
            self.rising_at = Some(now);
            self.high_duration = None;
        } else {
            self.report.falling_edges += 1;
            // An initially high partial pulse has no observed rising edge and
            // is deliberately excluded from complete-cycle measurements.
            if let Some(rise) = self.rising_at {
                self.high_duration = Some(now - rise);
            }
        }
    }

    fn finish(mut self, now: u64) -> Report {
        self.report.elapsed_us = now - self.start;
        self.report.timed_out = self.report.samples < TARGET_PERIODS;
        self.report
    }
}

/// Read the pin, timestamp immediately afterward, and retain complete cycles.
/// The caller must use an initialized, monotonic microsecond timer. No prints,
/// waits, frame writes, or critical section occur during capture. Interrupts
/// stay enabled; max_poll_gap_us is an uncertainty diagnostic, not a guarantee
/// that a narrower pulse was observed. Timeout also handles a stuck TE line.
pub fn measure(mut is_high: impl FnMut() -> bool, mut now_us: impl FnMut() -> u64) -> Report {
    let start = now_us();
    let mut tracker = Tracker::new(start, is_high());
    loop {
        let high = is_high();
        let now = now_us();
        tracker.observe(now, high);
        if tracker.report.samples == TARGET_PERIODS || now - start >= TIMEOUT_US {
            return tracker.finish(now);
        }
        core::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    #[test]
    fn excludes_initial_partial_pulse_and_two_complete_warmup_cycles() {
        let start = u32::MAX as u64 + 50_000;
        let mut tracker = Tracker::new(start, true);
        tracker.observe(start + 100, false);
        for cycle in 0..(TARGET_PERIODS as u64 + WARMUP_CYCLES as u64 + 1) {
            let rise = start + 1_000 + cycle * 16_667;
            tracker.observe(rise, true);
            tracker.observe(rise + 1_200, false);
        }
        let report = tracker.finish(start + 600_000);
        assert_eq!(report.samples, TARGET_PERIODS);
        assert_eq!(report.discarded_warmup, 2);
        assert!(!report.timed_out);
        assert_eq!(
            report.period_stats(),
            Stats {
                min: 16_667,
                average: 16_667,
                max: 16_667
            }
        );
        assert_eq!(
            report.high_stats(),
            Stats {
                min: 1_200,
                average: 1_200,
                max: 1_200
            }
        );
        assert_eq!(
            report.low_stats(),
            Stats {
                min: 15_467,
                average: 15_467,
                max: 15_467
            }
        );
    }

    #[test]
    fn stuck_high_and_low_both_return_at_the_finite_deadline() {
        for high in [false, true] {
            let time = Cell::new(0u64);
            let report = measure(
                || high,
                || {
                    let now = time.get();
                    time.set(now + 10_000);
                    now
                },
            );
            assert!(report.timed_out);
            assert_eq!(report.samples, 0);
            assert_eq!(report.elapsed_us, TIMEOUT_US);
            assert_eq!(report.max_poll_gap_us, 10_000);
            assert_eq!(report.initial_high, high);
            assert_eq!(report.final_high, high);
            assert_eq!(report.period_stats(), Stats::default());
        }
    }

    #[test]
    fn retains_partial_result_and_measures_only_complete_periods() {
        let mut tracker = Tracker::new(0, false);
        for cycle in 0..7u64 {
            tracker.observe(1_000 + cycle * 20_000, true);
            tracker.observe(4_000 + cycle * 20_000, false);
        }
        let report = tracker.finish(TIMEOUT_US);
        assert!(report.timed_out);
        assert_eq!(report.samples, 4);
        assert_eq!(&report.period_us[..4], &[20_000; 4]);
        assert_eq!(&report.high_us[..4], &[3_000; 4]);
        assert_eq!(report.low_stats().average, 17_000);
        assert_eq!(report.rising_edges, 7);
        assert_eq!(report.falling_edges, 7);
    }

    #[test]
    fn zero_width_noise_is_rejected_instead_of_becoming_a_refresh_sample() {
        let mut tracker = Tracker::new(0, false);
        tracker.observe(100, true);
        tracker.observe(100, false);
        tracker.observe(200, true);
        let report = tracker.finish(200);
        assert_eq!(report.rejected_cycles, 1);
        assert_eq!(report.samples, 0);
        assert_eq!(report.discarded_warmup, 0);
    }

    #[test]
    fn live_capture_stops_after_exactly_32_complete_samples_without_assuming_60_hz() {
        let time = Cell::new(0u64);
        let report = measure(
            || time.get() % 12_500 < 2_500,
            || {
                let now = time.get();
                time.set(now + 25);
                now
            },
        );
        assert!(!report.timed_out);
        assert_eq!(report.samples, TARGET_PERIODS);
        assert_eq!(report.discarded_warmup, 2);
        assert_eq!(report.period_stats().average, 12_500);
        assert_eq!(report.high_stats().average, 2_500);
        assert_eq!(report.max_poll_gap_us, 25);
        assert!(report.elapsed_us < TIMEOUT_US);
    }
}

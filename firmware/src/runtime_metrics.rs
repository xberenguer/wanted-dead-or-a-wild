//! Diagnostic accounting only. No render/panel scheduling or source clocks.
use core::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelMetrics {
    pub frames: u32,
    pub last_sequence: u32,
    pub last_push_us: u32,
    pub motion_count: u32,
    pub motion_total_us: u64,
    pub motion_worst_us: u32,
    pub vs_count: u32,
    pub vs_total_us: u64,
    pub vs_worst_us: u32,
}
impl PanelMetrics {
    pub fn motion_average_us(self) -> u32 {
        average(self.motion_count, self.motion_total_us)
    }
    pub fn vs_average_us(self) -> u32 {
        average(self.vs_count, self.vs_total_us)
    }
}
fn average(count: u32, sum: u64) -> u32 {
    if count == 0 {
        0
    } else {
        (sum / u64::from(count)).min(u64::from(u32::MAX)) as u32
    }
}
/// Single core1 publisher; bounded readers. All payload fields are atomics, and
/// SeqCst orders the whole generation/payload protocol without unsafe races.
/// A reader racing publication returns None rather than spinning/blocking audio.
pub struct PanelPublication {
    generation: AtomicU32,
    words: [AtomicU32; 11],
}
impl PanelPublication {
    pub const fn new() -> Self {
        Self {
            generation: AtomicU32::new(0),
            words: [const { AtomicU32::new(0) }; 11],
        }
    }
    pub fn publish(&self, value: PanelMetrics) {
        // Only core1 may call publish. There are no waits/callbacks inside it.
        self.generation.fetch_add(1, Ordering::SeqCst);
        let values = [
            value.frames,
            value.last_sequence,
            value.last_push_us,
            value.motion_count,
            value.motion_total_us as u32,
            (value.motion_total_us >> 32) as u32,
            value.motion_worst_us,
            value.vs_count,
            value.vs_total_us as u32,
            (value.vs_total_us >> 32) as u32,
            value.vs_worst_us,
        ];
        for (word, value) in self.words.iter().zip(values) {
            word.store(value, Ordering::SeqCst);
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
    pub fn try_snapshot(&self) -> Option<PanelMetrics> {
        let before = self.generation.load(Ordering::SeqCst);
        if before & 1 != 0 {
            return None;
        }
        let w = core::array::from_fn::<_, 11, _>(|i| self.words[i].load(Ordering::SeqCst));
        if self.generation.load(Ordering::SeqCst) != before {
            return None;
        }
        Some(PanelMetrics {
            frames: w[0],
            last_sequence: w[1],
            last_push_us: w[2],
            motion_count: w[3],
            motion_total_us: u64::from(w[4]) | u64::from(w[5]) << 32,
            motion_worst_us: w[6],
            vs_count: w[7],
            vs_total_us: u64::from(w[8]) | u64::from(w[9]) << 32,
            vs_worst_us: w[10],
        })
    }
}
/// Counts only consecutive admitted events. A nonmotion job breaks the run;
/// no elapsed gap is filtered out, so real stalls remain visible.
#[derive(Default)]
pub struct CompletionCadence {
    previous: Option<u64>,
    previous_motion: bool,
    pub sum: u64,
    pub count: u32,
    pub worst: u64,
}
impl CompletionCadence {
    pub fn record(&mut self, completed_us: u64, motion: bool) -> bool {
        let measured = motion && self.previous_motion;
        if measured {
            let gap = completed_us - self.previous.unwrap();
            self.sum += gap;
            self.count += 1;
            self.worst = self.worst.max(gap);
        }
        self.previous = Some(completed_us);
        self.previous_motion = motion;
        measured
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    Unchanged,
    Deferred,
    Stored,
    Failed,
    Invalid(u8),
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SaveCommit {
    pub drain_us: u64,
    /// Entire Store.update: encoding/CRC, erase/program and guard overhead.
    pub store_us: u64,
    /// Standalone pumps before/after Store; pumps during drain stay in drain_us.
    pub pump_us: u64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SaveMetrics {
    pub checks: u64,
    pub attempts: u64,
    pub stored: u64,
    pub failed: u64,
    pub deferred: u64,
    pub invalid: u64,
    pub last_invalid: u8,
    pub total_us: u64,
    pub worst_us: u64,
    pub drain_us: u64,
    pub store_us: u64,
    pub pump_us: u64,
    pub accounting_errors: u64,
}
impl SaveMetrics {
    pub fn record(&mut self, total_us: u64, commit: Option<SaveCommit>, result: SaveOutcome) {
        self.checks += 1;
        self.total_us += total_us;
        self.worst_us = self.worst_us.max(total_us);
        match result {
            SaveOutcome::Stored => self.stored += 1,
            SaveOutcome::Failed => self.failed += 1,
            SaveOutcome::Deferred => self.deferred += 1,
            SaveOutcome::Invalid(code) => {
                self.invalid += 1;
                self.last_invalid = code
            }
            SaveOutcome::Unchanged => {}
        }
        let attempted = matches!(result, SaveOutcome::Stored | SaveOutcome::Failed);
        if attempted != commit.is_some() {
            self.accounting_errors += 1;
        }
        if let Some(value) = commit {
            self.attempts += 1;
            self.drain_us += value.drain_us;
            self.store_us += value.store_us;
            self.pump_us += value.pump_us;
            if value
                .drain_us
                .saturating_add(value.store_us)
                .saturating_add(value.pump_us)
                > total_us
            {
                self.accounting_errors += 1;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering as StdOrdering},
        },
        thread,
    };
    fn sample(n: u32) -> PanelMetrics {
        PanelMetrics {
            frames: n,
            last_sequence: n ^ 0x81818181,
            last_push_us: n.wrapping_mul(7),
            motion_count: n,
            motion_total_us: u64::from(n) * 30_001,
            motion_worst_us: n + 30_000,
            vs_count: n / 2,
            vs_total_us: u64::from(n / 2) * 35_005,
            vs_worst_us: n + 35_000,
        }
    }
    #[test]
    fn concurrent_publication_never_mixes_counter_generations() {
        let publication = Arc::new(PanelPublication::new());
        publication.publish(sample(0));
        let done = Arc::new(AtomicBool::new(false));
        let checked = Arc::new(AtomicU32::new(0));
        let p = publication.clone();
        let d = done.clone();
        let acknowledged = checked.clone();
        let writer = thread::spawn(move || {
            for n in 1..=100_000 {
                p.publish(sample(n));
                if n % 1024 == 0 {
                    while acknowledged.load(Ordering::Acquire) < n {
                        thread::yield_now();
                    }
                }
            }
            d.store(true, StdOrdering::Release);
        });
        let mut reads = 0;
        while !done.load(StdOrdering::Acquire) {
            if let Some(v) = publication.try_snapshot() {
                assert_eq!(v, sample(v.frames));
                reads += 1;
                checked.fetch_max(v.frames, Ordering::Release);
            }
        }
        writer.join().unwrap();
        assert_eq!(publication.try_snapshot(), Some(sample(100_000)));
        assert!(reads >= 97);
        assert!(checked.load(Ordering::Acquire) >= 99_328);
    }
    #[test]
    fn generation_wrap_and_busy_reader_are_bounded() {
        let publication = PanelPublication::new();
        publication.generation.store(u32::MAX - 1, Ordering::SeqCst);
        publication.publish(sample(42));
        assert_eq!(publication.generation.load(Ordering::SeqCst), 0);
        assert_eq!(publication.try_snapshot(), Some(sample(42)));
        publication.generation.store(1, Ordering::SeqCst);
        assert_eq!(publication.try_snapshot(), None);
    }
    #[test]
    fn long_cumulative_microseconds_retain_high_word_and_zero_count_has_zero_average() {
        let p = PanelPublication::new();
        let mut v = sample(100_000);
        v.motion_total_us = (1u64 << 40) + 17;
        v.vs_total_us = (1u64 << 39) + 19;
        p.publish(v);
        assert_eq!(p.try_snapshot(), Some(v));
        assert_eq!(PanelMetrics::default().motion_average_us(), 0);
    }
    #[test]
    fn admission_excludes_both_boundaries_and_preserves_real_stalls() {
        let mut c = CompletionCadence::default();
        assert!(!c.record(0, false));
        assert!(!c.record(10, true));
        assert!(c.record(30_010, true));
        assert!(!c.record(50_000, false));
        assert!(!c.record(9_000_000, true));
        assert!(c.record(9_030_000, true));
        assert!(c.record(9_130_000, true));
        assert_eq!((c.count, c.sum, c.worst), (3, 160_000, 100_000));
    }
    #[test]
    fn save_phases_count_real_callbacks_and_remain_disjoint() {
        let mut s = SaveMetrics::default();
        for _ in 0..10_000 {
            s.record(2, None, SaveOutcome::Unchanged)
        }
        s.record(3, None, SaveOutcome::Deferred);
        s.record(4, None, SaveOutcome::Invalid(2));
        s.record(
            100,
            Some(SaveCommit {
                drain_us: 15,
                store_us: 70,
                pump_us: 8,
            }),
            SaveOutcome::Failed,
        );
        s.record(
            90,
            Some(SaveCommit {
                drain_us: 4,
                store_us: 72,
                pump_us: 7,
            }),
            SaveOutcome::Stored,
        );
        assert_eq!(
            (
                s.checks, s.attempts, s.stored, s.failed, s.deferred, s.invalid
            ),
            (10_004, 2, 1, 1, 1, 1)
        );
        assert_eq!(
            (
                s.total_us,
                s.drain_us,
                s.store_us,
                s.pump_us,
                s.worst_us,
                s.last_invalid
            ),
            (20_197, 19, 142, 15, 100, 2)
        );
        assert_eq!(s.accounting_errors, 0);
    }
    #[test]
    fn inconsistent_phase_accounting_is_reported_instead_of_disguised() {
        let mut s = SaveMetrics::default();
        s.record(
            2,
            Some(SaveCommit {
                drain_us: 4,
                ..SaveCommit::default()
            }),
            SaveOutcome::Unchanged,
        );
        assert_eq!(s.accounting_errors, 2);
    }
    #[test]
    fn exact_raw_sums_support_window_averages_but_cumulative_worst_is_not_window_worst() {
        let a = PanelMetrics {
            motion_count: 10,
            motion_total_us: 300_001,
            motion_worst_us: 90_000,
            ..PanelMetrics::default()
        };
        let b = PanelMetrics {
            motion_count: 12,
            motion_total_us: 360_004,
            motion_worst_us: 90_000,
            ..a
        };
        assert_eq!(
            (b.motion_total_us - a.motion_total_us) / u64::from(b.motion_count - a.motion_count),
            30_001
        );
        assert_eq!(b.motion_worst_us, 90_000);
    }
}

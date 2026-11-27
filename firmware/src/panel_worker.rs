//! Two-buffer, zero-copy framebuffer handoff between the rendering CPU and
//! panel CPU. A snapshot may share an immutable queued/reading frame and keeps
//! it pinned after the worker finishes, while the other slot keeps rendering.
use core::{
    cell::UnsafeCell,
    marker::PhantomData,
    sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering},
};
const PIXELS: usize = 466 * 466;
const FREE: u8 = 0;
const DRAWING: u8 = 1;
const READY: u8 = 2;
const READING: u8 = 3;
const PINNED: u8 = 0x80;
const OWNER: u8 = !PINNED;
const fn crc32_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut index = 0;
    while index < table.len() {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = (value >> 1) ^ if value & 1 != 0 { 0xedb8_8320 } else { 0 };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}
const CRC32: [u32; 256] = crc32_table();
fn crc32_byte(crc: u32, byte: u8) -> u32 {
    (crc >> 8) ^ CRC32[((crc ^ u32::from(byte)) & 255) as usize]
}
#[derive(Clone, Copy)]
pub enum Update {
    Full,
    Game { bonus_header: bool },
    Reels,
    ReelsVs,
}
#[derive(Clone, Copy)]
struct Job {
    sequence: u32,
    update: Update,
    brightness: u8,
}
struct Slot {
    address: AtomicUsize,
    state: AtomicU8,
    valid_frame: AtomicBool,
    job: UnsafeCell<Job>,
}
impl Slot {
    const fn new() -> Self {
        Self {
            address: AtomicUsize::new(0),
            state: AtomicU8::new(FREE),
            valid_frame: AtomicBool::new(false),
            job: UnsafeCell::new(Job {
                sequence: 0,
                update: Update::Full,
                brightness: 0,
            }),
        }
    }
}
// SAFETY: job is written only by the single producer while state is DRAWING;
// READY Release publishes it, the reader acquires it and keeps state READING
// until its immutable framebuffer references expire. The PINNED bit is in the
// SAME atomic state word: snapshot CAS can pin FREE/READY/READING but never a
// DRAWING slot. Worker completion clears only ownership bits, preserving PIN;
// snapshot drop clears only PIN, preserving an outstanding worker ownership.
// The commuting RMW releases permit FREE -> DRAWING only after BOTH readers
// have ended all references. valid_frame is cleared before any mutable view,
// and prevents an abandoned partial draw from becoming a snapshot. Addresses never change
// after initialization. The shared ESP32-S3 PSRAM cache plus memw emitted by the
// atomic ordering makes framebuffer writes visible before the reader uses them.
unsafe impl Sync for Slot {}
static SLOTS: [Slot; 2] = [Slot::new(), Slot::new()];
static INITIALIZED: AtomicBool = AtomicBool::new(false);
static SNAPSHOT_HELD: AtomicBool = AtomicBool::new(false);
static COMMITTED: AtomicU32 = AtomicU32::new(0);
static LAST_PUSH_US: AtomicU32 = AtomicU32::new(0);
static MOTION_COUNT: AtomicU32 = AtomicU32::new(0);
static MOTION_AVG_US: AtomicU32 = AtomicU32::new(0);
static MOTION_WORST_US: AtomicU32 = AtomicU32::new(0);
static VS_COUNT: AtomicU32 = AtomicU32::new(0);
static VS_AVG_US: AtomicU32 = AtomicU32::new(0);
static VS_WORST_US: AtomicU32 = AtomicU32::new(0);
#[derive(Default)]
struct CompletionCadence {
    previous: Option<u64>,
    previous_motion: bool,
    sum: u64,
    count: u32,
    worst: u64,
}
impl CompletionCadence {
    /// Only consecutive completed reel-only transfers count. Full/Game jobs
    /// break the motion sequence, excluding idle/scene transitions. No large
    /// motion gap is silently filtered out: actual stalls remain measurable.
    fn record(&mut self, completed_us: u64, motion: bool) -> bool {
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
pub struct FramePool {
    next: usize,
    sequence: u32,
    last_frame: Option<usize>,
    _single_cpu: PhantomData<*mut ()>,
}
pub struct DrawFrame<'a> {
    pool: &'a mut FramePool,
    slot: usize,
    submitted: bool,
}
/// An immutable logical canvas pinned independently of the producer borrow.
/// No allocation or framebuffer copy. Like FramePool, it is !Send and !Sync:
/// only the rendering CPU may acquire, stream, and drop USB snapshots.
/// A worker may still transmit this canvas; both readers are immutable.
pub struct SnapshotGuard {
    slot: usize,
    sequence: u32,
    _single_cpu: PhantomData<*mut ()>,
}
struct ReadFrame {
    slot: usize,
    job: Job,
}
impl FramePool {
    /// Claim two disjoint, aligned, initialized PSRAM framebuffer arrays.
    /// # Safety
    /// Both allocations must live forever and callers must relinquish every other
    /// reference/pointer access to them. Only this one FramePool may be created.
    pub unsafe fn new(first: *mut [u16; PIXELS], second: *mut [u16; PIXELS]) -> Self {
        assert!(!first.is_null() && !second.is_null());
        assert!((first as usize).is_multiple_of(2) && (second as usize).is_multiple_of(2));
        assert!((first as usize).abs_diff(second as usize) >= PIXELS * 2);
        assert!(
            INITIALIZED
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        );
        SLOTS[0].address.store(first as usize, Ordering::Release);
        SLOTS[1].address.store(second as usize, Ordering::Release);
        Self {
            next: 0,
            sequence: 0,
            last_frame: None,
            _single_cpu: PhantomData,
        }
    }
    pub fn acquire(&mut self) -> Option<DrawFrame<'_>> {
        for index in [self.next, 1 - self.next] {
            if SLOTS[index]
                .state
                .compare_exchange(FREE, DRAWING, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
            {
                // Before returning any mutable framebuffer view. A subsequently
                // abandoned draw must never expose partial pixels as last_frame.
                SLOTS[index].valid_frame.store(false, Ordering::Relaxed);
                self.next = 1 - index;
                return Some(DrawFrame {
                    pool: self,
                    slot: index,
                    submitted: false,
                });
            }
        }
        None
    }
    pub fn idle(&self) -> bool {
        // Worker-idle, not "no guards exist". A snapshot can stay pinned across
        // flash operations after every queued/in-flight panel transfer drains.
        SLOTS
            .iter()
            .all(|s| !matches!(s.state.load(Ordering::Acquire) & OWNER, READY | READING))
    }
    /// Drain queued transfers before flash writes. FlashStorage's auto-park then
    /// stops an idle worker, never a worker holding an SDK peripheral lock.
    pub fn wait_idle(&self, mut poll: impl FnMut()) {
        while !self.idle() {
            poll();
            core::hint::spin_loop();
        }
    }
    /// Pin the last fully submitted logical canvas, even while READY/READING.
    /// Returns None before the first submit, while another snapshot is held,
    /// or if that slot was acquired then abandoned with partial pixels. Does
    /// not fall back to an older frame and does not wait/copy. The returned
    /// guard does NOT borrow this pool, so its other slot remains usable.
    pub fn snapshot(&self) -> Option<SnapshotGuard> {
        let index = self.last_frame?;
        SNAPSHOT_HELD
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()?;
        let slot = &SLOTS[index];
        loop {
            let state = slot.state.load(Ordering::Acquire);
            if state & PINNED != 0 || !matches!(state & OWNER, FREE | READY | READING) {
                SNAPSHOT_HELD.store(false, Ordering::Release);
                return None;
            }
            if slot
                .state
                .compare_exchange_weak(state, state | PINNED, Ordering::AcqRel, Ordering::Acquire)
                .is_err()
            {
                // Only the sole worker can concurrently move READY -> READING
                // -> FREE. The producer is borrowed for this entire acquisition.
                continue;
            }
            if !slot.valid_frame.load(Ordering::Acquire) {
                slot.state.fetch_and(OWNER, Ordering::Release);
                SNAPSHOT_HELD.store(false, Ordering::Release);
                return None;
            }
            // SAFETY: PIN excludes any future DRAWING owner. READY/READING
            // job/pixels are already immutable; FREE's last valid job is too.
            let sequence = unsafe { (*slot.job.get()).sequence };
            return Some(SnapshotGuard {
                slot: index,
                sequence,
                _single_cpu: PhantomData,
            });
        }
    }
}
impl SnapshotGuard {
    pub fn index(&self) -> usize {
        self.slot
    }
    pub fn sequence(&self) -> u32 {
        self.sequence
    }
    pub fn pixels(&self) -> &[u16; PIXELS] {
        // SAFETY: this guard owns PIN from successful CAS until drop. Its
        // reference is tied to &self and cannot survive the unpinning drop.
        unsafe { &*(SLOTS[self.slot].address.load(Ordering::Relaxed) as *const [u16; PIXELS]) }
    }
    /// CRC-32/ISO-HDLC of the exact RGB565LE USB payload. This optional QA pass
    /// reads the pinned image once without copying/allocating. Poll before each
    /// <=512-byte chunk so audio keeps pumping; actual device cost is measured
    /// by the caller. Other-slot rendering and the worker remain permitted.
    pub fn crc32_le(&self, mut poll: impl FnMut()) -> u32 {
        let mut crc = !0;
        for block in self.pixels().chunks(256) {
            poll();
            for &pixel in block {
                let bytes = pixel.to_le_bytes();
                crc = crc32_byte(crc, bytes[0]);
                crc = crc32_byte(crc, bytes[1]);
            }
        }
        !crc
    }
}
impl Drop for SnapshotGuard {
    fn drop(&mut self) {
        // Do not store a remembered ownership state: worker start/completion
        // may race this release. Clearing only PIN commutes with worker drop.
        SLOTS[self.slot].state.fetch_and(OWNER, Ordering::Release);
        SNAPSHOT_HELD.store(false, Ordering::Release);
    }
}
impl DrawFrame<'_> {
    pub fn index(&self) -> usize {
        self.slot
    }
    pub fn pixels(&mut self) -> &mut [u16; PIXELS] {
        // SAFETY: FREE->DRAWING acquired exclusive ownership; this scoped mutable
        // reference cannot outlive the guard or coexist with a submitted reader.
        unsafe { &mut *(SLOTS[self.slot].address.load(Ordering::Relaxed) as *mut [u16; PIXELS]) }
    }
    pub fn submit(mut self, update: Update, brightness: u8) {
        self.pool.sequence = self.pool.sequence.wrapping_add(1);
        // SAFETY: no worker reads a DRAWING slot; initialization is published below.
        unsafe {
            *SLOTS[self.slot].job.get() = Job {
                sequence: self.pool.sequence,
                update,
                brightness,
            };
        }
        self.pool.last_frame = Some(self.slot);
        self.submitted = true;
        SLOTS[self.slot].valid_frame.store(true, Ordering::Relaxed);
        SLOTS[self.slot].state.store(READY, Ordering::Release);
    }
}
impl Drop for DrawFrame<'_> {
    fn drop(&mut self) {
        if !self.submitted {
            SLOTS[self.slot].state.store(FREE, Ordering::Release)
        }
    }
}
fn take_job() -> Option<ReadFrame> {
    let mut oldest: Option<(usize, Job)> = None;
    for (index, slot) in SLOTS.iter().enumerate() {
        if slot.state.load(Ordering::Acquire) & OWNER == READY {
            // SAFETY: READY job stays immutable until this single reader consumes it.
            let job = unsafe { *slot.job.get() };
            if oldest.is_none_or(|(_, old)| (job.sequence.wrapping_sub(old.sequence) as i32) < 0) {
                oldest = Some((index, job));
            }
        }
    }
    let (index, job) = oldest?;
    let state = SLOTS[index].state.load(Ordering::Acquire);
    if state & OWNER == READY
        && SLOTS[index]
            .state
            .compare_exchange(
                state,
                READING | (state & PINNED),
                Ordering::Acquire,
                Ordering::Relaxed,
            )
            .is_ok()
    {
        Some(ReadFrame { slot: index, job })
    } else {
        None
    }
}
impl ReadFrame {
    fn pixels(&self) -> &[u16; PIXELS] {
        // SAFETY: READING excludes the producer until this guard is dropped.
        unsafe { &*(SLOTS[self.slot].address.load(Ordering::Relaxed) as *const [u16; PIXELS]) }
    }
}
impl Drop for ReadFrame {
    fn drop(&mut self) {
        // Release worker ownership only, retaining a concurrent USB reader.
        SLOTS[self.slot].state.fetch_and(PINNED, Ordering::Release);
    }
}
pub fn metrics() -> (u32, u32) {
    let frames = COMMITTED.load(Ordering::Acquire);
    (frames, LAST_PUSH_US.load(Ordering::Relaxed))
}
/// Intervals between actual panel-transfer completions, not render starts or
/// queued frames. Values are (interval count, average microseconds, worst gap).
pub fn cadence() -> (u32, u32, u32) {
    let count = MOTION_COUNT.load(Ordering::Acquire);
    (
        count,
        MOTION_AVG_US.load(Ordering::Relaxed),
        MOTION_WORST_US.load(Ordering::Relaxed),
    )
}
pub fn vs_cadence() -> (u32, u32, u32) {
    let count = VS_COUNT.load(Ordering::Acquire);
    (
        count,
        VS_AVG_US.load(Ordering::Relaxed),
        VS_WORST_US.load(Ordering::Relaxed),
    )
}
#[cfg(not(test))]
pub fn run(mut panel: crate::panel::Panel) -> ! {
    use esp_hal::{delay::Delay, time::Instant};
    use wanted_round::render::{DEAD_COUNTER_RECT, REEL_HEIGHT, REEL_WIDTH, REEL_X, REEL_Y};
    let mut cadence = CompletionCadence::default();
    let mut vs_cadence = CompletionCadence::default();
    loop {
        if let Some(frame) = take_job() {
            let start = Instant::now();
            panel.set_brightness(frame.job.brightness);
            let pixels = frame.pixels();
            match frame.job.update {
                Update::Full => panel.present(pixels, false, || {}),
                Update::Reels | Update::ReelsVs => panel.present_logical_rect(
                    pixels,
                    false,
                    REEL_X as usize,
                    REEL_Y as usize,
                    REEL_WIDTH as usize,
                    REEL_HEIGHT as usize,
                    || {},
                ),
                Update::Game { bonus_header } => {
                    panel.present_logical_rect(
                        pixels,
                        false,
                        REEL_X as usize,
                        REEL_Y as usize,
                        REEL_WIDTH as usize,
                        REEL_HEIGHT as usize,
                        || {},
                    );
                    panel.present_logical_rect(pixels, false, 108, 398, 252, 68, || {});
                    if bonus_header {
                        let (x, y, w, h) = DEAD_COUNTER_RECT;
                        panel.present_logical_rect(
                            pixels,
                            false,
                            x as usize,
                            y as usize,
                            w as usize,
                            h as usize,
                            || {},
                        );
                    }
                }
            }
            LAST_PUSH_US.store(start.elapsed().as_micros() as u32, Ordering::Relaxed);
            let completed_us = Instant::now().duration_since_epoch().as_micros();
            if cadence.record(
                completed_us,
                matches!(frame.job.update, Update::Reels | Update::ReelsVs),
            ) {
                MOTION_AVG_US.store(
                    (cadence.sum / cadence.count as u64).min(u32::MAX as u64) as u32,
                    Ordering::Relaxed,
                );
                MOTION_WORST_US.store(cadence.worst.min(u32::MAX as u64) as u32, Ordering::Relaxed);
                MOTION_COUNT.store(cadence.count, Ordering::Release);
            }
            if vs_cadence.record(completed_us, matches!(frame.job.update, Update::ReelsVs)) {
                VS_AVG_US.store(
                    (vs_cadence.sum / vs_cadence.count as u64).min(u32::MAX as u64) as u32,
                    Ordering::Relaxed,
                );
                VS_WORST_US.store(
                    vs_cadence.worst.min(u32::MAX as u64) as u32,
                    Ordering::Relaxed,
                );
                VS_COUNT.store(vs_cadence.count, Ordering::Release);
            }
            COMMITTED.fetch_add(1, Ordering::Release);
            drop(frame);
        } else {
            Delay::new().delay_micros(20);
        }
    }
}
#[cfg(test)]
#[path = "panel_worker_snapshot_tests.rs"]
mod snapshot_tests;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completion_cadence_excludes_scene_and_idle_transitions_without_hiding_motion_stalls() {
        let mut cadence = CompletionCadence::default();
        assert!(!cadence.record(1_000, false));
        assert!(!cadence.record(20_000, true));
        assert!(cadence.record(50_000, true));
        assert_eq!(
            (cadence.count, cadence.sum, cadence.worst),
            (1, 30_000, 30_000)
        );
        assert!(!cadence.record(90_000, false));
        assert!(!cadence.record(900_000, true));
        assert!(cadence.record(931_000, true));
        assert_eq!(
            (cadence.count, cadence.sum, cadence.worst),
            (2, 61_000, 31_000)
        );
        assert!(cadence.record(1_431_000, true));
        assert_eq!(
            (cadence.count, cadence.sum, cadence.worst),
            (3, 561_000, 500_000)
        );
    }
    #[test]
    fn producer_and_reader_never_own_the_same_framebuffer() {
        let (_lock, mut pool) = snapshot_tests::new_pool();
        let mut a = pool.acquire().unwrap();
        let a_index = a.index();
        a.pixels()[17] = 0xabcd;
        a.submit(Update::Full, 10);
        let mut b = pool.acquire().unwrap();
        let b_index = b.index();
        assert_ne!(a_index, b_index);
        b.pixels()[17] = 0x1234;
        b.submit(Update::Reels, 10);
        assert!(pool.acquire().is_none());
        assert!(!pool.idle());
        let reading = take_job().unwrap();
        assert_eq!(reading.slot, a_index);
        assert_eq!(reading.pixels()[17], 0xabcd);
        assert!(pool.acquire().is_none());
        drop(reading);
        let draw = pool.acquire().unwrap();
        assert_eq!(draw.index(), a_index);
        drop(draw);
        let reading = take_job().unwrap();
        assert_eq!(reading.slot, b_index);
        assert_eq!(reading.pixels()[17], 0x1234);
        let snapshot = pool.snapshot().unwrap();
        assert_eq!(snapshot.pixels()[17], 0x1234);
        drop(reading);
        assert!(pool.idle());
        drop(snapshot);
        for i in 0..1000 {
            let mut draw = pool.acquire().unwrap();
            draw.pixels()[0] = i;
            draw.submit(
                Update::Game {
                    bonus_header: false,
                },
                10,
            );
            let read = take_job().unwrap();
            assert_eq!(read.pixels()[0], i);
            drop(read);
        }
        pool.wait_idle(|| panic!("all jobs should be returned"));

        // Exercise the same release/acquire ownership transitions with a real
        // concurrent reader rather than relying only on sequential modelling.
        let done = AtomicBool::new(false);
        let read_count = AtomicU32::new(0);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                loop {
                    if let Some(frame) = take_job() {
                        let data = frame.pixels();
                        let marker = data[0];
                        assert_eq!(data[PIXELS - 1], marker ^ 0xffff);
                        read_count.fetch_add(1, Ordering::Relaxed);
                        drop(frame);
                    } else if done.load(Ordering::Acquire) {
                        break;
                    } else {
                        std::thread::yield_now();
                    }
                }
            });
            for marker in 0..4096u16 {
                loop {
                    if let Some(mut frame) = pool.acquire() {
                        let data = frame.pixels();
                        data[0] = marker;
                        data[PIXELS - 1] = marker ^ 0xffff;
                        frame.submit(Update::Reels, 10);
                        break;
                    }
                    std::thread::yield_now();
                }
            }
            done.store(true, Ordering::Release);
        });
        assert_eq!(read_count.load(Ordering::Relaxed), 4096);
        assert!(pool.idle());
    }
}

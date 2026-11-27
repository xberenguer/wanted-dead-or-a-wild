//! Persistent Train sticky clocks. Advance from one shared original engine
//! delta, once per update; drawing a second framebuffer never advances time.
//! Mask sync preserves existing cells and queues each new cell independently.
//! The 50-byte compact native resume is explicitly phase-quantized; the RAM
//! snapshot retains original f64 accumulators and diagnostic loop counts.
use crate::{
    game::Mode,
    win_presentation::{TileClock, TileSnapshot},
};
pub const CELLS: usize = 25;
pub const GRID_MASK: u32 = (1 << CELLS) - 1;
pub const COMPACT_BYTES: usize = CELLS * 2;
pub const STICKY_DELAY_SECONDS: f64 = 0.1;
pub const STICKY_DURATION_SECONDS: f64 = (1. / 30.) * 25.;
pub const COMPACT_PHASE_ERROR_SECONDS: f64 = STICKY_DURATION_SECONDS * 0.5 / 511.;
pub const COMPACT_DELAY_ERROR_SECONDS: f64 = STICKY_DELAY_SECONDS * 0.5 / 16383.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Delta,
    Mask,
    Snapshot,
    Compact,
}
/// Literal original hxd.Timer defaults and smoothing. Menu visibility is not a
/// clock input. A separately proven engine pause can skip the animator update;
/// the timer itself still follows its explicit wall-update calls.
#[derive(Clone, Copy, Debug)]
pub struct SourceTimer {
    dt: f64,
}
impl Default for SourceTimer {
    fn default() -> Self {
        Self::new()
    }
}
impl SourceTimer {
    pub const fn new() -> Self {
        Self { dt: 1. / 60. }
    }
    pub fn dt(&self) -> f64 {
        self.dt
    }
    pub fn snapshot(&self) -> f64 {
        self.dt
    }
    pub fn restore(dt: f64) -> Result<Self, Error> {
        if !dt.is_finite() || !(0. ..0.5).contains(&dt) {
            return Err(Error::Snapshot);
        }
        Ok(Self { dt })
    }
    /// One call per Timer.update equivalent. A gap >= .5 seconds retains the
    /// previous engine delta; it does not catch the animation up by wall age.
    pub fn elapsed(&mut self, seconds: f64) -> Result<f64, Error> {
        if !seconds.is_finite() || seconds < 0. {
            return Err(Error::Delta);
        }
        if seconds < 0.5 {
            self.dt = seconds + 0.95 * (self.dt - seconds);
        }
        Ok(self.dt)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskChanges {
    pub added: u32,
    pub removed: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Update {
    pub frame_changed: u32,
    pub loop_completed: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StickyDraw {
    pub row: u8,
    pub column: u8,
    pub frame: u16,
}
#[derive(Clone, Copy, Debug)]
pub struct StickySnapshot {
    pub mode: Mode,
    pub mask: u32,
    pub cells: [Option<TileSnapshot>; CELLS],
}
#[derive(Clone, Copy, Debug)]
pub struct StickyClocks {
    mode: Mode,
    mask: u32,
    cells: [Option<TileClock>; CELLS],
}
impl Default for StickyClocks {
    fn default() -> Self {
        Self::new()
    }
}
impl StickyClocks {
    pub const fn new() -> Self {
        Self {
            mode: Mode::Base,
            mask: 0,
            cells: [None; CELLS],
        }
    }
    /// Call when the authoritative native sticky mask changes. Only Train owns
    /// these clocks. Existing bits survive spins, menus and repeated syncs;
    /// removed bits are dropped and a later re-added bit gets its own 100ms
    /// source queue delay. Source SuperTurbo is not enabled by native Turbo.
    pub fn sync(&mut self, mask: u32, mode: Mode) -> Result<MaskChanges, Error> {
        if mask & !GRID_MASK != 0 {
            return Err(Error::Mask);
        }
        let mask = if mode == Mode::Train { mask } else { 0 };
        let change = MaskChanges {
            added: mask & !self.mask,
            removed: self.mask & !mask,
        };
        for i in 0..CELLS {
            let bit = 1 << i;
            if change.removed & bit != 0 {
                self.cells[i] = None;
            }
            if change.added & bit != 0 {
                self.cells[i] = Some(TileClock::sticky(false));
            }
        }
        self.mode = mode;
        self.mask = mask;
        Ok(change)
    }
    /// Advance all clocks exactly once using an ALREADY smoothed engine delta.
    /// Do not call this from per-cell or per-framebuffer drawing functions.
    pub fn advance_once(&mut self, engine_delta: f64) -> Result<Update, Error> {
        if !engine_delta.is_finite() || engine_delta < 0. {
            return Err(Error::Delta);
        }
        let mut result = Update::default();
        for (i, clock) in self.cells.iter_mut().enumerate() {
            let Some(clock) = clock else {
                continue;
            };
            let old = clock.frame();
            if clock.advance(engine_delta).map_err(|_| Error::Delta)? {
                result.loop_completed |= 1 << i;
            }
            if clock.frame() != old {
                result.frame_changed |= 1 << i;
            }
        }
        Ok(result)
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn mask(&self) -> u32 {
        self.mask
    }
    /// Playing includes a loop's held endpoint; it excludes the queue delay.
    pub fn active_mask(&self) -> u32 {
        self.selected_mask(|c| c.active())
    }
    pub fn pending_mask(&self) -> u32 {
        self.selected_mask(|c| c.pending())
    }
    /// Suppress a cell's static WILD only when its genuine frame is drawable.
    pub fn draw_mask(&self) -> u32 {
        self.selected_mask(|c| c.frame().is_some())
    }
    fn selected_mask(&self, predicate: impl Fn(&TileClock) -> bool) -> u32 {
        self.cells.iter().enumerate().fold(0, |mask, (i, c)| {
            mask | if c.as_ref().is_some_and(&predicate) {
                1 << i
            } else {
                0
            }
        })
    }
    pub fn frame(&self, row: usize, column: usize) -> Option<u16> {
        if row >= 5 || column >= 5 {
            return None;
        }
        self.cells[row * 5 + column].as_ref()?.frame()
    }
    /// Current row-major CPU composition order. The source creation order is
    /// established, but its final camera/depth-sorted draw order is under audit.
    /// Grouping by frame would independently change overlapping glow pixels.
    pub fn draws(&self) -> impl Iterator<Item = StickyDraw> + '_ {
        self.cells.iter().enumerate().filter_map(|(i, c)| {
            Some(StickyDraw {
                row: (i / 5) as u8,
                column: (i % 5) as u8,
                frame: c.as_ref()?.frame()?,
            })
        })
    }
    pub fn snapshot(&self) -> StickySnapshot {
        StickySnapshot {
            mode: self.mode,
            mask: self.mask,
            cells: self.cells.map(|c| c.map(|v| v.snapshot())),
        }
    }
    /// Exact native RAM snapshot. This is not a claim about original-server
    /// restore payloads; the original browser does not save this Rust layout.
    pub fn restore(snapshot: StickySnapshot) -> Result<Self, Error> {
        if snapshot.mask & !GRID_MASK != 0 || (snapshot.mode != Mode::Train && snapshot.mask != 0) {
            return Err(Error::Snapshot);
        }
        let mut cells = [None; CELLS];
        for (i, item) in snapshot.cells.into_iter().enumerate() {
            if item.is_some() != (snapshot.mask & (1 << i) != 0) {
                return Err(Error::Snapshot);
            }
            if let Some(s) = item {
                if s.frames != 25
                    || s.fps != 30
                    || !s.looping
                    || !s.active
                    || !s.delay_remaining.is_finite()
                    || !(0. ..=STICKY_DELAY_SECONDS).contains(&s.delay_remaining)
                    || !s.clip_remaining.is_finite()
                    || !(0. ..=STICKY_DURATION_SECONDS).contains(&s.clip_remaining)
                    || (s.delay_remaining > 0.
                        && (s.displayed.is_some() || s.clip_remaining != STICKY_DURATION_SECONDS))
                {
                    return Err(Error::Snapshot);
                }
                cells[i] = Some(TileClock::restore(s).map_err(|_| Error::Snapshot)?);
            }
        }
        Ok(Self {
            mode: snapshot.mode,
            mask: snapshot.mask,
            cells,
        })
    }
    /// Local 50-byte resume adaptation: pending delay uses 14 bits; playing
    /// clips retain their displayed frame plus a 9-bit remaining-phase value.
    /// Phase error is <=0.816ms, pending-delay error <=3.052us. Diagnostic loop
    /// counts reset. Timer.dt must be saved separately for cadence continuity.
    pub fn compact_snapshot(&self) -> [u8; COMPACT_BYTES] {
        let mut bytes = [0; COMPACT_BYTES];
        for (i, clock) in self.cells.iter().enumerate() {
            let Some(clock) = clock else {
                continue;
            };
            let s = clock.snapshot();
            let word = if let Some(frame) = s.displayed {
                let phase = (s.clip_remaining / STICKY_DURATION_SECONDS * 511. + 0.5)
                    .clamp(0., 511.) as u16;
                0x8000 | (frame << 9) | phase
            } else {
                let delay = (s.delay_remaining / STICKY_DELAY_SECONDS * 16383. + 0.5)
                    .clamp(0., 16383.) as u16;
                0x4000 | delay
            };
            bytes[i * 2..i * 2 + 2].copy_from_slice(&word.to_le_bytes());
        }
        bytes
    }
    pub fn restore_compact(
        mask: u32,
        mode: Mode,
        bytes: &[u8; COMPACT_BYTES],
    ) -> Result<Self, Error> {
        if mask & !GRID_MASK != 0 || (mode != Mode::Train && mask != 0) {
            return Err(Error::Compact);
        }
        let mut cells = [None; CELLS];
        for (i, cell) in cells.iter_mut().enumerate() {
            let word = u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
            if (word != 0) != (mask & (1 << i) != 0) {
                return Err(Error::Compact);
            }
            if word == 0 {
                continue;
            }
            let (delay, remaining, displayed) = match word & 0xc000 {
                0x4000 => (
                    f64::from(word & 0x3fff) / 16383. * STICKY_DELAY_SECONDS,
                    STICKY_DURATION_SECONDS,
                    None,
                ),
                0x8000 => {
                    let frame = (word >> 9) & 31;
                    let phase = word & 511;
                    if frame >= 25 {
                        return Err(Error::Compact);
                    }
                    // A quantized phase must intersect the displayed frame's
                    // source interval. The loop boundary is the deliberate
                    // exception: remaining reset, last frame24 stays visible.
                    let lower = (1. - f64::from(frame + 1) / 25.) * 511. - 0.5;
                    let upper = (1. - f64::from(frame) / 25.) * 511. + 0.5;
                    let coherent =
                        f64::from(phase) >= lower - 1e-10 && f64::from(phase) <= upper + 1e-10;
                    if !coherent && !(frame == 24 && phase == 511) {
                        return Err(Error::Compact);
                    }
                    (
                        0.,
                        f64::from(phase) / 511. * STICKY_DURATION_SECONDS,
                        Some(frame),
                    )
                }
                _ => return Err(Error::Compact),
            };
            *cell = Some(TileSnapshot {
                frames: 25,
                fps: 30,
                looping: true,
                delay_remaining: delay,
                clip_remaining: remaining,
                active: true,
                displayed,
                loops: 0,
            });
        }
        Self::restore(StickySnapshot { mode, mask, cells }).map_err(|_| Error::Compact)
    }
}

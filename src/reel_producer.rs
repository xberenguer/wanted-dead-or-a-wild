//! Retained native reel producer. Source topology/lifetime rules
//! run against explicit NativePolicy travel and strip choices, not recovered
//! original registration/strips or original network result timing.
pub use crate::reel_objects as retained;
use retained::{Bindings, Fresh, Handle, Retained, depth};
#[path = "reel_producer/native.rs"]
pub mod native;
#[path = "reel_producer/render_bridge.rs"]
pub mod render_bridge;

pub type Grid = [[u8; 5]; 5];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Model(retained::Error),
    Input,
    State,
    Gap,
    Unsupported,
    FinalMismatch,
    Callback,
}
impl From<retained::Error> for Error {
    fn from(e: retained::Error) -> Self {
        Self::Model(e)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub pitch_x: f64,
    pub pitch_y: f64,
    pub animation_z: f64,
    pub symbol_z: [f64; 17],
    pub keep_stenciled: bool,
}
impl Config {
    pub const fn wanted_backings() -> Self {
        Self {
            pitch_x: 0.55,
            pitch_y: 0.5,
            animation_z: 0.001,
            symbol_z: [0.; 17],
            keep_stenciled: false,
        }
    }
    fn valid(self) -> bool {
        self.pitch_x > 0.
            && self.pitch_y > 0.
            && [self.pitch_x, self.pitch_y, self.animation_z]
                .iter()
                .all(|x| x.is_finite())
            && self
                .symbol_z
                .iter()
                .all(|x| x.is_finite() && x.abs() < 0.01)
    }
}
/// Frozen local policy from the actual native spin admission. The hash is the
/// existing renderer's exact deterministic filler; it consumes no outcome RNG.
/// Candidate contents use physical virtual indices, explicitly a native policy,
/// rather than pretending these are the unknown source circular reel strips.
#[derive(Clone, Copy, Debug)]
pub struct NativePolicy {
    pub previous: Grid,
    pub landed: Grid,
    pub filler_seed: u64,
    pub targets: [u32; 5],
}
impl NativePolicy {
    pub fn symbol(&self, column: usize, index: i32) -> u8 {
        if (0..5).contains(&index) {
            self.previous[index as usize][column]
        } else if (0..5).contains(&(index + self.targets[column] as i32)) {
            self.landed[(index + self.targets[column] as i32) as usize][column]
        } else {
            let x = (index as i64 as u64).wrapping_mul(0x9e3779b97f4a7c15)
                ^ self.filler_seed
                ^ (column as u64 * 17);
            1 + ((x ^ (x >> 32)) % 10) as u8
        }
    }
    fn valid(self) -> bool {
        self.previous
            .iter()
            .flatten()
            .chain(self.landed.iter().flatten())
            .all(|x| *x < 17)
            && self
                .targets
                .iter()
                .all(|x| *x >= 7 && *x < i32::MAX as u32 - 8)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub symbols: f64,
    pub started: bool,
    pub finished: bool,
    pub movement: depth::Movement,
}
#[derive(Clone, Copy, Debug)]
pub enum Boundary {
    /// Active map cleared BEFORE rr.reset/animator cancellation. Peer resets its
    /// real object-owned presentation state, not a new per-cell actor instance.
    ResetCleared(Handle),
    AnimatorCancel(Handle),
    ResetFinished(Handle),
    /// Literal reparent → eager update(0) → reattach. Peer may synchronously invoke
    /// real old callbacks while parentless. No callback-generation suppression.
    Eager(Handle),
    Created(Handle),
    Movement(Handle),
    ColumnSpliced(u8),
    /// setGrid's final resetBlur pass includes retained matching symbols; it
    /// does not cancel their animators, return them to a pool or allocate UIDs.
    ResetBlur(Handle),
    /// Source endReel resets blur/updates all7, publishes central landings, then
    /// sortReel reparents in BottomRight reverse column order.
    EndReelUpdate(Handle),
    Landed {
        object: Handle,
        column: u8,
        row: u8,
    },
}
/// Synchronous ordered bridge into real animator/actor peers. Null hooks create
/// no fake completions/activity. Hooks may mutate the retained model through
/// the documented actual-object APIs at precisely the publication boundary.
pub trait Hooks<const N: usize, const K: usize> {
    fn at(&mut self, event: Boundary, model: &mut Retained<N, K>) -> Result<(), Error>;
    /// Mirror a completed actual parent write, without advancing a clock or
    /// publishing a fabricated source event. Existing peers default to no-op.
    fn parent_written(
        &mut self,
        _object: Handle,
        _model: &mut Retained<N, K>,
    ) -> Result<(), Error> {
        Ok(())
    }
}
pub struct NoHooks;
impl<const N: usize, const K: usize> Hooks<N, K> for NoHooks {
    fn at(&mut self, _: Boundary, _: &mut Retained<N, K>) -> Result<(), Error> {
        Ok(())
    }
}
#[derive(Clone, Copy, Debug)]
struct Deferred {
    object: Handle,
    when: f64,
    stenciled: bool,
}
/// Small producer state; caller separately owns the in-place Retained arena.
/// No arrays of frames, RNG, money, actor clocks or mutable Game references.
pub struct Producer {
    config: Config,
    policy: Option<NativePolicy>,
    first: [i32; 5],
    travel: [f64; 5],
    started: [bool; 5],
    stopped: [bool; 5],
    deferred: [Option<Deferred>; 35],
    deferred_len: usize,
    spin_token: u64,
    completed_token: Option<u64>,
    settled: Bindings,
    fault: bool,
}
impl Producer {
    pub fn new(config: Config) -> Result<Self, Error> {
        if !config.valid() {
            return Err(Error::Input);
        }
        Ok(Self {
            config,
            policy: None,
            first: [0; 5],
            travel: [0.; 5],
            started: [false; 5],
            stopped: [true; 5],
            deferred: [None; 35],
            deferred_len: 0,
            spin_token: 0,
            completed_token: None,
            settled: Bindings { cells: [None; 25] },
            fault: false,
        })
    }
    pub fn stopped_mask(&self) -> u8 {
        self.stopped
            .iter()
            .enumerate()
            .fold(0, |m, (c, v)| m | if *v { 1 << c } else { 0 })
    }
    pub fn spin_token(&self) -> u64 {
        self.spin_token
    }
    pub fn completed_token(&self) -> Option<u64> {
        self.completed_token
    }
    pub fn settled_cells(&self) -> Bindings {
        self.settled
    }
    pub fn running(&self) -> bool {
        self.policy.is_some() && !self.stopped.iter().all(|x| *x)
    }
    pub fn faulted(&self) -> bool {
        self.fault
    }
    pub fn first_virtual(&self, column: usize) -> Option<i32> {
        self.first.get(column).copied()
    }
    fn xy(&self, column: usize, row: usize, height: usize) -> (f64, f64) {
        (
            0.5 * self.config.pitch_x + column as f64 * self.config.pitch_x
                - self.config.pitch_x * 2.5,
            -(0.5 * self.config.pitch_y + row as f64 * self.config.pitch_y
                - self.config.pitch_y * height as f64 * 0.5),
        )
    }
    fn fresh(&self) -> Fresh {
        Fresh {
            x: 0.,
            y: 0.,
            z: 0.,
            resting_z: 0.,
            visible: true,
            layer: 0,
            flags: 0,
            stenciled: Some(false),
        }
    }
    fn cell(column: usize, row: usize, height: u8) -> depth::Cell {
        depth::Cell {
            width: 5,
            height,
            column: column as u8,
            row: row as u8,
        }
    }
    fn make<const N: usize, const K: usize, H: Hooks<N, K>>(
        &self,
        m: &mut Retained<N, K>,
        kind: u8,
        hooks: &mut H,
    ) -> Result<Handle, Error> {
        let h = m.checkout(kind, self.fresh())?;
        m.parent_write(h, true)?;
        hooks.parent_written(h, m)?;
        hooks.at(Boundary::Created(h), m)?;
        Ok(h)
    }
    /// Actual initial setGrid creation and sortGrid. Registrations must already
    /// have been initialized once in their declared provenance order.
    pub fn seed<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        grid: Grid,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if self.policy.is_some()
            || m.grid().cells().iter().any(Option::is_some)
            || grid.iter().flatten().any(|x| *x >= 17)
        {
            return Err(Error::State);
        }
        let mut cells = [None; 25];
        for i in 0..25 {
            cells[i] = Some(self.make(m, grid[i / 5][i % 5], hooks)?)
        }
        m.replace_grid(5, &cells)?;
        self.sort_grid(m, hooks)?;
        for (i, h) in cells.into_iter().enumerate() {
            let (x, y) = self.xy(i % 5, i / 5, 5);
            m.depth_event(depth::Event::Position {
                object: h.unwrap(),
                x,
                y,
            })?;
            m.stencil(h.unwrap(), self.config.keep_stenciled)?;
        }
        let b = m.freeze_visible();
        m.bind_settled(b)?;
        self.settled = b;
        Ok(())
    }
    /// Source setReel(..., null, currentGrid): keep the observed settled holders,
    /// sort/reparent with eager update(0), position, then reset blur. This is an
    /// explicit lifecycle event, never a way to reconstruct missing history or
    /// replace holders by comparing a later result. Strip-data/resetPatched
    /// arithmetic remains the separately declared native scheduling policy.
    pub fn rebind_current<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        current: Grid,
        hooks: &mut H,
    ) -> Result<(), Error> {
        let result = self.rebind_current_inner(m, current, hooks);
        if result.is_err() {
            self.fault = true;
        }
        result
    }
    fn rebind_current_inner<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        current: Grid,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if self.fault || self.running() || self.deferred_len != 0 || m.grid().height() != 5 {
            return Err(Error::State);
        }
        let bindings = m.freeze_visible();
        for (index, object) in bindings.cells.iter().enumerate() {
            let object = object.ok_or(Error::State)?;
            if m.state(object)?.kind != current[index / 5][index % 5] {
                return Err(Error::FinalMismatch);
            }
        }
        self.sort_grid(m, hooks)?;
        for (index, object) in bindings.cells.iter().enumerate() {
            let (x, y) = self.xy(index % 5, index / 5, 5);
            m.depth_event(depth::Event::Position {
                object: object.unwrap(),
                x,
                y,
            })?;
        }
        for object in bindings.cells.iter().flatten() {
            hooks.at(Boundary::ResetBlur(*object), m)?;
        }
        m.bind_settled(bindings)?;
        self.settled = bindings;
        Ok(())
    }
    fn sort_grid<const N: usize, const K: usize, H: Hooks<N, K>>(
        &self,
        m: &mut Retained<N, K>,
        hooks: &mut H,
    ) -> Result<(), Error> {
        // Source comparator `(a.z-b.z)|0`: supported backingz/cellε all differ <1,
        // hence stable original row-major traversal; do NOT sort by floating Z.
        let b = m.freeze_visible();
        for (i, h) in b.cells.into_iter().enumerate() {
            if let Some(h) = h {
                if m.state(h)?.pose.attached {
                    m.parent_write(h, false)?;
                    hooks.parent_written(h, m)?;
                    hooks.at(Boundary::Eager(h), m)?;
                    m.parent_write(h, true)?;
                    hooks.parent_written(h, m)?;
                }
                let kind = m.state(h)?.kind;
                m.depth_event(depth::Event::GridSortWrite {
                    object: h,
                    cell: Self::cell(i % 5, i / 5, 5),
                    offset: 0.,
                    symbol_z: self.config.symbol_z[kind as usize],
                })?;
            }
        }
        Ok(())
    }
    pub fn remove_symbol<const N: usize, const K: usize, H: Hooks<N, K>>(
        &self,
        m: &mut Retained<N, K>,
        h: Handle,
        hooks: &mut H,
    ) -> Result<(), Error> {
        m.begin_remove(h)?;
        hooks.at(Boundary::ResetCleared(h), m)?;
        m.depth_event(depth::Event::ResetPose { object: h })?;
        m.depth_event(depth::Event::Visibility {
            object: h,
            visible: true,
        })?;
        m.flags(h, 0)?;
        m.stencil(h, false)?;
        hooks.at(Boundary::AnimatorCancel(h), m)?;
        m.depth_event(depth::Event::ResetResting { object: h })?;
        hooks.at(Boundary::ResetFinished(h), m)?;
        if m.finish_remove(h)? {
            m.parent_write(h, false)?;
            hooks.parent_written(h, m)?
        }
        Ok(())
    }
    /// Real activity API: target an exported pooled handle, never the live cell.
    pub fn activate<const N: usize, const K: usize, H: Hooks<N, K>>(
        &self,
        m: &mut Retained<N, K>,
        object: Handle,
        bring_front: bool,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if bring_front {
            if m.state(object)?.pose.attached {
                m.parent_write(object, false)?;
                hooks.parent_written(object, m)?;
                hooks.at(Boundary::Eager(object), m)?;
                m.parent_write(object, true)?;
                hooks.parent_written(object, m)?
            }
            m.depth_event(depth::Event::BringFrontWrite {
                object,
                offset: self.config.animation_z,
            })?;
        }
        m.activate_after_front_work(object)?;
        Ok(())
    }
    pub fn deactivate<const N: usize, const K: usize>(
        &self,
        m: &mut Retained<N, K>,
        object: Handle,
        restore_z: bool,
    ) -> Result<(), Error> {
        if m.state(object)?.references.is_some() {
            if restore_z {
                let z = m.state(object)?.pose.resting_z;
                m.depth_event(depth::Event::ZWrite { object, z })?
            }
            m.deactivate(object)?
        }
        Ok(())
    }
    /// Called from actual spin admission, not by matching a later final grid.
    pub fn begin<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        policy: NativePolicy,
        token: u64,
        hooks: &mut H,
    ) -> Result<(), Error> {
        let result = self.begin_inner(m, policy, token, hooks);
        if result.is_err() {
            self.fault = true
        }
        result
    }
    fn begin_inner<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        policy: NativePolicy,
        token: u64,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if self.fault
            || self.running()
            || m.grid().height() != 5
            || !policy.valid()
            || token <= self.spin_token
        {
            return Err(Error::State);
        }
        for i in 0..25 {
            let h = m.grid().cells()[i].ok_or(Error::State)?;
            if m.state(h)?.kind != policy.previous[i / 5][i % 5] {
                return Err(Error::FinalMismatch);
            }
        }
        self.policy = Some(policy);
        self.spin_token = token;
        self.completed_token = None;
        self.travel = [0.; 5];
        self.first = [-1; 5];
        self.started = [false; 5];
        self.stopped = [false; 5];
        // Actual Legacy.start writes 5-row depths before addMarginRows.
        for c in 0..5 {
            for r in 0..5 {
                let h = m.grid().at(c, r).unwrap();
                let s = m.state(h)?;
                m.depth_event(depth::Event::Movement {
                    object: h,
                    operation: depth::Movement::StartBeforeMargins,
                    cell: Self::cell(c, r, 5),
                    x: s.pose.x,
                    y: s.pose.y,
                    visible: s.flags & 4 == 0,
                    symbol_z: self.config.symbol_z[s.kind as usize],
                })?;
                m.stencil(h, true)?;
                hooks.at(Boundary::Movement(h), m)?;
            }
        }
        // Top and bottom creation/deactivation happen in separate source row loops.
        let old = m.freeze_visible();
        let mut top = [None; 5];
        let mut bottom = [None; 5];
        for (r, out, base, dy) in [(0, &mut top, 0, 1.), (6, &mut bottom, 4, -1.)] {
            for c in 0..5 {
                let h = self.make(m, policy.symbol(c, if r == 0 { -1 } else { 5 }), hooks)?;
                let b = m.state(old.at(base, c).unwrap())?;
                m.depth_event(depth::Event::Position {
                    object: h,
                    x: b.pose.x,
                    y: b.pose.y + dy * self.config.pitch_y,
                })?;
                m.depth_event(depth::Event::Visibility {
                    object: h,
                    visible: false,
                })?;
                m.stencil(h, true)?;
                self.deactivate(m, h, true)?;
                out[c] = Some(h);
            }
            if r == 0 {
                m.prepend(*out)?
            } else {
                m.append(*out)?
            }
        }
        Ok(())
    }
    /// One actual native/source traversal. No draw call may advance this producer.
    /// Large deltas >3symbols are refused; no fabricated intermediate updates.
    pub fn advance<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        samples: [Sample; 5],
        source_dt: f64,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.advance_inner(m, samples, source_dt, hooks);
        if result.is_err() {
            self.fault = true
        }
        result
    }
    fn advance_inner<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        samples: [Sample; 5],
        dt: f64,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if !dt.is_finite() || dt < 0. {
            return Err(Error::Input);
        }
        // Literal scheduled array: callback then splice; incremented traversal index
        // skips the shifted next item. New callbacks can append synchronously.
        let mut i = 0;
        while i < self.deferred_len {
            let mut d = self.deferred[i].unwrap();
            d.when -= dt;
            self.deferred[i] = Some(d);
            i += 1;
            if d.when <= 0. {
                m.stencil(d.object, d.stenciled)?;
                self.deferred.copy_within(i..self.deferred_len, i - 1);
                self.deferred_len -= 1;
                self.deferred[self.deferred_len] = None;
            }
        }
        let Some(policy) = self.policy else {
            return Ok(());
        };
        // Preflight all movement limits before emitting any column mutation.
        for (c, s) in samples.iter().enumerate() {
            if !s.symbols.is_finite()
                || (!self.stopped[c] && (s.symbols - self.travel[c]).abs() > 3.)
            {
                return Err(Error::Gap);
            }
            if self.stopped[c] && (!s.finished || s.symbols != self.travel[c]) {
                return Err(Error::State);
            }
        }
        for (c, s) in samples.into_iter().enumerate() {
            if self.stopped[c] || !s.started {
                continue;
            }
            self.started[c] = true;
            let delta = (s.symbols - self.travel[c]) * self.config.pitch_y;
            self.travel[c] = s.symbols;
            let mut col = [None; 7];
            let mut max_y = f64::NEG_INFINITY;
            let mut removed = [None; 7];
            let mut n = 0;
            let threshold = -3. * self.config.pitch_y - (self.config.pitch_y - 1e-6);
            for r in 0..7 {
                let h = m.grid().at(c, r).ok_or(Error::State)?;
                col[r] = Some(h);
                let state = m.state(h)?;
                let y = state.pose.y - delta;
                max_y = max_y.max(y);
                m.depth_event(depth::Event::Movement {
                    object: h,
                    operation: s.movement,
                    cell: Self::cell(c, r, 7),
                    x: state.pose.x,
                    y,
                    visible: state.flags & 4 == 0,
                    symbol_z: self.config.symbol_z[state.kind as usize],
                })?;
                m.stencil(h, true)?;
                hooks.at(Boundary::Movement(h), m)?;
                if y <= threshold {
                    removed[n] = Some(h);
                    n += 1;
                }
            }
            if n > 0 {
                // Source assumes retiring bottom suffix and prepends all newborns. This is
                // checked rather than silently rearranging an unsupported arbitrary view.
                if removed[..n] != col[7 - n..] {
                    return Err(Error::Unsupported);
                }
                for h in removed[..n].iter().flatten() {
                    if m.state(*h)?.pose.attached {
                        self.remove_symbol(m, *h, hooks)?
                    }
                }
                let mut newborn = [None; 7];
                for (i, slot) in newborn[..n].iter_mut().enumerate() {
                    *slot = Some(self.make(
                        m,
                        policy.symbol(c, self.first[c] - n as i32 + i as i32),
                        hooks,
                    )?)
                }
                for (i, h) in newborn[..n].iter().flatten().enumerate() {
                    let x = self.xy(c, 0, 7).0;
                    let y = max_y + self.config.pitch_y * (n - i) as f64;
                    m.depth_event(depth::Event::Position { object: *h, x, y })?;
                    m.stencil(*h, true)?;
                    m.depth_event(depth::Event::Visibility {
                        object: *h,
                        visible: true,
                    })?;
                }
                newborn[n..].copy_from_slice(&col[..7 - n]);
                m.set_column(c, &newborn)?;
                self.first[c] -= n as i32;
                hooks.at(Boundary::ColumnSpliced(c as u8), m)?;
            }
            if s.finished {
                if s.symbols != policy.targets[c] as f64 {
                    return Err(Error::FinalMismatch);
                }
                for r in 0..7 {
                    let h = m.grid().at(c, r).unwrap();
                    m.flags(h, m.state(h)?.flags & !3)?;
                    hooks.at(Boundary::EndReelUpdate(h), m)?;
                    if self.deferred_len == 35 {
                        return Err(Error::State);
                    }
                    self.deferred[self.deferred_len] = Some(Deferred {
                        object: h,
                        when: 0.,
                        stenciled: self.config.keep_stenciled || r == 0 || r == 6,
                    });
                    self.deferred_len += 1;
                }
                let mut settled = self.settled;
                for r in 0..5 {
                    let h = m.grid().at(c, r + 1).unwrap();
                    if m.state(h)?.kind != policy.landed[r][c] {
                        return Err(Error::FinalMismatch);
                    }
                    settled.cells[r * 5 + c] = Some(h);
                    hooks.at(
                        Boundary::Landed {
                            object: h,
                            column: c as u8,
                            row: r as u8,
                        },
                        m,
                    )?;
                }
                self.settled = settled;
                // BottomRight sortReel reverses this column, without Z/resting writes.
                for r in (0..7).rev() {
                    let h = m.grid().at(c, r).unwrap();
                    if m.state(h)?.pose.attached {
                        m.parent_write(h, false)?;
                        hooks.parent_written(h, m)?;
                        hooks.at(Boundary::Eager(h), m)?;
                        m.parent_write(h, true)?;
                        hooks.parent_written(h, m)?;
                    }
                    m.depth_event(depth::Event::SortReel { object: h })?;
                }
                self.stopped[c] = true;
            }
        }
        Ok(())
    }
    /// Explicit native completion/view boundary AFTER all endReel callbacks. Its
    /// placement is native policy; do not label it the networked source future.
    pub fn complete_view<const N: usize, const K: usize, H: Hooks<N, K>>(
        &mut self,
        m: &mut Retained<N, K>,
        hooks: &mut H,
    ) -> Result<(), Error> {
        if self.fault || self.policy.is_none() || !self.stopped.iter().all(|x| *x) {
            return Err(Error::State);
        }
        let result = (|| {
            for r in [0, 6] {
                for c in 0..5 {
                    self.remove_symbol(m, m.grid().at(c, r).unwrap(), hooks)?;
                }
            }
            m.center_to_five()?;
            m.bind_settled(self.settled)?;
            self.sort_grid(m, hooks)?;
            self.completed_token = Some(self.spin_token);
            self.policy = None;
            Ok(())
        })();
        if result.is_err() {
            self.fault = true
        }
        result
    }
    pub fn freeze_award<const N: usize, const K: usize>(
        &self,
        m: &Retained<N, K>,
        token: u64,
    ) -> Result<Bindings, Error> {
        if self.completed_token != Some(token) || self.running() || self.fault {
            return Err(Error::State);
        }
        Ok(m.freeze_visible())
    }
}

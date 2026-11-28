//! Per-material original ordinary ProgressShader playback. Source registration
//! timers and material snapshot/UID traversal belong to the containing scene.
//! Gate callbacks pause the SAME Nt update before its live-array loop resumes.
use crate::win_presentation::LineVariant;
const SEGMENTS: usize = 4;
const PATHS: usize = 15;
const MATERIALS: usize = PATHS * SEGMENTS;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Mask,
    Count,
    Rows,
    Material,
    Delta,
    Updating,
    State,
    Capacity,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    Material(Error),
    Asset(crate::win_assets::Error<E>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    GateReady,
    Removed,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub progress: f64,
    pub direction: i8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub shown: bool,
    pub ending: bool,
    pub erasing: bool,
    pub gate_ready: bool,
    pub removed: bool,
    pub attached: bool,
}
mod engine;
pub mod owners;
use core::mem::MaybeUninit;
use engine::{END_CAP, Kind, Node, Prepare, Shader};
#[derive(Clone, Copy, Debug)]
enum Part {
    Scheduled,
    Active,
    Commit,
}
#[derive(Clone, Copy, Debug)]
struct Update {
    material: usize,
    delta: f64,
    index: usize,
    part: Part,
    prepare: Option<Prepare>,
}
#[derive(Clone, Copy, Debug)]
struct EndGroup {
    live: bool,
    left: u8,
    armed: bool,
    cleaned: bool,
    constructing: bool,
    first_id: u32,
    material: usize,
    axis: u8,
    prepare: Option<Prepare>,
    stage: u8,
}
impl EndGroup {
    const EMPTY: Self = Self {
        live: false,
        left: 0,
        armed: false,
        cleaned: false,
        constructing: false,
        first_id: 0,
        material: 0,
        axis: 0,
        prepare: None,
        stage: 0,
    };
}
#[derive(Clone, Debug)]
pub struct Actor {
    variant: LineVariant,
    paths: u16,
    rows: [[u8; 5]; PATHS],
    shaders: [Shader; MATERIALS],
    start_left: u8,
    groups: [EndGroup; END_CAP],
    jobs: [u8; END_CAP],
    job_len: usize,
    waiting: [u8; END_CAP],
    waiting_len: usize,
    next_id: u32,
    run_duration: Option<f64>,
    state: State,
    trigger_present: bool,
    pending_gate: bool,
    pending_removed: bool,
    pending_cleanups: u8,
    show_pending: bool,
    update: Option<Update>,
}
impl Actor {
    /// Simultaneous admitted removal joins. A full arena returns Capacity
    /// before changing the old presentation; no request or future is dropped.
    pub const END_CAPACITY: usize = END_CAP;
    pub fn new(
        variant: LineVariant,
        mask: u32,
        count: u8,
        rows: [[u8; 5]; PATHS],
    ) -> Result<Self, Error> {
        let mut out = MaybeUninit::uninit();
        Self::initialize(&mut out, variant, mask, count, rows)?;
        Ok(unsafe { out.assume_init() })
    }
    /// Initialize a renderer-owned PSRAM slot without a whole-Actor temporary.
    /// End capacity bounds simultaneous source removal joins, never timing.
    pub fn initialize(
        storage: &mut MaybeUninit<Self>,
        variant: LineVariant,
        mask: u32,
        count: u8,
        rows: [[u8; 5]; PATHS],
    ) -> Result<&mut Self, Error> {
        if mask & !((1 << 25) - 1) != 0 {
            return Err(Error::Mask);
        }
        if count > 75 {
            return Err(Error::Count);
        }
        if rows.iter().flatten().any(|&r| r >= 5) {
            return Err(Error::Rows);
        }
        let mut paths = 0u16;
        // Literal getLinesFromWin has no candidates for count0; any column
        // beyond width5 eliminates all candidates. Native summaries reach75.
        if (1..=5).contains(&count) {
            for (i, row) in rows.iter().enumerate() {
                if (0..usize::from(count)).all(|c| mask & (1 << (usize::from(row[c]) * 5 + c)) != 0)
                {
                    paths |= 1 << i;
                }
            }
        }
        let p = storage.as_mut_ptr();
        unsafe {
            core::ptr::addr_of_mut!((*p).variant).write(variant);
            core::ptr::addr_of_mut!((*p).paths).write(paths);
            core::ptr::addr_of_mut!((*p).rows).write(rows);
            for i in 0..MATERIALS {
                core::ptr::addr_of_mut!((*p).shaders)
                    .cast::<Shader>()
                    .add(i)
                    .write(Shader::EMPTY);
            }
            core::ptr::addr_of_mut!((*p).start_left).write(paths.count_ones() as u8 * 4);
            core::ptr::addr_of_mut!((*p).groups).write([EndGroup::EMPTY; END_CAP]);
            core::ptr::addr_of_mut!((*p).jobs).write([0; END_CAP]);
            core::ptr::addr_of_mut!((*p).job_len).write(0);
            core::ptr::addr_of_mut!((*p).waiting).write([0; END_CAP]);
            core::ptr::addr_of_mut!((*p).waiting_len).write(0);
            core::ptr::addr_of_mut!((*p).next_id).write(1);
            let duration = if paths == 0 { None } else {
                let config = variant.config();
                Some((0..4).map(|segment| config.reveal_seconds + segment as f64 * config.start_column_delay).fold(0., f64::max))
            };
            core::ptr::addr_of_mut!((*p).run_duration).write(duration);
            core::ptr::addr_of_mut!((*p).state).write(State {
                shown: paths == 0,
                ending: false,
                erasing: false,
                gate_ready: false,
                removed: false,
                attached: paths != 0,
            });
            core::ptr::addr_of_mut!((*p).trigger_present).write(true);
            core::ptr::addr_of_mut!((*p).pending_gate).write(false);
            core::ptr::addr_of_mut!((*p).pending_removed).write(false);
            core::ptr::addr_of_mut!((*p).pending_cleanups).write(0);
            core::ptr::addr_of_mut!((*p).show_pending).write(false);
            core::ptr::addr_of_mut!((*p).update).write(None);
            let out = &mut *p;
            for material in 0..MATERIALS {
                if out.selected(material) {
                    let id = out.next_id;
                    out.next_id += 1;
                    let delay = (material % 4) as f64 * variant.config().start_column_delay;
                    let shader = &mut out.shaders[material];
                    shader
                        .add(id, Kind::Reveal, 0, delay)
                        .map_err(|_| Error::State)?;
                    if delay > 0. {
                        shader.schedule(id).map_err(|_| Error::State)?;
                    } else {
                        let prep = shader.prepare(id).map_err(|_| Error::State)?;
                        shader.finish_prepare(prep).map_err(|_| Error::State)?;
                    }
                }
            }
            if paths == 0 && variant.config().completion_override.is_none() {
                out.ready();
            }
            Ok(out)
        }
    }
    fn selected(&self, material: usize) -> bool {
        self.paths & (1 << (material / 4)) != 0
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn variant(&self) -> LineVariant {
        self.variant
    }
    pub fn run_duration(&self) -> Option<f64> {
        self.run_duration
    }
    pub fn paths(&self) -> u16 {
        self.paths
    }
    pub fn rows(&self, path: usize) -> Option<[u8; 5]> {
        (path < PATHS && self.paths & (1 << path) != 0).then(|| self.rows[path])
    }
    fn material(&self, path: usize, segment: usize) -> Result<usize, Error> {
        if path >= PATHS || segment >= SEGMENTS || self.paths & (1 << path) == 0 {
            return Err(Error::Material);
        }
        Ok(path * SEGMENTS + segment)
    }
    /// Source Shader fields commit only AFTER its Nt.update returns, including
    /// all synchronous completion callbacks. Rendering never advances them.
    pub fn pose(&self, path: usize, segment: usize) -> Option<Pose> {
        let m = self.material(path, segment).ok()?;
        let v = self.shaders[m].committed;
        Some(Pose {
            progress: v[0],
            direction: if v[1] < 0. { -1 } else { 1 },
        })
    }
    /// Exposes the distinct Nt vector for callback/source verification.
    pub fn tween_values(&self, path: usize, segment: usize) -> Option<[f64; 2]> {
        Some(self.shaders[self.material(path, segment).ok()?].value)
    }
    /// Immutable render adapter: the caller supplies the actual model-owner
    /// projected quad and pass order. No masks, material ordering, stencil or
    /// animation time are inferred from Game::Award or a framebuffer pass.
    pub fn draw_material<R: crate::body_player::ReadAt>(
        &self,
        path: usize,
        segment: usize,
        quad: crate::win_assets::Quad,
        player: &mut crate::win_assets::Player<'_, R>,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        clip: crate::win_assets::Rect,
        compressed: &mut [u8],
        cache: &mut crate::win_assets::RowCache<'_>,
    ) -> Result<usize, DrawError<R::Error>> {
        let p = self
            .pose(path, segment)
            .ok_or(DrawError::Material(Error::Material))?;
        if !self.state.attached {
            return Ok(0);
        }
        player
            .draw_line_quad(
                quad,
                crate::win_assets::LinePose {
                    progress: p.progress as f32,
                    direction: p.direction,
                },
                dst,
                stride,
                height,
                clip,
                compressed,
                cache,
            )
            .map_err(DrawError::Asset)
    }
    fn ready(&mut self) {
        if self.trigger_present && !self.state.gate_ready {
            self.state.gate_ready = true;
            self.pending_gate = true;
        }
    }
    /// Invoke only from this registration's actual configured Component.after
    /// callback. No private Award-age or guessed line-duration timer is used.
    pub fn override_fired(&mut self) -> Result<(), Error> {
        if self.variant.config().completion_override.is_none() {
            return Err(Error::State);
        }
        self.ready();
        Ok(())
    }
    fn removed(&mut self) {
        if !self.state.removed {
            self.state.removed = true;
            self.state.attached = false;
            self.pending_removed = true;
        }
    }
    fn complete_group(&mut self, group: usize) {
        if self.groups[group].armed && self.groups[group].left == 0 {
            if !self.groups[group].cleaned {
                self.groups[group].cleaned = true;
                self.pending_cleanups += 1;
            }
            if !self.groups[group].constructing {
                self.groups[group].live = false;
            }
            self.removed();
        }
    }
    /// Every removeInstance join runs lookup/material cleanup, even after its
    /// one-shot completeTrigger was resolved by an earlier removal. The owner
    /// consumes these before delivering the next external callback.
    pub(crate) fn take_cleanups(&mut self) -> u8 {
        core::mem::replace(&mut self.pending_cleanups, 0)
    }
    fn resolved(&mut self, node: Node) -> Result<(), Error> {
        // Both true and false tween resolutions complete source inParallel.
        if node.group == 0 {
            self.start_left = self.start_left.checked_sub(1).ok_or(Error::State)?;
            if self.start_left == 0 {
                self.show_pending = true;
                if self.variant.config().completion_override.is_none() {
                    self.ready();
                }
            }
        } else {
            let i = usize::from(node.group - 1);
            let g = &mut self.groups[i];
            if !g.live {
                return Err(Error::State);
            }
            g.left = g.left.checked_sub(1).ok_or(Error::State)?;
            self.complete_group(i);
        }
        Ok(())
    }
    /// Register one actual G_.end callback. Drain next_event before proceeding
    /// to another source operation: cancellation may pause this SAME end call
    /// before its replacement tween is appended. Reentrant calls are stacked;
    /// callbacks registered before show run in original registration order.
    pub fn request_end(&mut self) -> Result<(), Error> {
        self.queue_removal(true)
    }
    /// G_.start replaces a mapped instance by waiting on its showTrigger and
    /// calling removeInstance. Unlike G_.end, it leaves the old trigger intact:
    /// a retained override timer may publish GateReady even after removal.
    pub fn remove_when_shown(&mut self) -> Result<(), Error> {
        self.queue_removal(false)
    }
    fn queue_removal(&mut self, cancel_gate: bool) -> Result<(), Error> {
        if self.state.removed {
            if cancel_gate {
                self.trigger_present = false;
            }
            return Ok(());
        }
        let group = self
            .groups
            .iter()
            .position(|g| !g.live)
            .ok_or(Error::Capacity)?;
        let amount = self.paths.count_ones() * 8;
        let next = self.next_id.checked_add(amount).ok_or(Error::Capacity)?;
        self.groups[group] = EndGroup {
            live: true,
            left: amount as u8,
            constructing: true,
            first_id: self.next_id,
            ..EndGroup::EMPTY
        };
        self.next_id = next;
        if cancel_gate {
            self.trigger_present = false;
        }
        self.state.ending = true;
        if self.state.shown {
            self.jobs[self.job_len] = group as u8;
            self.job_len += 1;
        } else {
            self.waiting[self.waiting_len] = group as u8;
            self.waiting_len += 1;
        }
        Ok(())
    }
    /// Drain a nested end call while still inside an outer callback. Unlike
    /// next_event, this does not resume the outer Show or material traversal.
    /// Thus several pre-show end handlers can be registered in the same source
    /// callback, while a shown end still delivers cancellation synchronously.
    pub fn next_command_event(&mut self) -> Result<Option<Event>, Error> {
        loop {
            if self.pending_removed {
                self.pending_removed = false;
                return Ok(Some(Event::Removed));
            }
            if self.job_len == 0 {
                return Ok(None);
            }
            self.end_job_step()?;
        }
    }
    fn end_job_step(&mut self) -> Result<(), Error> {
        let slot = self.jobs[self.job_len - 1] as usize;
        if self.groups[slot].stage == 2 {
            self.job_len -= 1;
            self.groups[slot].constructing = false;
            if self.groups[slot].armed && self.groups[slot].left == 0 {
                self.groups[slot].live = false;
            }
            return Ok(());
        }
        self.state.erasing = true;
        let mut g = self.groups[slot];
        if let Some(mut prep) = g.prepare.take() {
            if let Some(node) = self.shaders[g.material].next_cancel(&mut prep) {
                g.prepare = Some(prep);
                self.groups[slot] = g;
                self.resolved(node)?;
                return Ok(());
            }
            self.shaders[g.material]
                .finish_prepare(prep)
                .map_err(|_| Error::State)?;
            g.axis += 1;
            if g.axis == 2 {
                g.axis = 0;
                g.material += 1;
            }
            self.groups[slot] = g;
            return Ok(());
        }
        while g.material < MATERIALS && !self.selected(g.material) {
            g.material += 1;
        }
        if g.material == MATERIALS {
            g.stage = 2;
            g.armed = true;
            self.groups[slot] = g;
            self.complete_group(slot);
            return Ok(());
        }
        let earlier = (0..g.material).filter(|&m| self.selected(m)).count();
        let id = g.first_id + (earlier * 2 + g.axis as usize) as u32;
        let kind = if g.axis == 0 {
            Kind::Direction
        } else {
            Kind::Erase
        };
        let delay = (g.material % 4) as f64 * self.variant.config().end_column_delay;
        let shader = &mut self.shaders[g.material];
        if g.axis == 0 {
            // tweenWinlineShader clones BOTH end tweens and extends the
            // instance duration before either tween can cancel an old join.
            let duration = self.variant.config().erase_seconds + delay;
            self.run_duration = Some(self.run_duration.unwrap_or(0.).max(duration));
        }
        shader
            .add(id, kind, (slot + 1) as u8, delay)
            .map_err(|_| Error::Capacity)?;
        if delay > 0. {
            shader.schedule(id).map_err(|_| Error::State)?;
            g.axis += 1;
            if g.axis == 2 {
                g.axis = 0;
                g.material += 1;
            }
        } else {
            g.prepare = Some(shader.prepare(id).map_err(|_| Error::State)?);
        }
        self.groups[slot] = g;
        Ok(())
    }
    /// Original clear detaches/mutes material membership; it does NOT resolve
    /// start/end futures. The containing owner retains any live snapshot or
    /// timer leases; it must not convert clear into a successful Removed gate.
    pub fn clear(&mut self) {
        self.state.attached = false
    }
    /// Call in the actual registration's captured material order, once per
    /// material per traversal. New materials added after snapshot creation
    /// belong to the next registration update, as in original G_.update.
    pub fn begin_material_update(
        &mut self,
        path: usize,
        segment: usize,
        delta: f64,
    ) -> Result<(), Error> {
        if self.update.is_some() {
            return Err(Error::Updating);
        }
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Delta);
        }
        let material = self.material(path, segment)?;
        self.update = Some(Update {
            material,
            delta,
            index: 0,
            part: Part::Scheduled,
            prepare: None,
        });
        Ok(())
    }
    /// Deliver each event synchronously, then resume this same update. In
    /// particular, an end admitted by a natural GateReady may append erases
    /// inside the current shader's live active-array iteration.
    pub fn next_event(&mut self) -> Result<Option<Event>, Error> {
        loop {
            if self.pending_gate {
                self.pending_gate = false;
                return Ok(Some(Event::GateReady));
            }
            if self.pending_removed {
                self.pending_removed = false;
                return Ok(Some(Event::Removed));
            }
            if self.show_pending {
                self.show_pending = false;
                self.state.shown = true;
            }
            if self.job_len > 0 {
                self.end_job_step()?;
                continue;
            }
            if self.state.shown && self.waiting_len > 0 {
                let group = self.waiting[0];
                self.waiting.copy_within(1..self.waiting_len, 0);
                self.waiting_len -= 1;
                self.jobs[0] = group;
                self.job_len = 1;
                continue;
            }
            let Some(mut u) = self.update.take() else {
                return Ok(None);
            };
            if let Some(mut prep) = u.prepare.take() {
                if let Some(node) = self.shaders[u.material].next_cancel(&mut prep) {
                    u.prepare = Some(prep);
                    self.update = Some(u);
                    self.resolved(node)?;
                    continue;
                }
                self.shaders[u.material]
                    .finish_prepare(prep)
                    .map_err(|_| Error::State)?;
                self.update = Some(u);
                continue;
            }
            match u.part {
                Part::Scheduled => {
                    if let Some(id) = self.shaders[u.material].pending_at(u.index) {
                        u.index += 1;
                        if self.shaders[u.material]
                            .decrement_delay(id, u.delta)
                            .map_err(|_| Error::State)?
                        {
                            u.prepare = Some(
                                self.shaders[u.material]
                                    .prepare(id)
                                    .map_err(|_| Error::State)?,
                            );
                        }
                    } else {
                        u.part = Part::Active;
                        u.index = 0;
                    }
                    self.update = Some(u);
                }
                Part::Active => {
                    let Some(id) = self.shaders[u.material].active_at(u.index) else {
                        u.part = Part::Commit;
                        self.update = Some(u);
                        continue;
                    };
                    u.index += 1;
                    let cfg = self.variant.config();
                    let result = self.shaders[u.material]
                        .step(id, u.delta, cfg.reveal_seconds, cfg.erase_seconds)
                        .map_err(|_| Error::State)?;
                    self.update = Some(u);
                    if let Some(node) = result {
                        self.resolved(node)?;
                    }
                }
                Part::Commit => {
                    self.shaders[u.material].committed = self.shaders[u.material].value;
                    return Ok(None);
                }
            }
        }
    }
}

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
    RepeatedEnd,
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
#[derive(Clone, Copy, Debug)]
struct Shader {
    value: [f64; 2],
    committed: [f64; 2],
    delay: [f64; 2],
    time: f64,
    pending: u8,
    active: u8,
    erase: bool,
}
impl Shader {
    const NEW: Self = Self {
        value: [0., 1.],
        committed: [0., 1.],
        delay: [0.; 2],
        time: 0.,
        pending: 0,
        active: 0,
        erase: false,
    };
    fn reveal(&mut self, delay: f64) {
        self.delay[1] = delay;
        self.pending = if delay > 0. { 2 } else { 0 };
        self.active = if delay > 0. { 0 } else { 2 };
    }
    fn erase(&mut self, delay: f64) {
        self.delay = [delay; 2];
        self.time = 0.;
        self.pending = if delay > 0. { 3 } else { 0 };
        self.active = if delay > 0. { 0 } else { 3 };
        self.erase = true;
    }
}
fn nth(mask: u8, index: usize) -> Option<usize> {
    (0..2).filter(|i| mask & (1 << i) != 0).nth(index)
}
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
}
#[derive(Clone, Debug)]
pub struct Actor {
    variant: LineVariant,
    paths: u16,
    rows: [[u8; 5]; PATHS],
    shaders: [Shader; MATERIALS],
    start_left: u8,
    end_left: u8,
    state: State,
    trigger_present: bool,
    pending_gate: bool,
    pending_removed: bool,
    show_pending: bool,
    update: Option<Update>,
}
impl Actor {
    pub fn new(
        variant: LineVariant,
        mask: u32,
        count: u8,
        rows: [[u8; 5]; PATHS],
    ) -> Result<Self, Error> {
        if mask & !((1 << 25) - 1) != 0 {
            return Err(Error::Mask);
        }
        if count == 0 || count > 5 {
            return Err(Error::Count);
        }
        if rows.iter().flatten().any(|&r| r >= 5) {
            return Err(Error::Rows);
        }
        let mut paths = 0u16;
        for (i, row) in rows.iter().enumerate() {
            if (0..usize::from(count)).all(|c| mask & (1 << (usize::from(row[c]) * 5 + c)) != 0) {
                paths |= 1 << i
            }
        }
        let mut out = Self {
            variant,
            paths,
            rows,
            shaders: [Shader::NEW; MATERIALS],
            start_left: paths.count_ones() as u8 * SEGMENTS as u8,
            end_left: 0,
            state: State {
                shown: paths == 0,
                ending: false,
                erasing: false,
                gate_ready: false,
                removed: false,
                attached: true,
            },
            trigger_present: true,
            pending_gate: false,
            pending_removed: false,
            show_pending: false,
            update: None,
        };
        for path in 0..PATHS {
            if paths & (1 << path) != 0 {
                for segment in 0..SEGMENTS {
                    out.shaders[path * SEGMENTS + segment]
                        .reveal(segment as f64 * variant.config().start_column_delay);
                }
            }
        }
        // G.inParallel([]) is already resolved inside the source start call.
        if paths == 0 && variant.config().completion_override.is_none() {
            out.ready()
        }
        Ok(out)
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn variant(&self) -> LineVariant {
        self.variant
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
    fn begin_erase(&mut self) {
        self.state.erasing = true;
        self.end_left = self.start_left_count() * 2;
        for path in 0..PATHS {
            if self.paths & (1 << path) != 0 {
                for segment in 0..SEGMENTS {
                    self.shaders[path * SEGMENTS + segment]
                        .erase(segment as f64 * self.variant.config().end_column_delay);
                }
            }
        }
        if self.end_left == 0 {
            self.removed()
        }
    }
    fn start_left_count(&self) -> u8 {
        self.paths.count_ones() as u8 * SEGMENTS as u8
    }
    /// One actual source end request. Unlike the old compact prototype, every
    /// path has its own shader cursor; no last-segment timing exception is
    /// inferred. Repeated end-batch cancellation remains an explicit contract
    /// for the future registration owner, rather than fabricated completion.
    pub fn request_end(&mut self) -> Result<(), Error> {
        if self.state.ending {
            return Err(Error::RepeatedEnd);
        }
        self.trigger_present = false;
        self.state.ending = true;
        if self.state.shown {
            self.begin_erase()
        }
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
                if self.state.ending {
                    self.begin_erase()
                }
            }
            let Some(mut u) = self.update.take() else {
                return Ok(None);
            };
            match u.part {
                Part::Scheduled => {
                    let s = &mut self.shaders[u.material];
                    if let Some(id) = nth(s.pending, u.index) {
                        u.index += 1;
                        s.delay[id] -= u.delta;
                        if s.delay[id] <= 0. {
                            s.delay[id] = 0.;
                            s.pending &= !(1 << id);
                            s.active |= 1 << id;
                            if id == 1 {
                                s.time = 0.
                            }
                        }
                    } else {
                        u.part = Part::Active;
                        u.index = 0
                    }
                    self.update = Some(u);
                }
                Part::Active => {
                    let s = &mut self.shaders[u.material];
                    let Some(id) = nth(s.active, u.index) else {
                        u.part = Part::Commit;
                        self.update = Some(u);
                        continue;
                    };
                    u.index += 1;
                    let erase = s.erase;
                    let done = if id == 0 {
                        s.value[1] = -1.;
                        true
                    } else {
                        s.time += u.delta;
                        let d = if erase {
                            self.variant.config().erase_seconds
                        } else {
                            self.variant.config().reveal_seconds
                        };
                        let t = if d <= 0. {
                            1.
                        } else {
                            (s.time / d).clamp(0., 1.)
                        };
                        // Preserve the original from*(1-t)+to*t arithmetic.
                        s.value[0] = if erase {
                            1. * (1. - t) + 0. * t
                        } else {
                            0. * (1. - t) + 1. * t
                        };
                        t >= 1.
                    };
                    if done {
                        s.active &= !(1 << id)
                    }
                    self.update = Some(u);
                    if done {
                        if erase {
                            self.end_left = self.end_left.checked_sub(1).ok_or(Error::State)?;
                            if self.end_left == 0 {
                                self.removed()
                            }
                        } else {
                            self.start_left = self.start_left.checked_sub(1).ok_or(Error::State)?;
                            if self.start_left == 0 {
                                self.show_pending = true;
                                if self.variant.config().completion_override.is_none() {
                                    self.ready()
                                }
                            }
                        }
                    }
                }
                Part::Commit => {
                    let s = &mut self.shaders[u.material];
                    s.committed = s.value;
                    return Ok(None);
                }
            }
        }
    }
}

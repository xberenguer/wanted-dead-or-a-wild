//! Source-backed presentation primitives, independent of payouts/Game::Award.
//! Completion signals mirror original futures; no universal win duration is
//! inferred. Caller supplies each selected symbol/text/action's real future.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Delta,
    Clip,
}
#[derive(Clone, Copy, Debug)]
pub struct TileClock {
    frames: u16,
    fps: u16,
    looping: bool,
    delay: f64,
    remaining: f64,
    duration: f64,
    active: bool,
    displayed: Option<u16>,
    loops: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct TileSnapshot {
    pub frames: u16,
    pub fps: u16,
    pub looping: bool,
    pub delay_remaining: f64,
    pub clip_remaining: f64,
    pub active: bool,
    pub displayed: Option<u16>,
    pub loops: u32,
}
impl TileClock {
    pub fn snapshot(&self) -> TileSnapshot {
        TileSnapshot {
            frames: self.frames,
            fps: self.fps,
            looping: self.looping,
            delay_remaining: self.delay,
            clip_remaining: self.remaining,
            active: self.active,
            displayed: self.displayed,
            loops: self.loops,
        }
    }
    /// Native save-state support, not a claim about the web server's restore
    /// payload. Preserve these engine-delta accumulators rather than wall age.
    pub fn restore(s: TileSnapshot) -> Result<Self, Error> {
        let mut c = Self::new(s.frames, s.fps, s.looping, s.delay_remaining)?;
        if !s.clip_remaining.is_finite()
            || (s.active && (s.clip_remaining < 0. || s.clip_remaining > c.duration))
            || s.displayed.is_some_and(|f| f >= s.frames)
            || (!s.active && s.displayed.is_some())
        {
            return Err(Error::Clip);
        }
        c.remaining = s.clip_remaining;
        c.active = s.active;
        c.displayed = s.displayed;
        c.loops = s.loops;
        Ok(c)
    }
    /// A newly queued original animation leaves its existing static/tile
    /// visible until the animator receives its first update.
    pub fn new(frames: u16, fps: u16, looping: bool, delay: f64) -> Result<Self, Error> {
        if frames == 0 || fps == 0 || !delay.is_finite() || delay < 0. {
            return Err(Error::Clip);
        }
        let duration = (1. / f64::from(fps)) * f64::from(frames);
        Ok(Self {
            frames,
            fps,
            looping,
            delay,
            remaining: duration,
            duration,
            active: true,
            displayed: None,
            loops: 0,
        })
    }
    pub fn sticky(super_turbo: bool) -> Self {
        Self::new(25, 30, true, if super_turbo { 0. } else { 0.1 }).unwrap()
    }
    /// Full-width row convenience. Sparse winning masks must use
    /// regular_masked: source delays count occupied coordinates, including
    /// the first selected column, rather than zero-based absolute columns.
    pub fn regular(symbol: u8, column: u8, idle_or_multiplier: bool) -> Option<Self> {
        if column >= 5 {
            return None;
        }
        Self::regular_masked(symbol, column, 31, idle_or_multiplier)
    }
    pub fn regular_masked(
        symbol: u8,
        cell: u8,
        mask: u32,
        idle_or_multiplier: bool,
    ) -> Option<Self> {
        if cell >= 25 || mask & (1 << cell) == 0 {
            return None;
        }
        let frames = match symbol {
            1..=5 => 42,
            6..=10 => 41,
            _ => return None,
        };
        let timing = crate::presentation_grid::Timing {
            base: 0.,
            rows: 0.,
            columns: if idle_or_multiplier { 0.05 } else { 0. },
            random: 0.,
        };
        let delay = timing.delays(mask, || 0.).ok()?[cell as usize]?;
        Self::new(frames, 35, false, delay).ok()
    }
    pub fn frame(&self) -> Option<u16> {
        self.displayed
    }
    pub fn frames(&self) -> u16 {
        self.frames
    }
    pub fn fps(&self) -> u16 {
        self.fps
    }
    pub fn looping(&self) -> bool {
        self.looping
    }
    pub fn active(&self) -> bool {
        self.active && self.delay <= 0.
    }
    pub fn pending(&self) -> bool {
        self.active && self.delay > 0.
    }
    pub fn alive(&self) -> bool {
        self.active
    }
    pub fn loops(&self) -> u32 {
        self.loops
    }
    /// Equivalent to SymbolAnimator queue update followed by TileTargetAnimator
    /// update. A delay expiry advances the clip by the FULL current delta.
    /// Natural loop completion discards overshoot and leaves the last frame
    /// visible until the next update. Nonloop completion restores static art.
    /// Returns true on a natural completion, including a looping cycle.
    pub fn advance(&mut self, delta: f64) -> Result<bool, Error> {
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Delta);
        }
        if !self.active {
            return Ok(false);
        }
        if self.delay > 0. {
            self.delay -= delta;
            if self.delay > 0. {
                return Ok(false);
            }
            self.delay = 0.;
        }
        self.remaining -= delta;
        let t = (1. - self.remaining / self.duration).clamp(0., 1.);
        let frame = (f64::from(self.frames) * t) as u16;
        self.displayed = Some(frame.min(self.frames - 1));
        if t >= 1. {
            if self.looping {
                self.loops = self.loops.wrapping_add(1);
                self.remaining = self.duration;
            } else {
                self.active = false;
                self.displayed = None;
            }
            return Ok(true);
        }
        Ok(false)
    }
    /// Explicit new reveal/cancel tears down this visual without affecting
    /// the already committed award. It never generates a new outcome.
    pub fn cancel(&mut self) {
        self.active = false;
        self.displayed = None;
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineVariant {
    Normal,
    SuperTurbo,
    TurboResult,
    TurboTrain,
    NormalMultiplier,
    TurboMultiplier,
    ManualIdle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineConfig {
    pub reveal_seconds: f64,
    pub erase_seconds: f64,
    pub start_column_delay: f64,
    pub end_column_delay: f64,
    pub completion_override: Option<f64>,
}
impl LineVariant {
    pub const fn config(self) -> LineConfig {
        use LineVariant::*;
        match self {
            Normal => LineConfig {
                reveal_seconds: 0.1,
                erase_seconds: 0.1,
                start_column_delay: 0.1,
                end_column_delay: 0.1,
                completion_override: Some(0.1),
            },
            SuperTurbo => LineConfig {
                reveal_seconds: 0.,
                erase_seconds: 0.,
                start_column_delay: 0.,
                end_column_delay: 0.,
                completion_override: Some(0.2),
            },
            TurboResult => LineConfig {
                reveal_seconds: 0.2,
                erase_seconds: 0.2,
                start_column_delay: 0.,
                end_column_delay: 0.,
                completion_override: Some(0.1),
            },
            TurboTrain => LineConfig {
                reveal_seconds: 0.,
                erase_seconds: 0.,
                start_column_delay: 0.,
                end_column_delay: 0.,
                completion_override: Some(0.2),
            },
            NormalMultiplier | ManualIdle => LineConfig {
                reveal_seconds: 0.15,
                erase_seconds: 0.15,
                start_column_delay: 0.1,
                end_column_delay: 0.1,
                completion_override: None,
            },
            TurboMultiplier => LineConfig {
                reveal_seconds: 0.,
                erase_seconds: 0.,
                start_column_delay: 0.,
                end_column_delay: 0.,
                completion_override: None,
            },
        }
    }
}
impl LineConfig {
    /// These are mathematical scheduled bounds, not browser frame-quantized
    /// completion times. Feed original tween futures to LineLifecycle below.
    pub fn reveal_bound(self) -> f64 {
        3. * self.start_column_delay + self.reveal_seconds
    }
    pub fn erase_bound(self) -> f64 {
        3. * self.end_column_delay + self.erase_seconds
    }
    pub fn start_gate_bound(self) -> f64 {
        self.completion_override.unwrap_or(self.reveal_bound())
    }
}
/// Generic original Winline start/end future tracker. It deliberately takes
/// future signals, avoiding an invented end clock from Award age or amount.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineLifecycle {
    gate: bool,
    revealed: bool,
    end_requested: bool,
    end_started: bool,
    removed: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effects {
    pub begin_erase: bool,
    pub remove_instances: bool,
}
impl LineLifecycle {
    /// .trigger from configured override timer (if any). It does not imply
    /// .showTrigger, full reveal or end/removal of any texture.
    pub fn completion_gate(&mut self) {
        if !self.end_requested {
            self.gate = true;
        }
    }
    pub fn gate_ready(&self) -> bool {
        self.gate
    }
    pub fn revealed(&self) -> bool {
        self.revealed
    }
    pub fn erasing(&self) -> bool {
        self.end_started && !self.removed
    }
    pub fn removed(&self) -> bool {
        self.removed
    }
    /// .showTrigger after G.inParallel(all start effects). Natural mode also
    /// resolves .trigger; an end request waits here before creating erases.
    pub fn start_effects_complete(&mut self, natural_gate: bool) -> Effects {
        self.revealed = true;
        if natural_gate && !self.end_requested {
            self.gate = true;
        }
        self.maybe_erase()
    }
    /// Original .end sets instance.trigger=null and waits .showTrigger.
    pub fn request_end(&mut self) -> Effects {
        self.end_requested = true;
        self.maybe_erase()
    }
    fn maybe_erase(&mut self) -> Effects {
        let begin = self.end_requested && self.revealed && !self.end_started && !self.removed;
        if begin {
            self.end_started = true;
        }
        Effects {
            begin_erase: begin,
            remove_instances: false,
        }
    }
    /// Remove only after all end tweens (including column delays) complete.
    pub fn end_effects_complete(&mut self) -> Effects {
        let remove = self.end_started && !self.removed;
        if remove {
            self.removed = true;
        }
        Effects {
            begin_erase: false,
            remove_instances: remove,
        }
    }
    pub fn snapshot(self) -> u8 {
        u8::from(self.gate)
            | (u8::from(self.revealed) << 1)
            | (u8::from(self.end_requested) << 2)
            | (u8::from(self.end_started) << 3)
            | (u8::from(self.removed) << 4)
    }
    pub fn restore(bits: u8) -> Option<Self> {
        if bits & !31 != 0 {
            return None;
        }
        let s = Self {
            gate: bits & 1 != 0,
            revealed: bits & 2 != 0,
            end_requested: bits & 4 != 0,
            end_started: bits & 8 != 0,
            removed: bits & 16 != 0,
        };
        if s.end_started && (!s.end_requested || !s.revealed) || s.removed && !s.end_started {
            None
        } else {
            Some(s)
        }
    }
}
/// One ReelGridRenderer.showWin invocation, not an entire serial/summarized
/// round. Call complete_start(i) for each non-null selected start future.
/// This is only a bit-set gate primitive. Use show_win::Invocation for the
/// source construction/return/subscription boundaries and side-effect order.
#[derive(Clone, Copy, Debug)]
pub struct ShowWinGate {
    required: u32,
    started: u32,
    ended: u32,
    wait_end: bool,
    end_dispatched: bool,
    completed: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShowEffects {
    pub dispatch_end: bool,
    pub presentation_complete: bool,
}
impl ShowWinGate {
    /// Idle waits end futures; normal Wins returns once end is dispatched.
    /// suppress_end corresponds to the source showWin's fourth argument.
    pub fn new(required: u32, idle: bool, suppress_end: bool) -> Self {
        Self {
            required,
            started: 0,
            ended: 0,
            wait_end: idle && !suppress_end,
            end_dispatched: suppress_end || required == 0,
            completed: false,
        }
    }
    pub fn complete_start(&mut self, index: u8) -> ShowEffects {
        if index < 32 {
            self.started |= (1u32 << index) & self.required;
        }
        self.poll()
    }
    pub fn complete_end(&mut self, index: u8) -> ShowEffects {
        if index < 32 {
            self.ended |= (1u32 << index) & self.required;
        }
        self.poll()
    }
    pub fn poll(&mut self) -> ShowEffects {
        if self.started != self.required {
            return ShowEffects::default();
        }
        let dispatch = !self.end_dispatched;
        self.end_dispatched = true;
        let complete = (!self.wait_end || self.ended == self.required) && !self.completed;
        if complete {
            self.completed = true;
        }
        ShowEffects {
            dispatch_end: dispatch,
            presentation_complete: complete,
        }
    }
    pub fn complete(&self) -> bool {
        self.completed
    }
}

/// Isolated original ordinary-Turbo color/scale registration. Null `from`
/// captures the current vector at activation, not a forced initial RGB1.
/// Caller starts this only for the verified Turbo registration; it does not
/// infer which symbols or phase should receive the effect.
#[derive(Clone, Copy, Debug)]
pub struct FlashState {
    rgb: [f64; 3],
    scale: [f64; 2],
    scale_from: [f64; 2],
    scale_time: f64,
    scale_active: bool,
    rise_delay: f64,
    fall_delay: f64,
    rise_pending: bool,
    fall_pending: bool,
    color_from: [f64; 3],
    color_target: f64,
    color_time: f64,
    color_active: bool,
}
impl FlashState {
    pub const PRESENTATION_GATE_SECONDS: f64 = 0.1;
    pub fn new(rgb: [f64; 3], scale: [f64; 2]) -> Result<Self, Error> {
        if rgb
            .into_iter()
            .chain(scale)
            .any(|v| !v.is_finite() || v < 0.)
        {
            return Err(Error::Clip);
        }
        Ok(Self {
            rgb,
            scale,
            scale_from: scale,
            scale_time: 0.,
            scale_active: true,
            rise_delay: 0.1,
            fall_delay: 0.2,
            rise_pending: true,
            fall_pending: true,
            color_from: rgb,
            color_target: 2.5,
            color_time: 0.,
            color_active: false,
        })
    }
    pub fn rgb(&self) -> [f64; 3] {
        self.rgb
    }
    pub fn scale(&self) -> [f64; 2] {
        self.scale
    }
    pub fn active(&self) -> bool {
        self.rise_pending || self.fall_pending || self.color_active || self.scale_active
    }
    fn activate_color(&mut self, target: f64) {
        // Nt.setupTween captures current RGB, then cancels the prior active
        // tween using these same axes. Only the newly activated color survives.
        self.color_from = self.rgb;
        self.color_target = target;
        self.color_time = 0.;
        self.color_active = true;
    }
    pub fn advance(&mut self, delta: f64) -> Result<(), Error> {
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Delta);
        }
        let mut skip_fall = false;
        if self.rise_pending {
            self.rise_delay -= delta;
            if self.rise_delay <= 0. {
                self.rise_pending = false;
                self.rise_delay = 0.;
                self.activate_color(2.5);
                // Literal Nt.update increments its scheduled-array index,
                // removes the activated rise, and skips the shifted fall for
                // this update. Preserve this source frame-cadence detail.
                skip_fall = self.fall_pending;
            }
        }
        if self.fall_pending && !skip_fall {
            self.fall_delay -= delta;
            if self.fall_delay <= 0. {
                self.fall_pending = false;
                self.fall_delay = 0.;
                self.activate_color(1.);
            }
        }
        if self.scale_active {
            self.scale_time += delta;
            let t = (self.scale_time / 0.2).clamp(0., 1.);
            let mut e = 2. * if t < 0.5 { t } else { 1. - t };
            let a = if e < 0.5 {
                2. * e * e
            } else {
                e -= 1.;
                e * e * (-2.) + 1.
            };
            for ch in 0..2 {
                self.scale[ch] = self.scale_from[ch] * (1. - a) + 1.05 * a;
            }
            if t >= 1. {
                self.scale_active = false;
            }
        }
        if self.color_active {
            self.color_time += delta;
            let t = (self.color_time / 0.1).clamp(0., 1.);
            let a = -t * (t - 2.);
            for ch in 0..3 {
                self.rgb[ch] = self.color_from[ch] * (1. - a) + self.color_target * a;
            }
            if t >= 1. {
                self.color_active = false;
            }
        }
        Ok(())
    }
}

//! One retained original grid-text entity. Its registration's Component.after
//! queue creates it and supplies the independent completion-override callback.
//! No Award-age clock, payment, RNG, symbol identity or raster state is owned here.
//! Measurement must be resolved from real resource/world bounds at the exposed
//! subtree callback; no guessed width or fixed number of elapsed milliseconds.
pub mod fit;
pub mod keyed;
pub mod layer;
pub mod numbers;
pub mod owners;
pub mod placement;
pub mod resources;
use crate::{
    countup, text_tween,
    win_sequence::{CountupStyle, TextBinding, TextVariant},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Updating,
    MissingMeasurement,
    Unsupported,
    State,
    Controller,
    Tween,
    Capacity,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Multipliers {
    pub values: [f64; 5],
    pub len: u8,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input {
    pub amount: f64,
    pub base_amount: Option<f64>,
    pub multipliers: Option<Multipliers>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    First,
    Multiplied,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloneTransform {
    pub outer: text_tween::State,
    pub amount: countup::Pose,
    pub multiplier: countup::Pose,
    pub container_x: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    pub program: Program,
    pub step: countup::Step,
    pub style: countup::Style,
    pub clone_transform: CloneTransform,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Countup(countup::Event),
    Number(countup::NumberEvent),
    ResetFit(Program),
    ClonesCreated(Measurement),
    AmountCloneReady,
    MultiplierCloneReady,
    /// Controller Component timers have run; parent F and Number children have not.
    BeforeParent,
    /// Hidden clone Number/F futures completed, before the quiet real program.
    Measure(Measurement),
    /// Quiet real program is installed; external fit runs before first outer tween.
    ProgramStarted(Program),
    GateReady,
    Shown,
    EndStarted,
    Removed,
}
// Binding/input are immutable for an Actor lifetime. Queue those references by
// program, retaining the exact transform captured at emission. No live target,
// countup clock or geometry is queried to reconstruct the public callback.
#[derive(Clone, Copy, Debug)]
struct Capture {
    program: Program,
    clone_transform: CloneTransform,
}
#[derive(Clone, Copy, Debug)]
enum Queued {
    Countup(countup::Event),
    ResetFit(Program),
    ClonesCreated(Capture),
    AmountCloneReady,
    MultiplierCloneReady,
    BeforeParent,
    Measure(Capture),
    ProgramStarted(Program),
    GateReady,
    Shown,
    EndStarted,
    Removed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Probe {
    None,
    Scene,
    AmountNumber,
    PlainZero,
    MultiplierNumber,
    MultipliedZero(bool),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Component,
    Parent,
    Amount,
    Rest,
    Done,
}
#[derive(Clone, Copy, Debug)]
struct Update {
    dt: f64,
    part: Part,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Continuation {
    Program,
    Outer,
    Shown,
}
#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub outer: text_tween::State,
    pub countup: countup::State,
    pub glyphs_ready: bool,
    pub shown: bool,
    pub gate_ready: bool,
    pub ending: bool,
    pub removed: bool,
}
pub struct Actor {
    binding: TextBinding,
    input: Input,
    controller: countup::Controller,
    outer: text_tween::Object,
    initialized: bool,
    attached: bool,
    probe: Probe,
    pending: Option<Program>,
    clone_transform: Option<CloneTransform>,
    awaiting_measure: bool,
    measured: bool,
    bounds: Option<countup::Bounds>,
    continuation: Option<Continuation>,
    start_group: Option<u32>,
    end_group: Option<u32>,
    first_done: bool,
    start_done: bool,
    second_started: bool,
    natural_pending: bool,
    shown: bool,
    gate_ready: bool,
    end_requested: bool,
    removed: bool,
    glyphs_ready: bool,
    update: Option<Update>,
    events: [Option<Queued>; 8],
    event_count: usize,
    fault: bool,
}
impl Actor {
    /// Called from the actual registration delay callback, not directly from
    /// a financial Award. Filtering/zero-win exclusion belong to that caller.
    pub fn new(variant: TextVariant, input: Input) -> Result<Self, Error> {
        let binding = variant.binding();
        let mut controller = countup::Controller::new(0.);
        controller
            .observe_numbers()
            .map_err(|_| Error::Controller)?;
        if !input.amount.is_finite()
            || input.amount <= 0.
            || input.base_amount.is_some_and(|v| !v.is_finite() || v < 0.)
            || input.multipliers.is_some_and(|m| {
                m.len > 5
                    || m.values[..usize::from(m.len.min(5))]
                        .iter()
                        .any(|v| !v.is_finite() || *v < 0.)
            })
            || (input.multipliers.is_some()
                && matches!(binding.multiplied_countup, CountupStyle::MultiplyAdd(_))
                && input.base_amount.is_none())
        {
            return Err(Error::Input);
        }
        Ok(Self {
            binding,
            input,
            controller,
            outer: text_tween::Object::new(),
            initialized: false,
            attached: false,
            probe: Probe::None,
            pending: None,
            clone_transform: None,
            awaiting_measure: false,
            measured: false,
            bounds: None,
            continuation: None,
            start_group: None,
            end_group: None,
            first_done: false,
            start_done: false,
            second_started: false,
            natural_pending: false,
            shown: false,
            gate_ready: false,
            end_requested: false,
            removed: false,
            glyphs_ready: false,
            update: None,
            events: [None; 8],
            event_count: 0,
            fault: false,
        })
    }
    pub fn binding(&self) -> TextBinding {
        self.binding
    }
    pub fn usable(&self) -> bool {
        !self.fault
    }
    fn countup_snapshot(&self) -> countup::State {
        let mut state = self.controller.state();
        // Source Actor.init allocates a visible Number object before its hidden
        // measurement clones finish. It has no glyphs yet; keep object visibility
        // separate from glyph readiness instead of fabricating an invisible F.
        if self.initialized && !self.glyphs_ready {
            state.amount_pose.visible = true;
        }
        state
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            outer: self.outer.state(),
            countup: self.countup_snapshot(),
            glyphs_ready: self.glyphs_ready,
            shown: self.shown,
            gate_ready: self.gate_ready,
            ending: self.end_group.is_some(),
            removed: self.removed,
        }
    }
    fn emit(&mut self, e: Queued) -> Result<(), Error> {
        if self.event_count == self.events.len() {
            return Err(Error::Capacity);
        }
        self.events[self.event_count] = Some(e);
        self.event_count += 1;
        Ok(())
    }
    fn pop(&mut self) -> Option<Event> {
        if self.event_count == 0 {
            return None;
        }
        let e = self.events[0].take();
        self.events.copy_within(1..self.event_count, 0);
        self.event_count -= 1;
        self.events[self.event_count] = None;
        e.map(|e| match e {
            Queued::Countup(e) => Event::Countup(e),
            Queued::ResetFit(p) => Event::ResetFit(p),
            Queued::ClonesCreated(c) => Event::ClonesCreated(self.captured_measurement(c)),
            Queued::Measure(c) => Event::Measure(self.captured_measurement(c)),
            Queued::AmountCloneReady => Event::AmountCloneReady,
            Queued::MultiplierCloneReady => Event::MultiplierCloneReady,
            Queued::BeforeParent => Event::BeforeParent,
            Queued::ProgramStarted(p) => Event::ProgramStarted(p),
            Queued::GateReady => Event::GateReady,
            Queued::Shown => Event::Shown,
            Queued::EndStarted => Event::EndStarted,
            Queued::Removed => Event::Removed,
        })
    }
    fn captured_measurement(&self, c: Capture) -> Measurement {
        Measurement {
            program: c.program,
            clone_transform: c.clone_transform,
            step: self.step(c.program == Program::Multiplied),
            style: self.style(c.program == Program::Multiplied),
        }
    }
    fn style(&self, second: bool) -> countup::Style {
        match if second {
            self.binding.multiplied_countup
        } else {
            self.binding.countup
        } {
            CountupStyle::Instant(d) => countup::Style::Instant(d),
            CountupStyle::MultiplyAdd(duration) => countup::Style::MultiplyAdd {
                duration,
                profile: match self.binding.variant {
                    TextVariant::TrainNormal => countup::Profile::TrainNormal,
                    TextVariant::MultiplierNormal
                    | TextVariant::IdleNormal
                    | TextVariant::IdleTurbo
                    | TextVariant::IdleSuper => countup::Profile::Authored,
                    _ => countup::Profile::Default,
                },
            },
        }
    }
    fn step(&self, second: bool) -> countup::Step {
        let mut step = countup::Step::amount(if !second && self.needs_second() {
            self.input.base_amount.unwrap()
        } else {
            self.input.amount
        });
        if second {
            step.base_value = self.input.base_amount;
            if let Some(m) = self.input.multipliers {
                step.multipliers = m.values;
                step.multiplier_count = m.len;
                step.has_multipliers = true;
            }
        }
        step
    }
    fn needs_second(&self) -> bool {
        self.input.multipliers.is_some()
            && matches!(
                self.binding.multiplied_countup,
                CountupStyle::MultiplyAdd(_)
            )
    }
    /// The source configured override is a registration-owned timer future. It
    /// neither skips countup/measurement nor completes the natural show trigger.
    pub fn completion_override_fired(&mut self) -> Result<(), Error> {
        if self.fault || self.binding.completion_override.is_none() {
            return Err(Error::State);
        }
        if self.removed {
            return Ok(());
        }
        if !self.end_requested && !self.gate_ready {
            self.gate_ready = true;
            self.emit(Queued::GateReady)?;
        }
        Ok(())
    }
    pub fn request_end(&mut self) -> Result<(), Error> {
        if self.fault {
            return Err(Error::State);
        }
        if self.removed || self.end_requested {
            return Ok(());
        }
        self.end_requested = true;
        if self.shown {
            self.begin_end()?;
        }
        Ok(())
    }
    fn begin_end(&mut self) -> Result<(), Error> {
        if self.end_group.is_none() && !self.removed {
            self.end_group = Some(
                self.outer
                    .begin(text_tween::end_recipe(self.binding.variant))
                    .map_err(|_| Error::Tween)?,
            );
            self.emit(Queued::EndStarted)?;
        }
        Ok(())
    }
    /// Exact source skip is currently proven for an initialized controller;
    /// pre-measurement first-show clicks still require a literal widget oracle.
    pub fn skip(&mut self) -> Result<(), Error> {
        if self.fault || self.removed {
            return Err(Error::State);
        }
        if !self.glyphs_ready || self.pending == Some(Program::Multiplied) {
            return Err(Error::Unsupported);
        }
        if !self.shown {
            self.controller.skip().map_err(|_| Error::Controller)?;
        }
        Ok(())
    }
    pub fn begin_update(&mut self, delta: f64) -> Result<(), Error> {
        if self.fault || self.removed {
            return Err(Error::State);
        }
        if self.update.is_some() || self.event_count != 0 || self.continuation.is_some() {
            return Err(Error::Updating);
        }
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Input);
        }
        if !self.initialized {
            self.initialized = true;
            self.pending = Some(Program::First);
            self.probe = Probe::Scene;
            let duration = match self.binding.countup {
                CountupStyle::Instant(d) | CountupStyle::MultiplyAdd(d) => d,
            };
            self.emit(Queued::Countup(countup::Event::Show {
                duration,
                value: self.step(false).value,
                multiplied: self.input.multipliers.is_some(),
            }))?;
            self.emit(Queued::ResetFit(Program::First))?;
        }
        self.controller
            .begin_update(delta)
            .map_err(|_| Error::Controller)?;
        self.update = Some(Update {
            dt: delta,
            part: Part::Component,
        });
        Ok(())
    }
    /// Refresh actual live glyph/world bounds at a Number callback, before
    /// resuming its synchronous update-trigger futures (including multiplier
    /// target capture). Unlike clone measurement this may occur every tick.
    pub fn set_number_bounds(&mut self, bounds: countup::Bounds) -> Result<(), Error> {
        if self.fault || self.removed {
            return Err(Error::State);
        }
        self.controller.set_bounds(bounds).map_err(|_| Error::Input)
    }
    pub fn resolve_measurement(&mut self, bounds: countup::Bounds) -> Result<(), Error> {
        if self.fault || !self.awaiting_measure || self.measured {
            return Err(Error::State);
        }
        self.controller
            .set_bounds(bounds)
            .map_err(|_| Error::Input)?;
        self.bounds = Some(bounds);
        self.measured = true;
        Ok(())
    }
    fn measure_ready(&mut self) -> Result<(), Error> {
        let program = self.pending.ok_or(Error::State)?;
        self.awaiting_measure = true;
        self.measured = false;
        self.probe = Probe::None;
        self.continuation = Some(Continuation::Program);
        self.emit(Queued::Measure(Capture {
            program,
            clone_transform: self.clone_transform.ok_or(Error::State)?,
        }))
    }
    fn joined(&mut self) -> Result<(), Error> {
        if !self.first_done || !self.start_done || self.shown || self.natural_pending {
            return Ok(());
        }
        if self.needs_second() && !self.second_started {
            self.second_started = true;
            self.first_done = false;
            self.pending = Some(Program::Multiplied);
            self.probe = Probe::Scene;
            self.emit(Queued::ResetFit(Program::Multiplied))?;
        } else {
            self.natural_pending = true;
            self.continuation = Some(Continuation::Shown);
            if self.binding.completion_override.is_none() && !self.end_requested && !self.gate_ready
            {
                self.gate_ready = true;
                self.emit(Queued::GateReady)?;
            }
        }
        Ok(())
    }
    fn controller_event(&mut self, e: countup::Event) -> Result<Option<Event>, Error> {
        if e == countup::Event::Complete {
            self.first_done = true;
            self.joined()?;
            Ok(None)
        } else {
            // Return the publication immediately. A following Set may already
            // be in the controller FIFO; it must not pass this publication
            // while crossing the retained Actor's callback boundary.
            Ok(Some(Event::Countup(e)))
        }
    }
    fn continue_callback(&mut self, c: Continuation) -> Result<(), Error> {
        match c {
            Continuation::Program => {
                if !self.measured {
                    return Err(Error::MissingMeasurement);
                }
                let program = self.pending.take().ok_or(Error::State)?;
                let bounds = self.bounds.ok_or(Error::MissingMeasurement)?;
                self.controller
                    .show_with_trigger(
                        self.step(program == Program::Multiplied),
                        self.style(program == Program::Multiplied),
                        bounds,
                        false,
                        self.input.multipliers.is_some(),
                        false,
                    )
                    .map_err(|_| Error::Controller)?;
                self.awaiting_measure = false;
                self.measured = false;
                self.glyphs_ready = true;
                if program == Program::First {
                    self.continuation = Some(Continuation::Outer)
                }
                self.emit(Queued::ProgramStarted(program))?;
            }
            Continuation::Outer => {
                self.start_group = Some(
                    self.outer
                        .begin(text_tween::start_recipe(self.binding.variant))
                        .map_err(|_| Error::Tween)?,
                );
            }
            Continuation::Shown => {
                self.shown = true;
                self.emit(Queued::Shown)?;
                if self.end_requested {
                    self.begin_end()?;
                }
            }
        }
        Ok(())
    }
    /// Drain returned events synchronously before resuming. Geometry callbacks
    /// may resolve measurement; completion callbacks may request end. No drawing
    /// routine is allowed to call begin_update or advance these clocks.
    pub fn next_update(&mut self) -> Result<Option<Event>, Error> {
        if self.fault {
            return Err(Error::State);
        }
        let result = self.next_inner();
        if result
            .as_ref()
            .is_err_and(|e| *e != Error::MissingMeasurement)
        {
            self.fault = true;
        }
        result
    }
    fn next_inner(&mut self) -> Result<Option<Event>, Error> {
        loop {
            if let Some(e) = self.controller.pop_number_event() {
                return Ok(Some(Event::Number(e)));
            }
            if let Some(e) = self.pop() {
                return Ok(Some(e));
            }
            if let Some(c) = self.continuation.take() {
                if c == Continuation::Program && !self.measured {
                    self.continuation = Some(c);
                    return Err(Error::MissingMeasurement);
                }
                self.continue_callback(c)?;
                continue;
            }
            if self.removed {
                self.update = None;
                return Ok(None);
            }
            let Some(mut u) = self.update.take() else {
                return Ok(None);
            };
            match u.part {
                Part::Component => {
                    let event = self
                        .controller
                        .next_update_until_parent()
                        .map_err(|_| Error::Controller)?;
                    self.update = Some(u);
                    if let Some(e) = event {
                        if let Some(event) = self.controller_event(e)? {
                            return Ok(Some(event));
                        }
                        continue;
                    }
                    if self.controller.number_event_pending() {
                        continue;
                    }
                    if !self.controller.parent_update_pending() {
                        return Err(Error::State);
                    }
                    if self.probe == Probe::Scene && self.attached {
                        let state = self.countup_snapshot();
                        self.clone_transform = Some(CloneTransform {
                            outer: self.outer.state(),
                            amount: state.amount_pose,
                            multiplier: state.multiplier_pose,
                            container_x: state.container_x,
                        });
                        self.probe = Probe::AmountNumber;
                        self.emit(Queued::ClonesCreated(Capture {
                            program: self.pending.ok_or(Error::State)?,
                            clone_transform: self.clone_transform.ok_or(Error::State)?,
                        }))?;
                    }
                    self.update.as_mut().unwrap().part = Part::Parent;
                    self.emit(Queued::BeforeParent)?;
                }
                Part::Parent => {
                    self.outer.advance(u.dt).map_err(|_| Error::Tween)?;
                    self.attached = true;
                    u.part = Part::Amount;
                    self.update = Some(u);
                    while let Some(e) = self.outer.next_completion() {
                        if Some(e.group) == self.start_group {
                            self.start_done = true;
                            self.joined()?;
                        } else if Some(e.group) == self.end_group {
                            self.removed = true;
                            self.emit(Queued::Removed)?;
                        } else {
                            return Err(Error::State);
                        }
                    }
                }
                Part::Amount => {
                    let e = self
                        .controller
                        .next_update_until_amount()
                        .map_err(|_| Error::Controller)?;
                    self.update = Some(u);
                    if let Some(e) = e {
                        if let Some(event) = self.controller_event(e)? {
                            return Ok(Some(event));
                        }
                        continue;
                    }
                    if self.controller.number_event_pending() {
                        continue;
                    }
                    if !self.controller.amount_update_pending() {
                        return Err(Error::State);
                    }
                    self.update.as_mut().unwrap().part = Part::Rest;
                    match self.probe {
                        Probe::AmountNumber => {
                            self.probe = if self.pending == Some(Program::Multiplied)
                                && self.input.multipliers.is_some()
                            {
                                Probe::MultiplierNumber
                            } else {
                                Probe::PlainZero
                            };
                            self.emit(Queued::AmountCloneReady)?;
                        }
                        Probe::PlainZero => self.measure_ready()?,
                        Probe::MultipliedZero(_) => self.probe = Probe::MultipliedZero(true),
                        _ => {}
                    }
                }
                Part::Rest => {
                    let e = self
                        .controller
                        .next_update()
                        .map_err(|_| Error::Controller)?;
                    self.update = Some(u);
                    if let Some(e) = e {
                        if let Some(event) = self.controller_event(e)? {
                            return Ok(Some(event));
                        }
                        continue;
                    }
                    if self.controller.number_event_pending() {
                        continue;
                    }
                    self.update.as_mut().unwrap().part = Part::Done;
                    match self.probe {
                        Probe::MultiplierNumber => {
                            self.probe = Probe::MultipliedZero(false);
                            self.emit(Queued::MultiplierCloneReady)?;
                        }
                        Probe::MultipliedZero(true) => self.measure_ready()?,
                        _ => {}
                    }
                }
                Part::Done => {
                    self.update = None;
                    return Ok(None);
                }
            }
        }
    }
}

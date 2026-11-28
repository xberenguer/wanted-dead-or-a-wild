//! Source CountupController subset for ordinary grid text: Instant and the
//! default/authored MultiplyAdd profiles. No game/outcome/audio mutation.
//! See work/countup-source/probe.cjs: literal original controller, Nt and z.
//! Geometry is supplied from real text bounds, never estimated from amounts.
pub const MAX_MULTIPLIERS: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Capacity,
    Updating,
    Unsupported,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Profile {
    Default,
    TrainNormal,
    Authored,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Instant(f64),
    MultiplyAdd { duration: f64, profile: Profile },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub amount_width: f64,
    pub multiplier_width: f64,
    pub signed_parent_scale_x: f64,
}
impl Bounds {
    fn valid(self) -> bool {
        self.amount_width.is_finite()
            && self.multiplier_width.is_finite()
            && self.amount_width >= 0.
            && self.multiplier_width >= 0.
            && self.signed_parent_scale_x.is_finite()
            && self.signed_parent_scale_x != 0.
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub value: f64,
    /// Source literal suffix; only Instant assigns it to the number element.
    pub suffix: Option<&'static str>,
    pub base_value: Option<f64>,
    pub multipliers: [f64; MAX_MULTIPLIERS],
    pub multiplier_count: u8,
    /// Distinguishes an absent array (click skip resolves show) from [] (doesn't).
    pub has_multipliers: bool,
    pub multiplicative: bool,
    pub pause_duration: f64,
    pub count_to_sum: bool,
}
impl Step {
    pub const fn amount(value: f64) -> Self {
        Self {
            value,
            suffix: None,
            base_value: None,
            multipliers: [0.; 5],
            multiplier_count: 0,
            has_multipliers: false,
            multiplicative: false,
            pause_duration: 0.,
            count_to_sum: true,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Show {
        duration: f64,
        value: f64,
        multiplied: bool,
    },
    MultiplierStart {
        index: i8,
        multiplier: f64,
        value: f64,
    },
    Apply {
        index: i8,
        multiplier: f64,
        value: f64,
    },
    Remove {
        index: i8,
        multiplier: f64,
        value: f64,
    },
    Result {
        index: i8,
        multiplier: f64,
        value: f64,
    },
    Complete,
}
/// Resource-side NumberElement work, separate from game/audio publications.
/// Drain synchronously when observation is enabled. A forced Set still rebuilds
/// identical glyphs; an Update compares the original formatted bodies instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberPart {
    Amount,
    Multiplier,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberAction {
    Reset,
    Set,
    Update,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberEvent {
    pub part: NumberPart,
    pub action: NumberAction,
    pub before: f64,
    pub value: f64,
    pub start: f64,
    pub end: f64,
    pub center_reset: bool,
    pub suffix: Option<&'static str>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub scale: f64,
    pub scale_z: f64,
    /// Internal assigned profiles have no Color tween. Outer text alpha is separate.
    pub opacity: f64,
    pub visible: bool,
}
impl Pose {
    const NEW: Self = Self {
        x: 0.,
        y: 0.,
        z: 0.,
        scale: 1.,
        scale_z: 1.,
        opacity: 1.,
        visible: false,
    };
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub amount: f64,
    /// Source NumberElement start/end fields used by minimum-decimal formatting.
    pub amount_start: f64,
    pub amount_end: f64,
    pub amount_center_reset: bool,
    pub amount_suffix: Option<&'static str>,
    pub multiplier: f64,
    pub multiplier_start: f64,
    pub multiplier_end: f64,
    pub multiplier_center_reset: bool,
    pub amount_pose: Pose,
    pub multiplier_pose: Pose,
    pub container_x: f64,
    pub complete: bool,
}
#[derive(Clone, Copy, Debug)]
struct Number {
    value: f64,
    target: f64,
    format_start: f64,
    center_reset: bool,
    from: f64,
    elapsed: f64,
    duration: f64,
    active: bool,
    waiting: bool,
}
impl Number {
    const fn new(value: f64) -> Self {
        Self {
            value,
            target: value,
            format_start: value,
            center_reset: false,
            from: value,
            elapsed: 0.,
            duration: 0.,
            active: false,
            waiting: false,
        }
    }
    // Literal CountupElement.countTo: immediate value still awaits a later
    // element update. Positive interpolation completes on that update signal.
    fn count_to(&mut self, target: f64, duration: f64, wait: bool) {
        // Source _startValue is the OLD end, not interpolation's current value.
        self.format_start = self.target;
        // Assigned source calls omit n or explicitly pass true. Whether this
        // caller awaits the returned number future is a separate concern.
        self.center_reset = true;
        self.from = self.value;
        self.target = target;
        self.elapsed = 0.;
        self.duration = duration;
        self.active = duration != 0. && self.value != target;
        if !self.active {
            self.value = target;
        }
        self.waiting = wait;
    }
    fn update(&mut self, dt: f64) -> bool {
        if self.active {
            self.elapsed += dt;
            let p = if self.duration <= 0. {
                1.
            } else {
                (self.elapsed / self.duration).min(1.)
            };
            self.value = self.from * (1. - p) + self.target * p;
            if p >= 1. {
                self.active = false;
            }
        }
        let done = self.waiting && !self.active;
        if done {
            self.waiting = false;
        }
        done
    }
    fn skip(&mut self) -> bool {
        if self.active {
            self.elapsed = self.duration + 1.;
        }
        self.update(0.)
    }
}
#[derive(Clone, Copy, Debug)]
struct Tween {
    from: f64,
    to: f64,
    time: f64,
    duration: f64,
    out: bool,
    active: bool,
}
impl Tween {
    const NONE: Self = Self {
        from: 0.,
        to: 0.,
        time: 0.,
        duration: 0.,
        out: false,
        active: false,
    };
    fn start(from: f64, to: f64, duration: f64, out: bool) -> Self {
        Self {
            from,
            to,
            time: 0.,
            duration,
            out,
            active: true,
        }
    }
    fn update(&mut self, dt: f64) -> Option<f64> {
        if !self.active {
            return None;
        }
        self.time += dt;
        let p = if self.duration <= 0. {
            1.
        } else {
            (self.time / self.duration).min(1.)
        };
        let c = if self.out { -p * (p - 2.) } else { p };
        let value = self.from * (1. - c) + self.to * c;
        if p >= 1. {
            self.active = false;
        }
        Some(value)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Group {
    None,
    Enter,
    Remove,
    SumRemove,
}
#[derive(Clone, Copy, Debug)]
struct Object {
    pose: Pose,
    pos: Tween,
    scale: Tween,
    scale_z: bool,
    group: Group,
    wait_pos: bool,
    wait_scale: bool,
}
impl Object {
    const NEW: Self = Self {
        pose: Pose::NEW,
        pos: Tween::NONE,
        scale: Tween::NONE,
        scale_z: false,
        group: Group::None,
        wait_pos: false,
        wait_scale: false,
    };
    fn start(&mut self, x: Option<(f64, f64)>, scale: Option<(f64, f64, bool)>, group: Group) {
        if let Some((target, duration)) = x {
            self.pos = Tween::start(self.pose.x, target, duration, false);
        }
        if let Some((from, duration, out)) = scale {
            self.scale_z = false;
            self.scale = Tween::start(from, 1., duration, out);
        }
        // Literal z.tween eagerly calls z.update(0), then joins updateComplete.
        self.values(0.);
        self.group = group;
        self.wait_pos = x.is_some();
        self.wait_scale = scale.is_some();
    }
    fn values(&mut self, dt: f64) {
        if let Some(x) = self.pos.update(dt) {
            self.pose.x = x;
        }
        if let Some(x) = self.scale.update(dt) {
            self.pose.scale = x;
            if self.scale_z {
                self.pose.scale_z = x;
            }
        }
    }
    fn update(&mut self, dt: f64) -> Group {
        self.values(dt);
        if self.group != Group::None
            && (!self.wait_pos || !self.pos.active)
            && (!self.wait_scale || !self.scale.active)
        {
            let group = self.group;
            self.group = Group::None;
            group
        } else {
            Group::None
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Idle,
    Pause,
    Instant,
    Base,
    Pre,
    Multiplier,
    Enter,
    RepeatBase,
    Hold,
    Removing,
    Sum,
    SumRemoving,
    Done,
}
#[derive(Clone, Copy, Debug)]
struct Timer {
    seconds: f64,
    tag: u8,
    generation: u32,
}
impl Timer {
    const EMPTY: Self = Self {
        seconds: 0.,
        tag: 0,
        generation: 0,
    };
}
#[derive(Clone, Copy, Debug)]
enum Callback {
    Publication(Event),
    Number(NumberEvent),
}

/// `begin_update` + `next_update` are caller-resumable. Deliver each event
/// synchronously before calling again, so a following show() may append timers
/// during the same source Component.update, before its old timer is removed.
/// With number observation enabled, None may mean a Number callback is pending;
/// drain it and update actual glyph bounds before resuming this same traversal.
#[derive(Clone, Debug)]
pub struct Controller {
    style: Style,
    step: Step,
    bounds: Bounds,
    instant: bool,
    multiplied: bool,
    stage: Stage,
    amount: Number,
    amount_suffix: Option<&'static str>,
    multiplier: Number,
    amount_object: Object,
    multiplier_object: Object,
    container: Object,
    timers: [Timer; 8],
    timer_count: usize,
    timer_cursor: usize,
    pending_remove: Option<usize>,
    generation: u32,
    update_part: u8,
    delta: f64,
    events: [Option<Callback>; 8],
    event_count: usize,
    instant_timer: bool,
    instant_number: bool,
    groups: u8,
    aggregate: f64,
    remove_index: i8,
    observe_numbers: bool,
    pending_number_done: Option<bool>,
}
impl Controller {
    pub const fn new(initial_amount: f64) -> Self {
        Self {
            style: Style::Instant(0.),
            step: Step::amount(0.),
            bounds: Bounds {
                amount_width: 0.,
                multiplier_width: 0.,
                signed_parent_scale_x: 1.,
            },
            instant: false,
            multiplied: false,
            stage: Stage::Idle,
            amount: Number::new(initial_amount),
            amount_suffix: None,
            multiplier: Number::new(0.),
            amount_object: Object::NEW,
            multiplier_object: Object::NEW,
            container: Object::NEW,
            timers: [Timer::EMPTY; 8],
            timer_count: 0,
            timer_cursor: 0,
            pending_remove: None,
            generation: 0,
            update_part: 0,
            delta: 0.,
            events: [None; 8],
            event_count: 0,
            instant_timer: false,
            instant_number: false,
            groups: 0,
            aggregate: 0.,
            remove_index: -1,
            observe_numbers: false,
            pending_number_done: None,
        }
    }
    /// Enable before the first show. Existing numerical/source publication
    /// callers can keep observation disabled and retain their original API.
    pub fn observe_numbers(&mut self) -> Result<(), Error> {
        if self.stage != Stage::Idle || self.observe_numbers {
            return Err(Error::Updating);
        }
        self.observe_numbers = true;
        Ok(())
    }
    pub fn number_event_pending(&self) -> bool {
        matches!(self.events[0], Some(Callback::Number(_))) && self.event_count != 0
    }
    pub fn pop_number_event(&mut self) -> Option<NumberEvent> {
        if self.event_count == 0 {
            return None;
        }
        let Some(Callback::Number(e)) = self.events[0] else {
            return None;
        };
        self.events.copy_within(1..self.event_count, 0);
        self.event_count -= 1;
        self.events[self.event_count] = None;
        Some(e)
    }
    fn number_event(
        &mut self,
        part: NumberPart,
        action: NumberAction,
        before: f64,
    ) -> Result<(), Error> {
        if !self.observe_numbers {
            return Ok(());
        }
        if self.event_count == self.events.len() {
            return Err(Error::Capacity);
        }
        let n = match part {
            NumberPart::Amount => self.amount,
            NumberPart::Multiplier => self.multiplier,
        };
        self.events[self.event_count] = Some(Callback::Number(NumberEvent {
            part,
            action,
            before,
            value: n.value,
            start: n.format_start,
            end: n.target,
            center_reset: n.center_reset,
            suffix: if part == NumberPart::Amount {
                self.amount_suffix
            } else {
                None
            },
        }));
        self.event_count += 1;
        Ok(())
    }
    fn number_count_to(
        &mut self,
        part: NumberPart,
        target: f64,
        duration: f64,
        wait: bool,
    ) -> Result<(), Error> {
        let n = match part {
            NumberPart::Amount => &mut self.amount,
            NumberPart::Multiplier => &mut self.multiplier,
        };
        let before = n.value;
        let force = duration == 0. || before == target;
        n.count_to(target, duration, wait);
        if force {
            self.number_event(part, NumberAction::Set, before)?;
        }
        Ok(())
    }
    fn emit(&mut self, event: Event) -> Result<(), Error> {
        if self.event_count == self.events.len() {
            return Err(Error::Capacity);
        }
        self.events[self.event_count] = Some(Callback::Publication(event));
        self.event_count += 1;
        Ok(())
    }
    pub fn pop_event(&mut self) -> Option<Event> {
        if self.event_count == 0 {
            return None;
        }
        let Some(Callback::Publication(event)) = self.events[0] else {
            return None;
        };
        self.events.copy_within(1..self.event_count, 0);
        self.event_count -= 1;
        self.events[self.event_count] = None;
        Some(event)
    }
    fn number_completed(&mut self, multiplier: bool) -> Result<(), Error> {
        if self.observe_numbers {
            if self.pending_number_done.is_some() {
                return Err(Error::Updating);
            }
            self.pending_number_done = Some(multiplier);
            Ok(())
        } else {
            self.number_done(multiplier)
        }
    }
    fn after(&mut self, seconds: f64, tag: u8) -> Result<(), Error> {
        if self.timer_count == self.timers.len() {
            return Err(Error::Capacity);
        }
        self.timers[self.timer_count] = Timer {
            seconds,
            tag,
            generation: self.generation,
        };
        self.timer_count += 1;
        Ok(())
    }
    pub fn show(
        &mut self,
        step: Step,
        style: Style,
        bounds: Bounds,
        instant: bool,
        multiplied: bool,
    ) -> Result<(), Error> {
        self.show_with_trigger(step, style, bounds, instant, multiplied, true)
    }
    /// TextPresentation publishes its initial Show before asynchronous bounds
    /// measurement, then starts this initialized program quietly. Its second
    /// multiplied show also passes false, matching source showTrigger=false.
    pub fn show_with_trigger(
        &mut self,
        step: Step,
        style: Style,
        bounds: Bounds,
        instant: bool,
        multiplied: bool,
        show_trigger: bool,
    ) -> Result<(), Error> {
        if !matches!(self.stage, Stage::Idle | Stage::Done) {
            return Err(Error::Unsupported);
        }
        let duration = match style {
            Style::Instant(d) | Style::MultiplyAdd { duration: d, .. } => d,
        };
        if !duration.is_finite()
            || duration < 0.
            || !step.value.is_finite()
            || step.value < 0.
            || !step.pause_duration.is_finite()
            || step.pause_duration < 0.
            || step.multiplier_count > 5
            || !bounds.valid()
        {
            return Err(Error::Input);
        }
        if matches!(style, Style::MultiplyAdd { .. })
            && (!step.has_multipliers || step.base_value.is_none_or(|x| !x.is_finite() || x < 0.))
        {
            return Err(Error::Unsupported);
        }
        // Unassigned zero-duration MultiplyAdd has a distinct immediate guard
        // in source tweenMultiplyCountups; do not approximate that branch.
        if matches!(style, Style::MultiplyAdd { duration: 0., .. }) {
            return Err(Error::Unsupported);
        }
        if step.multipliers[..step.multiplier_count as usize]
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err(Error::Input);
        }
        self.generation = self.generation.wrapping_add(1);
        self.style = style;
        self.step = step;
        self.bounds = bounds;
        self.instant = instant;
        self.multiplied = multiplied;
        self.multiplier = Number::new(0.);
        self.number_event(NumberPart::Multiplier, NumberAction::Reset, 0.)?;
        self.multiplier_object = Object::NEW;
        self.instant_number = false;
        self.instant_timer = false;
        self.groups = 0;
        self.amount_object.pose.visible = !multiplied;
        if !instant && show_trigger {
            self.emit(Event::Show {
                duration,
                value: step.value,
                multiplied: match style {
                    Style::MultiplyAdd { .. } => true,
                    _ => multiplied,
                },
            })?;
        }
        if !instant && step.pause_duration > 0. {
            self.stage = Stage::Pause;
            self.after(step.pause_duration, 1)
        } else {
            self.start()
        }
    }
    fn start(&mut self) -> Result<(), Error> {
        self.amount_object.pose.visible = !self.instant;
        match self.style {
            Style::Instant(duration) => {
                self.amount_suffix = self.step.suffix;
                self.stage = Stage::Instant;
                self.number_count_to(NumberPart::Amount, self.step.value, 0., true)?;
                self.after(if self.instant { 0. } else { duration }, 2)
            }
            Style::MultiplyAdd { .. } => {
                self.multiplier_object.pose.z = self.amount_object.pose.z + 0.01;
                let mut aggregate = if self.step.multiplicative { 1. } else { 0. };
                self.remove_index = -1;
                for &n in &self.step.multipliers[..self.step.multiplier_count as usize] {
                    aggregate = if self.step.multiplicative {
                        aggregate * n
                    } else {
                        aggregate + n
                    };
                }
                self.aggregate = aggregate;
                let mut prefix = if self.step.multiplicative { 1. } else { 0. };
                for (i, &n) in self.step.multipliers[..self.step.multiplier_count as usize]
                    .iter()
                    .enumerate()
                {
                    prefix = if self.step.multiplicative {
                        prefix * n
                    } else {
                        prefix + n
                    };
                    if prefix == aggregate && self.remove_index < 0 {
                        self.remove_index = i as i8;
                    }
                }
                self.number_count_to(NumberPart::Amount, self.step.base_value.unwrap(), 0., false)?;
                self.stage = Stage::Base;
                self.after(0.01, 3)
            }
        }
    }
    fn finish(&mut self) -> Result<(), Error> {
        if self.stage != Stage::Done {
            self.stage = Stage::Done;
            self.emit(Event::Complete)?;
        }
        Ok(())
    }
    fn duration(&self) -> f64 {
        match self.style {
            Style::Instant(d) | Style::MultiplyAdd { duration: d, .. } => {
                if self.instant {
                    0.
                } else {
                    d
                }
            }
        }
    }
    fn profile(&self) -> Profile {
        match self.style {
            Style::MultiplyAdd { profile, .. } => profile,
            _ => Profile::Default,
        }
    }
    fn timer(&mut self, tag: u8) -> Result<(), Error> {
        match tag {
            1 => self.start(),
            2 => {
                self.instant_timer = true;
                if self.instant_number {
                    self.finish()
                } else {
                    Ok(())
                }
            }
            3 => {
                self.stage = Stage::Pre;
                self.after(0., 4)
            }
            4 => {
                self.stage = Stage::Multiplier;
                self.multiplier_object.pose.x = 0.;
                self.multiplier_object.pose.y = 0.;
                self.multiplier_object.pose.z = 0.;
                self.number_count_to(NumberPart::Multiplier, self.aggregate, 0., true)?;
                Ok(())
            }
            5 => {
                self.emit(Event::Result {
                    index: self.remove_index,
                    multiplier: self.aggregate,
                    value: self.step.value,
                })?;
                self.start_groups(false);
                Ok(())
            }
            6 => {
                if self.instant || self.profile() == Profile::Default {
                    self.finish()
                } else {
                    self.stage = Stage::SumRemoving;
                    self.amount_object
                        .start(Some((0., 0.)), None, Group::SumRemove);
                    Ok(())
                }
            }
            7 => {
                if !self.step.has_multipliers {
                    self.finish()
                } else {
                    Ok(())
                }
            }
            _ => Err(Error::Unsupported),
        }
    }
    fn start_groups(&mut self, enter: bool) {
        self.stage = if enter { Stage::Enter } else { Stage::Removing };
        self.groups = 0;
        self.multiplier_object.pose.visible = !self.instant;
        let group = if enter { Group::Enter } else { Group::Remove };
        let half_multiplier = 0.5 * self.bounds.multiplier_width;
        let half_amount = 0.5 * self.bounds.amount_width;
        let half_total = 0.5 * (self.bounds.multiplier_width + self.bounds.amount_width);
        let amount_target = -(half_total - half_amount) / self.bounds.signed_parent_scale_x;
        let multiplier_target = (half_total - half_multiplier) / self.bounds.signed_parent_scale_x;
        let instant = self.instant;
        let forced = |d| if instant { 0. } else { d };
        if self.profile() == Profile::Default {
            self.container.start(Some((0., forced(0.06))), None, group);
            self.amount_object.start(
                Some((if enter { amount_target } else { 0. }, forced(0.06))),
                None,
                group,
            );
            self.multiplier_object.start(
                Some((if enter { multiplier_target } else { 0. }, forced(0.06))),
                None,
                group,
            );
        } else {
            self.container.start(
                Some((0., if enter { forced(0.06) } else { 0. })),
                None,
                group,
            );
            self.amount_object.start(
                Some((if enter { amount_target } else { 0. }, 0.)),
                if enter {
                    Some((
                        1.1,
                        forced(if self.profile() == Profile::TrainNormal {
                            0.3
                        } else {
                            0.2
                        }),
                        true,
                    ))
                } else {
                    None
                },
                group,
            );
            self.multiplier_object.start(
                Some((if enter { multiplier_target - 0.02 } else { 0. }, 0.)),
                if enter {
                    Some((1.1, forced(0.1), true))
                } else {
                    None
                },
                group,
            );
        }
    }
    fn number_done(&mut self, multiplier: bool) -> Result<(), Error> {
        if multiplier && self.stage == Stage::Multiplier {
            if !self.instant {
                self.emit(Event::MultiplierStart {
                    index: self.step.multiplier_count as i8 - 1,
                    multiplier: self.aggregate,
                    value: self.step.value,
                })?;
            }
            self.start_groups(true);
        } else if !multiplier {
            match self.stage {
                Stage::Instant => {
                    self.instant_number = true;
                    if self.instant_timer {
                        self.finish()?;
                    }
                }
                Stage::RepeatBase => {
                    self.emit(Event::Remove {
                        index: self.remove_index,
                        multiplier: self.aggregate,
                        value: self.step.value,
                    })?;
                    self.stage = Stage::Hold;
                    self.after(self.duration(), 5)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
    fn group_done(&mut self, object: u8, group: Group) -> Result<(), Error> {
        if group == Group::None {
            return Ok(());
        }
        if group == Group::SumRemove {
            return self.finish();
        }
        if group == Group::Remove && object == 2 {
            self.multiplier_object.pose.visible = false;
        }
        self.groups |= 1 << object;
        if self.groups != 7 {
            return Ok(());
        }
        if group == Group::Enter {
            if !self.instant {
                self.emit(Event::Apply {
                    index: self.step.multiplier_count as i8 - 1,
                    multiplier: self.aggregate,
                    value: self.step.value,
                })?;
            }
            self.stage = Stage::RepeatBase;
            self.number_count_to(
                NumberPart::Amount,
                self.step.base_value.unwrap(),
                self.duration(),
                true,
            )?;
        } else if self.step.count_to_sum {
            self.stage = Stage::Sum;
            if !self.instant && self.profile() != Profile::Default {
                self.amount_object
                    .start(Some((0., 0.)), Some((1.4, 0.1, true)), Group::None);
                self.amount_object.scale_z = true;
                self.amount_object.pose.scale_z = self.amount_object.pose.scale;
            }
            self.number_count_to(NumberPart::Amount, self.step.value, 0., false)?;
            self.after(0., 6)?;
        } else {
            self.finish()?;
        }
        Ok(())
    }
    pub fn skip(&mut self) -> Result<(), Error> {
        let before = self.amount.value;
        let done = self.amount.skip();
        self.number_event(NumberPart::Amount, NumberAction::Update, before)?;
        if done {
            self.number_completed(false)?;
        }
        // Multiplied steps keep this bookkeeping timer too; callback tests the
        // current step, matching skip()'s delayed mutable _currStep lookup.
        self.after(0., 7)
    }
    pub fn complete(&self) -> bool {
        self.stage == Stage::Done
    }
    /// Refresh from the actual text objects/parent transform before updating
    /// this subtree. Source samples bounds when multiplier countTo completes;
    /// targets already captured by an active tween do not follow later changes.
    pub fn set_bounds(&mut self, bounds: Bounds) -> Result<(), Error> {
        if !bounds.valid() {
            return Err(Error::Input);
        }
        self.bounds = bounds;
        Ok(())
    }
    pub fn state(&self) -> State {
        State {
            amount: self.amount.value,
            amount_start: self.amount.format_start,
            amount_end: self.amount.target,
            amount_center_reset: self.amount.center_reset,
            amount_suffix: self.amount_suffix,
            multiplier: self.multiplier.value,
            multiplier_start: self.multiplier.format_start,
            multiplier_end: self.multiplier.target,
            multiplier_center_reset: self.multiplier.center_reset,
            amount_pose: self.amount_object.pose,
            multiplier_pose: self.multiplier_object.pose,
            container_x: self.container.pose.x,
            complete: self.complete(),
        }
    }
    pub fn begin_update(&mut self, delta: f64) -> Result<(), Error> {
        if self.update_part != 0
            || self.observe_numbers && (self.event_count != 0 || self.pending_number_done.is_some())
        {
            return Err(Error::Updating);
        }
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Input);
        }
        self.delta = delta;
        self.timer_cursor = 0;
        self.pending_remove = None;
        self.update_part = 1;
        Ok(())
    }
    pub fn next_update(&mut self) -> Result<Option<Event>, Error> {
        self.next_update_inner(0)
    }
    /// Source entity systems run Actor.g.update, then the entity's Rendering F,
    /// then child entities. Drain this method, advance that outer F (including
    /// synchronous updateComplete callbacks), then drain ordinary next_update.
    /// New controller timers registered by outer F wait until the next tick.
    pub fn next_update_until_parent(&mut self) -> Result<Option<Event>, Error> {
        self.next_update_inner(2)
    }
    pub fn parent_update_pending(&self) -> bool {
        self.update_part == 2 && self.event_count == 0
    }
    /// Stop AFTER the original amount object and NumberElement update, before
    /// the multiplier sibling. The host advances hidden amount measurement
    /// clone children here; their callbacks may quietly start the real show.
    pub fn next_update_until_amount(&mut self) -> Result<Option<Event>, Error> {
        self.next_update_inner(5)
    }
    pub fn amount_update_pending(&self) -> bool {
        self.update_part == 5 && self.event_count == 0
    }
    fn next_update_inner(&mut self, stop_at: u8) -> Result<Option<Event>, Error> {
        loop {
            if self.number_event_pending() {
                return Ok(None);
            }
            if let Some(event) = self.pop_event() {
                return Ok(Some(event));
            }
            if let Some(multiplier) = self.pending_number_done.take() {
                self.number_done(multiplier)?;
                continue;
            }
            if stop_at != 0 && self.update_part == stop_at {
                return Ok(None);
            }
            match self.update_part {
                0 => return Ok(None),
                1 => {
                    if let Some(index) = self.pending_remove.take() {
                        self.timers.copy_within(index + 1..self.timer_count, index);
                        self.timer_count -= 1;
                    }
                    if self.timer_cursor < self.timer_count {
                        let index = self.timer_cursor;
                        self.timer_cursor += 1;
                        self.timers[index].seconds -= self.delta;
                        if self.timers[index].seconds <= 0. {
                            let timer = self.timers[index];
                            self.pending_remove = Some(index);
                            if timer.generation == self.generation {
                                self.timer(timer.tag)?;
                            }
                        }
                    } else {
                        self.update_part = 2;
                    }
                }
                2 => {
                    self.update_part = 3;
                    let g = self.container.update(self.delta);
                    self.group_done(0, g)?;
                }
                3 => {
                    self.update_part = 4;
                    let g = self.amount_object.update(self.delta);
                    self.group_done(1, g)?;
                }
                4 => {
                    self.update_part = 5;
                    let before = self.amount.value;
                    let done = self.amount.update(self.delta);
                    self.number_event(NumberPart::Amount, NumberAction::Update, before)?;
                    if done {
                        self.number_completed(false)?;
                    }
                }
                5 => {
                    self.update_part = 6;
                    let g = self.multiplier_object.update(self.delta);
                    self.group_done(2, g)?;
                }
                6 => {
                    self.update_part = 0;
                    let before = self.multiplier.value;
                    let done = self.multiplier.update(self.delta);
                    self.number_event(NumberPart::Multiplier, NumberAction::Update, before)?;
                    if done {
                        self.number_completed(true)?;
                    }
                }
                _ => return Err(Error::Updating),
            }
        }
    }
}

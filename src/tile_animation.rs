//! Retained TileTargetAnimator state, material writes and callback boundaries.
//! Texture keys and animation descriptors are caller-owned identities/data.
//! This is not the higher SymbolAnimator queue/overlay or Game completion gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reset {
    Last,
    First,
    Current,
    Frame(i32),
    Original,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Default,
    Immediate,
    Frame(i32),
    Last,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    Immediate,
    Frame(i32),
    Last,
}
#[derive(Clone, Copy, Debug)]
pub struct Animation<'a> {
    pub frames: &'a [Option<Tile>],
    pub width: f64,
    pub height: f64,
    pub fps: f64,
    pub looping: bool,
    pub start: i32,
    pub end: Option<i32>,
    pub reset: Option<Reset>,
    pub target: u8,
}
/// Material dimensions retain nulls: reset before an original play can write
/// nulls, and texture identity (not equal pixels) determines saved dimensions.
pub trait Material {
    fn targets(&self) -> usize;
    fn diffuse(&self, target: u8) -> Option<Tile>;
    fn width(&self, target: u8) -> Option<f64>;
    fn height(&self, target: u8) -> Option<f64>;
    fn set_diffuse(&mut self, target: u8, value: Option<Tile>);
    fn set_width(&mut self, target: u8, value: Option<f64>);
    fn set_height(&mut self, target: u8, value: Option<f64>);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Future {
    Observed(u32),
    Silent,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Animation,
    Target,
    Capacity,
    Scope,
    Counter,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Complete(u32),
}
#[derive(Clone, Copy, Debug)]
enum Tail {
    Reset,
    Loop,
    Immediate(Future),
}
#[derive(Clone, Copy, Debug)]
struct Call {
    scope: Scope,
    phase: u8,
    tail: Tail,
}
#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub animation: Option<usize>,
    pub transition: Option<(usize, Option<i32>)>,
    pub current: i32,
    pub start: i32,
    pub end: i32,
    pub end_override: Option<i32>,
    pub original: Option<Tile>,
    pub reset: Option<Tile>,
    pub width_before: Option<f64>,
    pub height_before: Option<f64>,
    pub time: f64,
    pub duration: f64,
    pub loops: u64,
    pub play: Option<Future>,
    pub stop: Option<Future>,
}
/// One original oc instance. Multiple retained animators may share the same
/// material and animation descriptors; pass those same stores on each call.
pub struct Animator<const C: usize = 8> {
    state: Snapshot,
    calls: [Option<Call>; C],
    len: usize,
    next_scope: u32,
}
impl<const C: usize> Animator<C> {
    pub fn new(material: &impl Material) -> Result<Self, Error> {
        if C == 0 {
            return Err(Error::Capacity);
        }
        if material.targets() == 0 {
            return Err(Error::Target);
        }
        Ok(Self {
            state: Snapshot {
                animation: None,
                transition: None,
                current: -1,
                start: 0,
                end: 0,
                end_override: None,
                original: material.diffuse(0),
                reset: None,
                width_before: None,
                height_before: None,
                time: 0.,
                duration: 0.,
                loops: 0,
                play: None,
                stop: None,
            },
            calls: [None; C],
            len: 0,
            next_scope: 1,
        })
    }
    pub fn snapshot(&self) -> Snapshot {
        self.state
    }
    pub fn current_frame(&self, animations: &[Animation<'_>]) -> Option<Tile> {
        let i = self.state.animation?;
        animations
            .get(i)?
            .frames
            .get(usize::try_from(self.state.current).ok()?)
            .copied()
            .flatten()
    }
    pub fn set_original(&mut self, tile: Option<Tile>) {
        self.state.original = tile
    }
    fn config<'a, 'b>(
        animations: &'a [Animation<'b>],
        index: usize,
        targets: usize,
    ) -> Result<&'a Animation<'b>, Error> {
        let a = animations.get(index).ok_or(Error::Animation)?;
        if usize::from(a.target) >= targets {
            return Err(Error::Target);
        }
        let end = a
            .end
            .unwrap_or(a.frames.len() as i32 - 1)
            .min(a.frames.len() as i32 - 1);
        if a.frames.is_empty()
            || a.frames.len() > i32::MAX as usize
            || !a.frames.iter().any(Option::is_some)
            || !a.fps.is_finite()
            || a.fps <= 0.
            || a.start.max(0) > end
            || ![a.width, a.height]
                .iter()
                .all(|v| v.is_finite() && *v >= 0.)
        {
            return Err(Error::Animation);
        }
        Ok(a)
    }
    fn determine(
        &self,
        animations: &[Animation<'_>],
        reset: Option<Reset>,
    ) -> Result<Option<Tile>, Error> {
        let Some(reset) = reset else {
            return Ok(self.state.reset);
        };
        if reset == Reset::Original {
            return Ok(self.state.original);
        }
        let a = animations
            .get(self.state.animation.ok_or(Error::Animation)?)
            .ok_or(Error::Animation)?;
        let n = match reset {
            Reset::Last => self.state.end,
            Reset::First => self.state.start,
            Reset::Current => self.state.current,
            Reset::Frame(n) => n.max(0).min(self.state.end),
            Reset::Original => unreachable!(),
        };
        Ok(usize::try_from(n)
            .ok()
            .and_then(|i| a.frames.get(i))
            .copied()
            .flatten())
    }
    /// Play replaces callbacks without resolving the old play/stop futures. Loop
    /// override mutates the shared descriptor, exactly like the original object.
    pub fn play(
        &mut self,
        animations: &mut [Animation<'_>],
        index: usize,
        looping: Option<bool>,
        reset: Option<Reset>,
        transition: Option<Transition>,
        future: Future,
        material: &mut impl Material,
    ) -> Result<(), Error> {
        let a = *Self::config(animations, index, material.targets())?;
        if transition.is_some() && self.state.animation.is_none() {
            return Err(Error::Animation);
        }
        if let Some(i) = self.state.animation {
            Self::config(animations, i, material.targets())?;
        }
        if self.state.original.is_none() {
            self.state.original = a.frames.iter().copied().flatten().next()
        }
        if let Some(v) = looping {
            animations[index].looping = v
        }
        let reset = a.reset.or(reset).unwrap_or(Reset::Original);
        if let Some(t) = transition {
            let at = match t {
                Transition::Immediate => Some(self.state.current.max(0)),
                Transition::Frame(n) => Some(n),
                Transition::Last => animations[self.state.animation.unwrap()].end,
            };
            self.state.transition = Some((index, at));
        } else {
            self.state.animation = Some(index);
            self.state.current = -1;
            self.state.start = a.start.max(0);
            self.state.end = a
                .end
                .unwrap_or(a.frames.len() as i32 - 1)
                .min(a.frames.len() as i32 - 1);
        }
        self.state.reset = self.determine(animations, Some(reset))?;
        let active = &animations[self.state.animation.unwrap()];
        if self.state.play.is_none() && self.state.loops == 0 {
            if self.state.reset != self.state.original {
                self.state.width_before = Some(active.width);
                self.state.height_before = Some(active.height)
            } else {
                self.state.width_before = material.width(active.target);
                self.state.height_before = material.height(active.target)
            }
        }
        material.set_width(active.target, Some(active.width));
        material.set_height(active.target, Some(active.height));
        self.state.time = (1. / a.fps) * f64::from(self.state.end - self.state.start + 1);
        self.state.duration = self.state.time;
        self.state.play = Some(future);
        self.state.stop = None;
        Ok(())
    }
    fn reserve(&self) -> Result<(), Error> {
        if self.len == C {
            return Err(Error::Capacity);
        }
        if self.next_scope == u32::MAX {
            return Err(Error::Counter);
        }
        Ok(())
    }
    fn push(&mut self, tail: Tail) -> Scope {
        let scope = Scope(self.next_scope);
        self.next_scope += 1;
        self.calls[self.len] = Some(Call {
            scope,
            phase: 0,
            tail,
        });
        self.len += 1;
        scope
    }
    fn reset_fields(
        &mut self,
        animations: &[Animation<'_>],
        material: &mut impl Material,
    ) -> Result<(), Error> {
        let target = self
            .state
            .animation
            .map(|i| animations.get(i).map(|a| a.target).ok_or(Error::Animation))
            .transpose()?
            .unwrap_or(0);
        if usize::from(target) >= material.targets() {
            return Err(Error::Target);
        }
        material.set_diffuse(target, self.state.reset);
        material.set_width(target, self.state.width_before);
        material.set_height(target, self.state.height_before);
        self.state.animation = None;
        self.state.transition = None;
        self.state.end_override = None;
        self.state.loops = 0;
        Ok(())
    }
    pub fn begin_cancel(
        &mut self,
        animations: &[Animation<'_>],
        material: &mut impl Material,
    ) -> Result<Scope, Error> {
        self.reserve()?;
        self.state.time = f64::INFINITY;
        self.reset_fields(animations, material)?;
        Ok(self.push(Tail::Reset))
    }
    /// Stop resolves immediately when inactive. Otherwise it installs a live stop
    /// callback and waits for the original old-frame comparison in update.
    pub fn stop(
        &mut self,
        animations: &mut [Animation<'_>],
        mode: Stop,
        reset: Option<Reset>,
        future: Future,
    ) -> Result<Option<Scope>, Error> {
        let Some(index) = self.state.animation else {
            self.reserve()?;
            return Ok(Some(self.push(Tail::Immediate(future))));
        };
        let new_reset = self.determine(animations, reset)?;
        let a = animations.get_mut(index).ok_or(Error::Animation)?;
        a.looping = false;
        self.state.reset = new_reset;
        self.state.end_override = match mode {
            Stop::Default => Some(self.state.end),
            Stop::Immediate => Some(self.state.current),
            Stop::Frame(n) => Some(n),
            Stop::Last => a.end,
        };
        self.state.stop = Some(future);
        Ok(None)
    }
    /// No delta is consumed twice across a callback. Drain this exact scope before
    /// advancing another frame; nested callbacks may open/drain child scopes.
    pub fn begin_update(
        &mut self,
        delta: f64,
        animations: &[Animation<'_>],
        material: &mut impl Material,
    ) -> Result<Option<Scope>, Error> {
        if !delta.is_finite() || delta < 0. {
            return Err(Error::Input);
        }
        self.reserve()?;
        let Some(index) = self.state.animation else {
            return Ok(None);
        };
        animations.get(index).ok_or(Error::Animation)?;
        self.state.time -= delta;
        let mut complete = false;
        let mut t = 1. - self.state.time / self.state.duration;
        if t >= 1. {
            t = 1.;
            complete = true
        }
        // Supported descriptors keep this expression within the JS int32 domain.
        let raw =
            (f64::from(self.state.start) * (1. - t) + f64::from(self.state.end + 1) * t) as i32;
        if raw != self.state.current {
            if self.state.end_override == Some(self.state.current) {
                complete = true
            }
            self.state.current = raw.max(self.state.start).min(self.state.end);
            if let Some((next, at)) = self.state.transition {
                if Some(self.state.current) == at {
                    self.state.animation = Some(next);
                    self.state.transition = None
                }
            }
            let current = animations
                .get(self.state.animation.unwrap())
                .ok_or(Error::Animation)?;
            if usize::from(current.target) >= material.targets() {
                return Err(Error::Target);
            }
            if let Some(tile) = usize::try_from(self.state.current)
                .ok()
                .and_then(|n| current.frames.get(n))
                .copied()
                .flatten()
            {
                material.set_diffuse(current.target, Some(tile));
            }
        }
        if !complete {
            return Ok(None);
        }
        let looping = animations
            .get(self.state.animation.unwrap())
            .ok_or(Error::Animation)?
            .looping;
        let tail = if looping {
            Tail::Loop
        } else {
            self.reset_fields(animations, material)?;
            Tail::Reset
        };
        Ok(Some(self.push(tail)))
    }
    pub fn current_call(&self) -> Option<Scope> {
        self.len
            .checked_sub(1)
            .and_then(|i| self.calls[i].map(|c| c.scope))
    }
    pub fn next_event(
        &mut self,
        scope: Scope,
        animations: &mut [Animation<'_>],
        material: &mut impl Material,
    ) -> Result<Option<Event>, Error> {
        if self.current_call() != Some(scope) {
            return Err(Error::Scope);
        }
        loop {
            let at = self.len - 1;
            let mut call = self.calls[at].unwrap();
            match call.phase {
                0 => {
                    call.phase = 1;
                    self.calls[at] = Some(call);
                    let future = match call.tail {
                        Tail::Immediate(f) => Some(f),
                        _ => self.state.play.take(),
                    };
                    if let Some(Future::Observed(tag)) = future {
                        return Ok(Some(Event::Complete(tag)));
                    }
                }
                1 => {
                    call.phase = 2;
                    self.calls[at] = Some(call);
                    if matches!(call.tail, Tail::Reset) {
                        if let Some(Future::Observed(tag)) = self.state.stop.take() {
                            return Ok(Some(Event::Complete(tag)));
                        }
                    }
                }
                2 => {
                    self.calls[at] = None;
                    self.len -= 1;
                    if matches!(call.tail, Tail::Loop) {
                        self.state.loops = self.state.loops.checked_add(1).ok_or(Error::Counter)?;
                        if self.state.play.is_none() {
                            let i = self.state.animation.ok_or(Error::Animation)?;
                            self.play(animations, i, None, None, None, Future::Silent, material)?;
                        }
                    }
                    return Ok(None);
                }
                _ => return Err(Error::Scope),
            }
        }
    }
}

//! Literal source quick-stop / stopReel future protocol, not a teleport or
//! motion simulator. Caller delivers actual attention future results. Future IDs
//! are native opaque registration tokens, never source pooled-object UIDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FutureId(u32);
impl FutureId {
    pub const fn key(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Busy,
    Capacity,
    Missing,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    ResetSpeed(u8),
    Attention {
        column: u8,
        future: FutureId,
        duration: f64,
        with_event_grid: bool,
    },
    Resolved {
        future: FutureId,
        value: bool,
    },
}
pub trait Sink {
    fn event(&mut self, event: Event);
}
#[derive(Clone, Copy, Debug)]
struct Future {
    id: FutureId,
    result: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
struct Delayed {
    future: FutureId,
    remaining: f64,
    attention_duration: f64,
}
/// Supported native one-stop-request-per-column cycle. Overlapping new stop
/// registrations are explicitly rejected instead of discarding old closures.
pub struct Protocol {
    pub quick_stop: bool,
    pub reveal_starting: bool,
    next: u32,
    current: [Option<Future>; 5],
    delayed: [Option<Delayed>; 5],
}
impl Protocol {
    pub const fn new() -> Self {
        Self {
            quick_stop: false,
            reveal_starting: false,
            next: 0,
            current: [None; 5],
            delayed: [None; 5],
        }
    }
    pub fn begin(&mut self) -> Result<(), Error> {
        if self.delayed.iter().any(Option::is_some)
            || self.current.iter().flatten().any(|f| f.result.is_none())
        {
            return Err(Error::Busy);
        }
        self.quick_stop = false;
        self.reveal_starting = true;
        self.current = [None; 5];
        Ok(())
    }
    pub fn start_complete(&mut self) {
        self.reveal_starting = false;
    }
    pub fn stop_reel<S: Sink>(
        &mut self,
        column: u8,
        delay: f64,
        attention: f64,
        sink: &mut S,
    ) -> Result<FutureId, Error> {
        let c = column as usize;
        if c >= 5 || !delay.is_finite() || !attention.is_finite() || delay < 0. || attention < 0. {
            return Err(Error::Input);
        }
        if self.current[c].is_some() {
            return Err(Error::Busy);
        }
        self.next = self.next.checked_add(1).ok_or(Error::Capacity)?;
        let id = FutureId(self.next);
        self.current[c] = Some(Future { id, result: None });
        let effective = if self.quick_stop && !self.reveal_starting {
            0.
        } else {
            delay
        };
        if effective == 0. {
            sink.event(Event::Attention {
                column,
                future: id,
                duration: attention,
                with_event_grid: true,
            });
        } else {
            self.delayed[c] = Some(Delayed {
                future: id,
                remaining: effective,
                attention_duration: attention,
            });
        }
        Ok(id)
    }
    /// Original quickStop's special reveal-action variant1 is a complete no-op.
    /// No source frame or Game clock is advanced. Existing scheduled stop actions
    /// survive forceStopReel; a later attention resolution cannot resolve twice.
    pub fn request<S: Sink>(
        &mut self,
        special_variant_one: bool,
        sink: &mut S,
    ) -> Result<(), Error> {
        if special_variant_one {
            return Ok(());
        }
        self.quick_stop = true;
        for c in 0..5 {
            sink.event(Event::ResetSpeed(c as u8));
            if let Some(f) = self.current[c] {
                if f.result.is_none() {
                    self.current[c].as_mut().unwrap().result = Some(false);
                    sink.event(Event::Resolved {
                        future: f.id,
                        value: false,
                    });
                }
            }
        }
        Ok(())
    }
    /// Integer-map keys0..4 are traversed in ascending order; no synthetic ticks.
    pub fn update<S: Sink>(&mut self, dt: f64, sink: &mut S) -> Result<(), Error> {
        if !dt.is_finite() || dt < 0. {
            return Err(Error::Input);
        }
        for c in 0..5 {
            if let Some(mut d) = self.delayed[c] {
                d.remaining -= dt;
                if d.remaining <= 0. {
                    self.delayed[c] = None;
                    sink.event(Event::Attention {
                        column: c as u8,
                        future: d.future,
                        duration: d.attention_duration,
                        with_event_grid: false,
                    });
                } else {
                    self.delayed[c] = Some(d)
                }
            }
        }
        Ok(())
    }
    pub fn attention_complete<S: Sink>(
        &mut self,
        future: FutureId,
        value: bool,
        sink: &mut S,
    ) -> Result<bool, Error> {
        let Some(f) = self.current.iter_mut().flatten().find(|f| f.id == future) else {
            return if future.0 > 0 && future.0 <= self.next {
                Ok(false)
            } else {
                Err(Error::Missing)
            };
        };
        if f.result.is_some() {
            return Ok(false);
        }
        f.result = Some(value);
        sink.event(Event::Resolved { future, value });
        Ok(true)
    }
    pub fn result(&self, future: FutureId) -> Result<Option<bool>, Error> {
        Ok(self
            .current
            .iter()
            .flatten()
            .find(|f| f.id == future)
            .ok_or(Error::Missing)?
            .result)
    }
    pub fn current(&self, column: usize) -> Option<(FutureId, Option<bool>)> {
        self.current
            .get(column)
            .copied()
            .flatten()
            .map(|f| (f.id, f.result))
    }
    pub fn delayed_remaining(&self, column: usize) -> Option<f64> {
        self.delayed
            .get(column)
            .copied()
            .flatten()
            .map(|d| d.remaining)
    }
    pub fn pending_actions(&self) -> usize {
        self.delayed.iter().flatten().count()
    }
}
impl Default for Protocol {
    fn default() -> Self {
        Self::new()
    }
}

//! Literal Wanted symbol/global tween recipes and xd.calculateTweenData.
//! Immutable source templates are cloned with each cell delay. No drawing,
//! financial randomness or universal presentation duration lives here.
use crate::{
    renderer_admission::{Kind, Registration},
    text_tween::Tween,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Duration {
    Undefined,
    Null,
    Seconds(f64),
}
impl Duration {
    pub fn number(self) -> f64 {
        match self {
            Self::Undefined => f64::NAN,
            Self::Null => 0.,
            Self::Seconds(v) => v,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub start: &'static [Tween],
    pub end: Option<&'static [Tween]>,
    pub duration: Duration,
    pub target: u8,
    pub front: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Registration,
    Capacity,
    Delay,
}
pub const CAPACITY: usize = 4;
#[derive(Clone, Copy, Debug)]
pub struct Batch {
    tweens: [Tween; CAPACITY],
    len: usize,
    pub duration: f64,
}
impl Batch {
    pub fn as_slice(&self) -> &[Tween] {
        &self.tweens[..self.len]
    }
}
/// JavaScript Math.max: preserve NaN and the signed-zero rule, instead of
/// Rust's NaN-ignoring max. Instance null metric fields coerce to0 at callers.
pub fn maximum(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0. && b == 0. {
        if a.is_sign_negative() && b.is_sign_negative() {
            -0.
        } else {
            0.
        }
    } else if a > b {
        a
    } else {
        b
    }
}
pub fn calculate(source: Option<&[Tween]>, delay: f64) -> Result<Batch, Error> {
    if !delay.is_finite() || delay < 0. {
        return Err(Error::Delay);
    }
    let source = source.unwrap_or(&[]);
    if source.len() > CAPACITY {
        return Err(Error::Capacity);
    }
    let empty = Tween {
        channel: crate::text_tween::Channel::Color,
        to: [None; 4],
        from: None,
        delay: 0.,
        duration: 0.,
        curve: crate::text_tween::Curve::Linear,
    };
    let mut out = Batch {
        tweens: [empty; CAPACITY],
        len: source.len(),
        duration: 0.,
    };
    for (to, &spec) in out.tweens.iter_mut().zip(source) {
        // Original order: duration+original delay, then the cell delay. Do not
        // reassociate it to duration+(original delay+cell delay).
        out.duration = maximum(out.duration, (spec.duration + spec.delay) + delay);
        *to = spec;
        to.delay = spec.delay + delay;
    }
    Ok(out)
}
mod recipes;
pub fn registration(r: Registration) -> Result<Recipe, Error> {
    let i = match r.spec().kind {
        Kind::Tween { profile, .. } if (4..=6).contains(&profile) => usize::from(profile - 4),
        Kind::GlobalTween(i) if i < 7 => 3 + usize::from(i),
        _ => return Err(Error::Registration),
    };
    Ok(recipes::RECIPES[i])
}

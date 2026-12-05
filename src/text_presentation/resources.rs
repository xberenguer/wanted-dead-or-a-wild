//! Actual original font resources and transform/fitting callbacks for a retained
//! text Actor. No guessed string widths, animation clocks or game payments.
pub mod matrix;
use super::{Actor, Event, Snapshot, fit, numbers::NumberText};
use crate::{
    body_player::ReadAt,
    countup::{self, NumberAction, NumberEvent, NumberPart, Pose},
    countup_assets::{self, DrawParams, DrawStats, Font, Player, formatting},
    win_sequence::{Digits, TextBinding},
};
use matrix::Affine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    State,
    Geometry,
    Resource,
    Fitting,
    Actor,
    UnsupportedProjection,
}
#[derive(Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    Geometry(Error),
    Font(countup_assets::Error<E>),
}
#[derive(Clone, Copy, Debug)]
pub struct Money<'a> {
    pub decimal_digits: u8,
    pub decimal_separator: Option<&'a str>,
    pub thousand_separator: Option<&'a str>,
}
impl<'a> Money<'a> {
    fn amount(self) -> formatting::Config<'static> {
        // Separators are installed at the call site to preserve their lifetime.
        formatting::Config {
            show_decimals: true,
            decimal_digits: self.decimal_digits,
            ..formatting::Config::default()
        }
    }
    fn config(self, part: NumberPart) -> formatting::Config<'a> {
        match part {
            NumberPart::Amount => formatting::Config {
                decimal_separator: self.decimal_separator,
                thousand_separator: self.thousand_separator,
                ..self.amount()
            },
            NumberPart::Multiplier => formatting::Config {
                prefix: Some("x"),
                ..formatting::Config::default()
            },
        }
    }
}
#[derive(Clone, Debug)]
struct Clones {
    step: countup::Step,
    style: countup::Style,
    amount: NumberText,
    multiplier: NumberText,
    amount_pose: Pose,
    multiplier_pose: Pose,
}
#[derive(Clone, Debug)]
pub struct Resources {
    font: Font,
    position: [f64; 3],
    numbers: [NumberText; 2],
    clones: Option<Clones>,
    measured: Option<fit::Bounds>,
    fitting: fit::Transform,
}
const RESET: fit::Transform = fit::Transform {
    scale: 1.,
    x: 0.,
    y: 0.,
};
fn pose(p: Pose) -> Affine {
    Affine::trs([p.x, p.y, p.z], [p.scale, p.scale, p.scale_z])
}
fn union(a: Option<fit::Bounds>, b: Option<fit::Bounds>) -> Option<fit::Bounds> {
    match (a, b) {
        (Some(a), Some(b)) => Some(fit::Bounds {
            min: core::array::from_fn(|i| a.min[i].min(b.min[i])),
            max: core::array::from_fn(|i| a.max[i].max(b.max[i])),
        }),
        (a, None) | (None, a) => a,
    }
}
fn set(
    n: &mut NumberText,
    part: NumberPart,
    value: f64,
    font: Font,
    money: Money<'_>,
) -> Result<(), Error> {
    n.apply(
        NumberEvent {
            part,
            action: NumberAction::Set,
            before: 0.,
            value,
            start: 0.,
            end: value,
            center_reset: true,
            suffix: None,
        },
        font,
        money.config(part),
    )
    .map_err(|_| Error::Resource)?;
    Ok(())
}
impl Resources {
    /// Position is the actual model-local gd.start placement, captured at Show
    /// admission. The model owner's world transform is supplied on each callback.
    pub fn new(binding: TextBinding, position: [f64; 3]) -> Result<Self, Error> {
        if position.iter().any(|v| !v.is_finite()) {
            return Err(Error::Geometry);
        }
        Ok(Self {
            font: match binding.digits {
                Digits::Digits => Font::Digits,
                Digits::Winline => Font::Winline,
            },
            position,
            numbers: [NumberText::new(), NumberText::new()],
            clones: None,
            measured: None,
            fitting: RESET,
        })
    }
    pub fn numbers(&self) -> &[NumberText; 2] {
        &self.numbers
    }
    pub fn fitting(&self) -> fit::Transform {
        self.fitting
    }
    pub fn measured(&self) -> Option<fit::Bounds> {
        self.measured
    }
    fn outer(&self, s: Snapshot, model: Affine) -> Affine {
        model.then(Affine::trs(
            self.position,
            [s.outer.scale[0], s.outer.scale[1], s.outer.scale[2]],
        ))
    }
    fn parent(&self, s: Snapshot, model: Affine) -> Affine {
        self.outer(s, model)
            .then(Affine::trs([s.countup.container_x, 0., 0.], [1.; 3]))
    }
    fn pos_container(&self, s: Snapshot, model: Affine) -> Affine {
        self.parent(s, model).then(Affine::trs(
            [self.fitting.x, self.fitting.y, 0.],
            [self.fitting.scale; 3],
        ))
    }
    fn number_matrix(&self, s: Snapshot, model: Affine, part: NumberPart) -> Affine {
        self.pos_container(s, model).then(pose(match part {
            NumberPart::Amount => s.countup.amount_pose,
            NumberPart::Multiplier => s.countup.multiplier_pose,
        }))
    }
    /// Full resource geometry, including invisible live and measurement numbers.
    /// Original getBounds does not discard a number merely because it is hidden.
    pub fn bounds(&self, s: Snapshot, model: Affine) -> Result<Option<fit::Bounds>, Error> {
        if s.removed {
            return Ok(None);
        }
        let a = self.number_matrix(s, model, NumberPart::Amount);
        let m = self.number_matrix(s, model, NumberPart::Multiplier);
        let mut b = union(
            self.numbers[0]
                .world_bounds(a.rows)
                .map_err(|_| Error::Geometry)?,
            self.numbers[1]
                .world_bounds(m.rows)
                .map_err(|_| Error::Geometry)?,
        );
        if let Some(c) = &self.clones {
            b = union(
                b,
                c.amount
                    .world_bounds(a.then(pose(c.amount_pose)).rows)
                    .map_err(|_| Error::Geometry)?,
            );
            b = union(
                b,
                c.multiplier
                    .world_bounds(m.then(pose(c.multiplier_pose)).rows)
                    .map_err(|_| Error::Geometry)?,
            );
        }
        Ok(b)
    }
    fn number_bounds(&self, s: Snapshot, model: Affine) -> Result<Option<countup::Bounds>, Error> {
        let scale = self.outer(s, model).signed_x_scale();
        if scale == 0. {
            // The authored first outer scale is exactly zero. No multiplier
            // future can capture targets before its Number has any glyphs.
            return if self.numbers[1].layout().is_none() {
                Ok(None)
            } else {
                Err(Error::Geometry)
            };
        }
        let width = |part, index: usize| -> Result<f64, Error> {
            Ok(self.numbers[index]
                .world_bounds(self.number_matrix(s, model, part).rows)
                .map_err(|_| Error::Geometry)?
                .map_or(0., |b| b.max[0] - b.min[0]))
        };
        Ok(Some(countup::Bounds {
            amount_width: width(NumberPart::Amount, 0)?,
            multiplier_width: width(NumberPart::Multiplier, 1)?,
            signed_parent_scale_x: scale,
        }))
    }
    fn fit_content(
        &mut self,
        s: Snapshot,
        model: Affine,
        content: fit::Bounds,
        allowed: Option<fit::Bounds>,
    ) -> Result<(), Error> {
        // Contained zero-scale planes require no inverse transform in source.
        if allowed.is_none_or(|a| a.contains(content)) {
            return Ok(());
        }
        let inverse = self.parent(s, model).inverse().ok_or(Error::Geometry)?;
        if let Some(t) = fit::fit(
            allowed,
            content,
            None,
            fit::WorldToLocal { rows: inverse.rows },
        )
        .map_err(|_| Error::Fitting)?
        {
            self.fitting = t;
        }
        Ok(())
    }
    /// Apply each callback synchronously before resuming Actor.next_update.
    /// `camera_bounds` supplies the real configured fit bounds for the content
    /// plane, including the original camera margin when applicable. None is
    /// source disableFitting/no-parent behavior, not an invented text width.
    pub fn apply(
        &mut self,
        actor: &mut Actor,
        event: Event,
        model: Affine,
        money: Money<'_>,
        mut camera_bounds: impl FnMut(fit::Bounds) -> Option<fit::Bounds>,
    ) -> Result<(), Error> {
        if !model.valid() {
            return Err(Error::Geometry);
        }
        let s = actor.snapshot();
        match event {
            Event::ResetFit(_) => self.fitting = RESET,
            Event::Number(e) => {
                self.numbers[usize::from(e.part == NumberPart::Multiplier)]
                    .apply(e, self.font, money.config(e.part))
                    .map_err(|_| Error::Resource)?;
                if let Some(b) = self.number_bounds(s, model)? {
                    actor.set_number_bounds(b).map_err(|_| Error::Actor)?;
                }
            }
            Event::ClonesCreated(m) => {
                if self.clones.is_some() {
                    return Err(Error::State);
                }
                let mut amount = NumberText::new();
                set(
                    &mut amount,
                    NumberPart::Amount,
                    if m.step.has_multipliers {
                        m.step.base_value.ok_or(Error::State)?
                    } else {
                        m.step.value
                    },
                    self.font,
                    money,
                )?;
                self.clones = Some(Clones {
                    step: m.step,
                    style: m.style,
                    amount,
                    multiplier: NumberText::new(),
                    amount_pose: m.clone_transform.amount,
                    multiplier_pose: m.clone_transform.multiplier,
                });
            }
            Event::AmountCloneReady => {
                let c = self.clones.as_mut().ok_or(Error::State)?;
                if c.step.has_multipliers {
                    let step = c.step;
                    let mut n = if step.multiplicative { 1. } else { 0. };
                    for v in &step.multipliers[..step.multiplier_count as usize] {
                        n = if step.multiplicative { n * v } else { n + v };
                    }
                    set(
                        &mut c.multiplier,
                        NumberPart::Multiplier,
                        n,
                        self.font,
                        money,
                    )?;
                } else {
                    c.amount_pose.x = 0.;
                    c.amount_pose.y = 0.;
                }
            }
            Event::MultiplierCloneReady => {
                let a = self.number_matrix(s, model, NumberPart::Amount);
                let m = self.number_matrix(s, model, NumberPart::Multiplier);
                let c = self.clones.as_mut().ok_or(Error::State)?;
                let ab = c
                    .amount
                    .world_bounds(a.then(pose(c.amount_pose)).rows)
                    .map_err(|_| Error::Geometry)?
                    .ok_or(Error::State)?;
                let mb = c
                    .multiplier
                    .world_bounds(m.then(pose(c.multiplier_pose)).rows)
                    .map_err(|_| Error::Geometry)?
                    .ok_or(Error::State)?;
                // Original getStepBounds multiplies the signed-parent-divided
                // targets back by that same axis scale before the clone tween.
                let scale = self.outer(s, model).signed_x_scale();
                if scale == 0. || !scale.is_finite() {
                    return Err(Error::Geometry);
                }
                let amount_x = (-0.5 * (mb.max[0] - mb.min[0]) / scale) * scale;
                let multiplier_x = (0.5 * (ab.max[0] - ab.min[0]) / scale) * scale;
                let c = self.clones.as_mut().ok_or(Error::State)?;
                c.amount_pose.x = amount_x;
                c.amount_pose.y = 0.;
                c.multiplier_pose.x = multiplier_x;
                c.multiplier_pose.y = 0.;
                if matches!(
                    c.style,
                    countup::Style::MultiplyAdd {
                        profile: countup::Profile::TrainNormal | countup::Profile::Authored,
                        ..
                    }
                ) {
                    c.multiplier_pose.x -= 0.02;
                    c.amount_pose.scale = 1.;
                    c.multiplier_pose.scale = 1.;
                }
            }
            Event::BeforeParent if self.measured.is_some() => {
                self.fitting = RESET;
                if let Some(b) = self.bounds(s, model)? {
                    self.fit_content(s, model, b, camera_bounds(b))?;
                }
            }
            Event::Measure(_) => {
                self.measured = Some(self.bounds(s, model)?.ok_or(Error::State)?);
                self.clones = None;
                let live = self.number_bounds(s, model)?.ok_or(Error::Geometry)?;
                actor.resolve_measurement(live).map_err(|_| Error::Actor)?;
            }
            Event::ProgramStarted(_) => {
                let b = self.measured.ok_or(Error::State)?;
                self.fit_content(s, model, b, camera_bounds(b))?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// Explicit affine camera/frame projection. Y is screen-down; depth increases
/// away from the camera. Actual game/native camera values belong to the caller.
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    pub screen: [[f64; 4]; 2],
    pub depth: [f64; 4],
    pub visible: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Draw<'a> {
    pub number: &'a NumberText,
    pub params: DrawParams,
    pub color: [f32; 4],
    pub depth: f64,
    pub part: NumberPart,
}
impl Resources {
    pub fn draws(
        &self,
        s: Snapshot,
        model: Affine,
        p: Projection,
    ) -> Result<[Option<Draw<'_>>; 2], Error> {
        let mut out = [None; 2];
        if s.removed || !p.visible {
            return Ok(out);
        }
        if !model.valid()
            || p.screen
                .iter()
                .flatten()
                .chain(p.depth.iter())
                .any(|v| !v.is_finite())
        {
            return Err(Error::Geometry);
        }
        for (i, part) in [NumberPart::Amount, NumberPart::Multiplier]
            .into_iter()
            .enumerate()
        {
            let n = &self.numbers[i];
            let pose = if i == 0 {
                s.countup.amount_pose
            } else {
                s.countup.multiplier_pose
            };
            if n.layout().is_none() || !pose.visible || s.outer.color[3] == 0. || pose.opacity == 0.
            {
                continue;
            }
            let m = self.number_matrix(s, model, part);
            let screen: [[f64; 4]; 2] = core::array::from_fn(|r| {
                core::array::from_fn(|c| {
                    p.screen[r][0] * m.rows[0][c]
                        + p.screen[r][1] * m.rows[1][c]
                        + p.screen[r][2] * m.rows[2][c]
                        + if c == 3 { p.screen[r][3] } else { 0. }
                })
            });
            if screen[0][1].abs() > 1e-12 || screen[1][0].abs() > 1e-12 {
                return Err(Error::UnsupportedProjection);
            }
            if screen[0][0] == 0. || screen[1][1] == 0. {
                continue;
            }
            let origin = m.point([0.; 3]);
            let depth = p.depth[0] * origin[0]
                + p.depth[1] * origin[1]
                + p.depth[2] * origin[2]
                + p.depth[3];
            if !depth.is_finite() || screen.iter().flatten().any(|v| !v.is_finite()) {
                return Err(Error::Geometry);
            }
            let mut color = s.outer.color.map(|v| v as f32);
            color[3] *= pose.opacity as f32;
            let params = DrawParams {
                center_x: screen[0][3] as f32,
                center_y: screen[1][3] as f32,
                pixels_per_world: 1.,
                scale_x: screen[0][0] as f32,
                scale_y: -screen[1][1] as f32,
                opacity: 255,
            };
            if [
                params.center_x,
                params.center_y,
                params.scale_x,
                params.scale_y,
            ]
            .iter()
            .any(|v| !v.is_finite())
            {
                return Err(Error::Geometry);
            }
            out[i] = Some(Draw {
                number: n,
                part,
                depth,
                color,
                params,
            });
        }
        if matches!((out[0],out[1]),(Some(a),Some(b))if a.depth<b.depth) {
            out.swap(0, 1)
        }
        Ok(out)
    }
    pub fn draw<R: ReadAt>(
        &self,
        s: Snapshot,
        model: Affine,
        p: Projection,
        player: &mut Player<R>,
        pixels: &mut [u16],
        width: usize,
        height: usize,
        scratch: &mut [u8],
        mut poll: impl FnMut(),
    ) -> Result<DrawStats, DrawError<R::Error>> {
        let draws = self.draws(s, model, p).map_err(DrawError::Geometry)?;
        let mut total = DrawStats::default();
        for d in draws.into_iter().flatten() {
            let stats = player
                .draw_with_color_and_poll(
                    d.number.text(),
                    d.number.layout().ok_or(DrawError::Geometry(Error::State))?,
                    d.params,
                    d.color,
                    pixels,
                    width,
                    height,
                    scratch,
                    &mut poll,
                )
                .map_err(DrawError::Font)?;
            total.decoded_rows += stats.decoded_rows;
            total.read_bytes += stats.read_bytes;
            total.blended_pixels += stats.blended_pixels;
        }
        Ok(total)
    }
}

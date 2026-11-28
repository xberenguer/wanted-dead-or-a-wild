//! Retained original NumberElement glyph state. Updates happen at numerical
//! callbacks, never in a draw call. Geometry comes from the actual font planes.
use super::fit::Bounds;
use crate::{
    countup::{NumberAction, NumberEvent},
    countup_assets::{Font, FormatError, Layout, Measure, formatting},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Formatting(formatting::Error),
    Resource(FormatError),
    Transform,
}

/// Allocation-free text owner. A source clear() cancels interpolation but keeps
/// these glyphs and their centering; Reset means a newly created NumberElement.
#[derive(Clone, Debug)]
pub struct NumberText {
    measure: Measure,
    text: [u8; 64],
    len: u8,
    layout: Option<Layout>,
}
impl Default for NumberText {
    fn default() -> Self {
        Self::new()
    }
}
impl NumberText {
    pub const fn new() -> Self {
        Self {
            measure: Measure::new(),
            text: [0; 64],
            len: 0,
            layout: None,
        }
    }
    pub fn text(&self) -> &str {
        // Only checked ASCII formatter output is copied into this buffer.
        core::str::from_utf8(&self.text[..self.len as usize]).unwrap()
    }
    pub fn layout(&self) -> Option<Layout> {
        self.layout
    }
    pub fn retained_width(&self) -> f64 {
        self.measure.last_width()
    }

    /// Config is supplied by the real money/registration context. It is not
    /// inferred from a currency symbol or from the number being drawn. The
    /// source suffix assignment is supplied in the numerical callback.
    /// Returns true exactly when source showText rebuilds the glyphs.
    pub fn apply(
        &mut self,
        e: NumberEvent,
        font: Font,
        mut config: formatting::Config<'_>,
    ) -> Result<bool, Error> {
        if e.action == NumberAction::Reset {
            *self = Self::new();
            return Ok(false);
        }
        config.suffix = e.suffix;
        let mut before = [0; 64];
        let mut after = [0; 64];
        let (formatted, reset) = match e.action {
            NumberAction::Set => (
                formatting::format_to(e.value, e.start, e.end, config, &mut after)
                    .map_err(Error::Formatting)?,
                e.center_reset,
            ),
            NumberAction::Update => {
                let u = formatting::update_to(
                    e.before,
                    e.value,
                    e.start,
                    e.end,
                    config,
                    e.center_reset,
                    &mut before,
                    &mut after,
                )
                .map_err(Error::Formatting)?;
                if !u.changed {
                    return Ok(false);
                }
                (u.formatted, u.center_reset)
            }
            NumberAction::Reset => return Ok(false),
        };
        // Validate the complete layout before mutating retained state.
        let mut measure = self.measure;
        let layout = measure
            .show(font, formatted.text, reset)
            .map_err(Error::Resource)?;
        self.text[..formatted.text.len()].copy_from_slice(formatted.text.as_bytes());
        self.len = formatted.text.len() as u8;
        self.layout = Some(layout);
        self.measure = measure;
        Ok(true)
    }

    /// Bounds of the actual untrimmed source font planes, transformed by the
    /// caller's complete local-to-world affine rows. Invisible measurement
    /// clones still have bounds. None means no glyphs have been created yet.
    /// The caller owns ancestor transforms, visibility and camera projection.
    pub fn world_bounds(&self, rows: [[f64; 4]; 3]) -> Result<Option<Bounds>, Error> {
        if rows.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Error::Transform);
        }
        let Some(l) = self.layout else {
            return Ok(None);
        };
        let mut bounds = Bounds {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        };
        for x in [l.bound_left, l.bound_right] {
            for y in [-0.5 * l.height, 0.5 * l.height] {
                for i in 0..3 {
                    let v = rows[i][0] * x + rows[i][1] * y + rows[i][3];
                    if !v.is_finite() {
                        return Err(Error::Transform);
                    }
                    bounds.min[i] = bounds.min[i].min(v);
                    bounds.max[i] = bounds.max[i].max(v);
                }
            }
        }
        Ok(Some(bounds))
    }
}

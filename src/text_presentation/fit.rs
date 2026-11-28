//! Literal CountupController.fitToBounds box arithmetic. Camera bounds and the
//! parent's world-to-local transform are explicit inputs, never guessed here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}
impl Bounds {
    fn valid(self) -> bool {
        (0..3).all(|i| {
            self.min[i].is_finite() && self.max[i].is_finite() && self.min[i] <= self.max[i]
        })
    }
    fn contains(self, b: Self) -> bool {
        (0..3).all(|i| self.min[i] <= b.min[i] && self.max[i] >= b.max[i])
    }
    fn center(self) -> [f64; 3] {
        core::array::from_fn(|i| 0.5 * (self.min[i] + self.max[i]))
    }
}
/// Affine rows mapping a world-space point to the actual parent's local space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldToLocal {
    pub rows: [[f64; 4]; 3],
}
impl WorldToLocal {
    pub const IDENTITY: Self = Self {
        rows: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]],
    };
    fn point(self, p: [f64; 3]) -> [f64; 3] {
        core::array::from_fn(|i| {
            self.rows[i][0] * p[0]
                + self.rows[i][1] * p[1]
                + self.rows[i][2] * p[2]
                + self.rows[i][3]
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Bounds,
    Transform,
}
/// None preserves the existing position-container transform: source returns
/// without resetting it when no fitting bounds exist or content already fits.
pub fn fit(
    allowed: Option<Bounds>,
    content: Bounds,
    added: Option<Bounds>,
    parent: WorldToLocal,
) -> Result<Option<Transform>, Error> {
    let Some(allowed) = allowed else {
        return Ok(None);
    };
    if !allowed.valid()
        || !content.valid()
        || added.is_some_and(|b| !b.valid())
        || allowed.max[0] <= allowed.min[0]
        || allowed.max[1] <= allowed.min[1]
        || content.max[0] <= content.min[0]
        || content.max[1] <= content.min[1]
    {
        return Err(Error::Bounds);
    }
    if parent.rows.iter().flatten().any(|x| !x.is_finite()) {
        return Err(Error::Transform);
    }
    let mut b = content;
    if let Some(a) = added {
        for i in 0..3 {
            b.min[i] = b.min[i].min(a.min[i]);
            b.max[i] = b.max[i].max(a.max[i]);
        }
    }
    if allowed.contains(b) {
        return Ok(None);
    }
    let center = allowed.center();
    for i in 0..2 {
        let size = b.max[i] - b.min[i];
        if allowed.max[i] - allowed.min[i] < size {
            b.min[i] = center[i] - 0.5 * size;
            b.max[i] = center[i] + 0.5 * size;
        }
    }
    let dx = (allowed.min[0] - b.min[0]).max(0.) + (allowed.max[0] - b.max[0]).min(0.);
    let dy = (allowed.max[1] - b.max[1]).min(0.) + (allowed.min[1] - b.min[1]).max(0.);
    b.min[0] += dx;
    b.max[0] += dx;
    b.min[1] += dy;
    b.max[1] += dy;
    let (target, scale) = if allowed.contains(b) {
        (b, 1.)
    } else {
        let intersection = Bounds {
            min: core::array::from_fn(|i| b.min[i].max(allowed.min[i])),
            max: core::array::from_fn(|i| b.max[i].min(allowed.max[i])),
        };
        let scale = ((intersection.max[0] - intersection.min[0]) / (b.max[0] - b.min[0]))
            .min((intersection.max[1] - intersection.min[1]) / (b.max[1] - b.min[1]));
        (intersection, scale)
    };
    let p = parent.point(target.center());
    if !scale.is_finite() || p.iter().any(|v| !v.is_finite()) {
        return Err(Error::Transform);
    }
    Ok(Some(Transform {
        scale,
        x: p[0],
        y: p[1],
    }))
}

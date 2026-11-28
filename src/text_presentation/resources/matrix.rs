//! Affine model/number transforms. Camera projection is supplied separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub rows: [[f64; 4]; 3],
}
impl Affine {
    pub const IDENTITY: Self = Self {
        rows: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]],
    };
    pub fn valid(self) -> bool {
        self.rows.iter().flatten().all(|v| v.is_finite())
    }
    pub fn trs(position: [f64; 3], scale: [f64; 3]) -> Self {
        Self {
            rows: [
                [scale[0], 0., 0., position[0]],
                [0., scale[1], 0., position[1]],
                [0., 0., scale[2], position[2]],
            ],
        }
    }
    pub fn then(self, child: Self) -> Self {
        Self {
            rows: core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    self.rows[i][0] * child.rows[0][j]
                        + self.rows[i][1] * child.rows[1][j]
                        + self.rows[i][2] * child.rows[2][j]
                        + if j == 3 { self.rows[i][3] } else { 0. }
                })
            }),
        }
    }
    pub fn point(self, p: [f64; 3]) -> [f64; 3] {
        core::array::from_fn(|i| {
            self.rows[i][0] * p[0]
                + self.rows[i][1] * p[1]
                + self.rows[i][2] * p[2]
                + self.rows[i][3]
        })
    }
    pub fn determinant(self) -> f64 {
        let m = self.rows;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            + m[0][1] * (m[1][2] * m[2][0] - m[1][0] * m[2][2])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }
    /// Matches original getAbsPos axis length and determinant sign.
    pub fn signed_x_scale(self) -> f64 {
        let v = libm::sqrt(
            self.rows[0][0] * self.rows[0][0]
                + self.rows[1][0] * self.rows[1][0]
                + self.rows[2][0] * self.rows[2][0],
        );
        if self.determinant() < 0. {
            -v
        } else {
            v
        }
    }
    pub fn inverse(self) -> Option<Self> {
        let m = self.rows;
        let d = self.determinant();
        if d == 0. || !d.is_finite() {
            return None;
        }
        let mut r = Self {
            rows: [
                [
                    (m[1][1] * m[2][2] - m[1][2] * m[2][1]) / d,
                    (m[0][2] * m[2][1] - m[0][1] * m[2][2]) / d,
                    (m[0][1] * m[1][2] - m[0][2] * m[1][1]) / d,
                    0.,
                ],
                [
                    (m[1][2] * m[2][0] - m[1][0] * m[2][2]) / d,
                    (m[0][0] * m[2][2] - m[0][2] * m[2][0]) / d,
                    (m[0][2] * m[1][0] - m[0][0] * m[1][2]) / d,
                    0.,
                ],
                [
                    (m[1][0] * m[2][1] - m[1][1] * m[2][0]) / d,
                    (m[0][1] * m[2][0] - m[0][0] * m[2][1]) / d,
                    (m[0][0] * m[1][1] - m[0][1] * m[1][0]) / d,
                    0.,
                ],
            ],
        };
        for row in &mut r.rows {
            row[3] = -(row[0] * m[0][3] + row[1] * m[1][3] + row[2] * m[2][3]);
        }
        r.valid().then_some(r)
    }
}

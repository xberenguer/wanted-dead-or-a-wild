//! Literal ReelGridConf.getCellDelays for the no-pattern branch used by every
//! captured Wanted symbol animation. Visual RNG samples are caller supplied;
//! this module never consumes outcome randomness or advances a game clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Mask,
    Config,
    Random,
    Unsupported,
}
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub base: f64,
    pub rows: f64,
    pub columns: f64,
    pub random: f64,
}
impl Timing {
    pub fn registration(r: crate::renderer_admission::Registration) -> Result<Self, Error> {
        use crate::renderer_admission::Kind;
        if !matches!(
            r.spec().kind,
            Kind::Animation { .. } | Kind::Tween { .. } | Kind::GlobalTween(_)
        ) {
            return Err(Error::Unsupported);
        }
        Ok(Self {
            base: 0.,
            rows: 0.,
            columns: r.spec().column_delay,
            random: 0.,
        })
    }
    /// Counts include the selected cell's occupied row/column. They are counts of
    /// distinct masked coordinates, not absolute coordinates or zero-based ranks.
    /// One visual sample is requested per selected cell even when random==0.
    pub fn delays(
        self,
        mask: u32,
        mut sample: impl FnMut() -> f64,
    ) -> Result<[Option<f64>; 25], Error> {
        if mask & !((1 << 25) - 1) != 0 {
            return Err(Error::Mask);
        }
        if [self.base, self.rows, self.columns, self.random]
            .iter()
            .any(|v| !v.is_finite() || *v < 0.)
        {
            return Err(Error::Config);
        }
        let mut row_bits = 0u8;
        let mut col_bits = 0u8;
        for i in 0..25 {
            if mask & (1 << i) != 0 {
                row_bits |= 1 << (i / 5);
                col_bits |= 1 << (i % 5)
            }
        }
        let mut result = [None; 25];
        for (i, out) in result.iter_mut().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            let value = sample();
            if !value.is_finite() || !(0. ..1.).contains(&value) {
                return Err(Error::Random);
            }
            let rows = (row_bits & ((1 << ((i / 5) + 1)) - 1)).count_ones();
            let columns = (col_bits & ((1 << ((i % 5) + 1)) - 1)).count_ones();
            *out = Some(
                self.base
                    + value * self.random
                    + self.rows * f64::from(rows)
                    + self.columns * f64::from(columns),
            );
        }
        Ok(result)
    }
}

//! Ordinary presentation inputs from the simulator's paid line evaluation.
//!
//! The local evaluator supplies line order and multiplier-column order; those
//! are explicit native policies, not recovered original server events. This
//! adapter never pays, regenerates outcomes, distributes a cap, or assigns
//! pooled object IDs. Grouping is the separately verified original `Pc` path.
use crate::{
    game::{BETS, Game, LINES, Mode, Phase, WILD, evaluate},
    win_groups::{self, Groups, Multipliers, Win},
};

const EMPTY: Win = Win {
    symbol: 0,
    mask: 0,
    count: 0,
    amount: 0,
    base_amount: None,
    multipliers: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotAward,
    UnsupportedMode,
    CappedAward,
    InvalidEvaluation,
    GroupIndex,
    AmountRange,
    Group(win_groups::Error),
}

/// Owned immutable semantic wins. Local line and multiplier-column order are
/// explicit simulator policies; original server event order remains unknown.
/// Credits and pooled object identities are owned by separate native systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Awards {
    raw: [Win; win_groups::MAX_WINS],
    len: usize,
    total_cents: u64,
    stake_cents: u32,
}
impl Awards {
    pub fn from_game(game: &Game) -> Result<Self, Error> {
        if game.phase != Phase::Award {
            return Err(Error::NotAward);
        }
        if !matches!(game.mode, Mode::Base | Mode::Train) {
            return Err(Error::UnsupportedMode);
        }
        if game.max_win || game.last_win != game.result.total {
            // The source max-win path needs its own event contract. Never
            // invent a per-line cap distribution for an ordinary countup.
            return Err(Error::CappedAward);
        }
        let bet = *BETS.get(game.bet_index).ok_or(Error::InvalidEvaluation)?;
        if game.result.count > win_groups::MAX_WINS || bet % 10 != 0 {
            return Err(Error::InvalidEvaluation);
        }
        // Match the evaluator's actual VS expansion, including rows outside the
        // landed VS face. This is a semantic grid view, never a replacement for
        // the retained pooled object identities in native::Award.bindings.
        if game.vs_reels & !0x1f != 0
            || game
                .mults
                .iter()
                .try_fold(0u16, |a, &b| a.checked_add(b))
                .is_none()
        {
            return Err(Error::InvalidEvaluation);
        }
        let mut evaluated = game.grid;
        for column in 0..5 {
            if game.vs_reels & (1 << column) != 0 {
                for row in &mut evaluated {
                    row[column] = WILD;
                }
            }
        }
        if evaluate(&evaluated, &game.mults, bet, 1) != game.result {
            return Err(Error::InvalidEvaluation);
        }
        let mut out = Self {
            raw: [EMPTY; win_groups::MAX_WINS],
            len: 0,
            total_cents: 0,
            stake_cents: bet,
        };
        let mut mask = 0;
        let mut previous_line = None;
        for line in &game.result.lines[..game.result.count] {
            let index = usize::from(line.line);
            let count = usize::from(line.len);
            if index >= LINES.len()
                || !(3..=5).contains(&count)
                || line.symbol > 10
                || line.value == 0
                || previous_line.is_some_and(|previous| previous >= index)
            {
                return Err(Error::InvalidEvaluation);
            }
            previous_line = Some(index);
            let mut multipliers = Multipliers {
                values: [0; 5],
                len: 0,
            };
            let mut sum = 0u32;
            for &value in &game.mults[..count] {
                if value != 0 {
                    multipliers.values[usize::from(multipliers.len)] = value;
                    multipliers.len += 1;
                    sum += u32::from(value);
                }
            }
            let base = line.base_value;
            if sum.max(1) != u32::from(line.multiplier)
                || base.checked_mul(u64::from(sum.max(1))) != Some(line.value)
            {
                return Err(Error::InvalidEvaluation);
            }
            let line_mask = LINES[index][..count]
                .iter()
                .enumerate()
                .fold(0, |mask, (column, &row)| mask | (1 << (row * 5 + column)));
            out.raw[out.len] = Win {
                symbol: line.symbol,
                mask: line_mask,
                count: line.len,
                amount: i64::try_from(line.value).map_err(|_| Error::AmountRange)?,
                base_amount: if multipliers.len == 0 {
                    None
                } else {
                    Some(i64::try_from(base).map_err(|_| Error::AmountRange)?)
                },
                multipliers: (multipliers.len != 0).then_some(multipliers),
            };
            out.len += 1;
            mask |= line_mask;
            out.total_cents = out
                .total_cents
                .checked_add(line.value)
                .ok_or(Error::AmountRange)?;
        }
        if out.total_cents != game.result.total || mask != game.result.mask {
            return Err(Error::InvalidEvaluation);
        }
        Ok(out)
    }
    pub fn raw(&self) -> &[Win] {
        &self.raw[..self.len]
    }
    pub fn grouped(&self) -> Result<Groups<'_>, Error> {
        win_groups::group(self.raw()).map_err(Error::Group)
    }
    pub fn total_cents(&self) -> u64 {
        self.total_cents
    }
    pub fn stake_cents(&self) -> u32 {
        self.stake_cents
    }
    /// Owned source-Pc group, retaining the first member's symbol/multiplier
    /// metadata and the original union/minimum-count/summed monetary fields.
    pub fn grouped_win(&self, index: usize) -> Result<Win, Error> {
        let groups = self.grouped()?;
        let g = groups.as_slice().get(index).ok_or(Error::GroupIndex)?;
        let first = *groups.first(g).ok_or(Error::GroupIndex)?;
        Ok(Win {
            mask: g.mask,
            count: g.count,
            amount: g.amount,
            base_amount: g.base_amount,
            ..first
        })
    }
    /// Source currency-unit input for the retained text owner. This conversion
    /// never generates a summary, settles money or waits for animation time.
    pub fn text_input(&self, index: usize) -> Result<crate::text_presentation::Input, Error> {
        let win = self.grouped_win(index)?;
        Ok(crate::text_presentation::Input {
            amount: currency_amount(u64::try_from(win.amount).map_err(|_| Error::AmountRange)?)?,
            base_amount: win
                .base_amount
                .map(|v| currency_amount(u64::try_from(v).map_err(|_| Error::AmountRange)?))
                .transpose()?,
            multipliers: win
                .multipliers
                .map(|m| crate::text_presentation::Multipliers {
                    values: m.values.map(f64::from),
                    len: m.len,
                }),
        })
    }
}

/// Original ordinary text converts nonnegative signed64 cents by decimal
/// quotient/remainder100, then parseFloat, rather than an integer-first f64
/// division. Retain that rounding boundary for the original countup backend.
pub fn currency_amount(cents: u64) -> Result<f64, Error> {
    if cents > i64::MAX as u64 {
        return Err(Error::AmountRange);
    }
    let mut bytes = [b'0'; 24];
    let mut at = bytes.len() - 3;
    bytes[at] = b'.';
    bytes[at + 1] = b'0' + (cents % 100 / 10) as u8;
    bytes[at + 2] = b'0' + (cents % 10) as u8;
    let mut quotient = cents / 100;
    loop {
        at -= 1;
        bytes[at] = b'0' + (quotient % 10) as u8;
        quotient /= 10;
        if quotient == 0 {
            break;
        }
    }
    core::str::from_utf8(&bytes[at..])
        .map_err(|_| Error::AmountRange)?
        .parse()
        .map_err(|_| Error::AmountRange)
}

//! Original ordinary sequencing bound to one actual native Award snapshot.
//! The backend must resolve actual selected actor/timer futures. This module
//! never substitutes durations, advances Game or pays a captured win again.
use crate::{
    reel_vs::native::Award,
    text_presentation::Input,
    win_events::{self, Awards},
    win_sequence::{self as sequence, Command, Context, Selection, Sequence, Token},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Input,
    Events(win_events::Error),
    Sequence(sequence::Error),
    Parent(crate::show_win::Error),
}
impl From<win_events::Error> for Error {
    fn from(e: win_events::Error) -> Self {
        Self::Events(e)
    }
}
impl From<sequence::Error> for Error {
    fn from(e: sequence::Error) -> Self {
        Self::Sequence(e)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Win {
    pub symbol: Option<u8>,
    pub mask: u32,
    pub count: u8,
    pub cents: u64,
    pub factor: f64,
    pub text: Input,
}
const EMPTY: Win = Win {
    symbol: None,
    mask: 0,
    count: 0,
    cents: 0,
    factor: 0.,
    text: Input {
        amount: 0.,
        base_amount: None,
        multipliers: None,
    },
};
impl Win {
    /// Actual source-style lookup key for this captured native win. Position
    /// and payline IDs are explicit event metadata supplied by the caller:
    /// neither a drawing midpoint nor an invented server line ID is substituted.
    /// Base amount and factor are deliberately absent from original rl.id.
    pub fn presentation_key<const B: usize>(
        &self,
        position: Option<[&str; 2]>,
        payline_ids: Option<&[u16]>,
    ) -> Result<crate::win_key::Key<B>, crate::win_key::Error> {
        let mut values = [0u16; 5];
        let len = if let Some(m) = self.text.multipliers {
            if usize::from(m.len) > values.len() {
                return Err(crate::win_key::Error::Input);
            }
            for (out, &value) in values.iter_mut().zip(&m.values[..usize::from(m.len)]) {
                let integer = value as u16;
                if f64::from(integer) != value {
                    return Err(crate::win_key::Error::Input);
                }
                *out = integer;
            }
            Some(usize::from(m.len))
        } else {
            None
        };
        crate::win_key::Key::native(
            self.symbol,
            self.mask,
            self.count,
            self.cents,
            len.map(|len| &values[..len]),
            position,
            payline_ids,
        )
    }
}
/// Original ordinary summarizeWins(center=true): all-grid mask, null symbol
/// and multipliers, literal zero base amount, summed counts/cents and the sum
/// of already computed per-win factors. Overflow is outside the native domain.
pub fn summarize(wins: &[Win]) -> Result<Win, Error> {
    if wins.len() > Sequence::MAX_WINS {
        return Err(Error::Input);
    }
    let mut summary = Win {
        mask: (1 << 25) - 1,
        ..EMPTY
    };
    summary.text.base_amount = Some(0.);
    for win in wins {
        if !win.factor.is_finite() || win.factor < 0. {
            return Err(Error::Input);
        }
        summary.count = summary.count.checked_add(win.count).ok_or(Error::Input)?;
        summary.cents = summary.cents.checked_add(win.cents).ok_or(Error::Input)?;
        summary.factor += win.factor;
    }
    if !summary.factor.is_finite() {
        return Err(Error::Input);
    }
    summary.text.amount = win_events::currency_amount(summary.cents)?;
    Ok(summary)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub command: Command,
    /// Some only for Show. Summary is the original full-grid/null-symbol
    /// object, not one of the paying lines or their winning-mask midpoint.
    pub win: Option<Win>,
}
/// One real selected Show command, its frozen win and renderer parent future.
/// Several Shows can coexist during summarized phases; none borrows Game or
/// another Show. The selected actors still supply every actual start/end gate.
pub struct Show<const N: usize, A = crate::show_win::Actor> {
    token: Token,
    win: Win,
    pub parent: crate::show_win::Invocation<N, A>,
    resolved: bool,
}
impl Step {
    pub fn show<const N: usize>(
        self,
        invocation_id: u64,
        stick: bool,
        registrations: &[crate::show_win::Actor],
    ) -> Result<Show<N>, Error> {
        let (token, win, phase, summary) = self.show_parts()?;
        Ok(Show {
            token,
            win,
            resolved: false,
            parent: crate::show_win::Invocation::new(
                invocation_id,
                phase,
                summary.into(),
                false,
                stick,
                registrations,
            )
            .map_err(Error::Parent)?,
        })
    }
    pub(crate) fn show_streamed<const N: usize, A: Copy + Default>(
        self,
        invocation_id: u64,
        stick: bool,
        registrations: usize,
    ) -> Result<Show<N, A>, Error> {
        let (token, win, phase, summary) = self.show_parts()?;
        Ok(Show {
            token,
            win,
            resolved: false,
            parent: crate::show_win::Invocation::streamed(
                invocation_id,
                phase,
                summary.into(),
                false,
                stick,
                registrations,
            )
            .map_err(Error::Parent)?,
        })
    }
    fn show_parts(
        self,
    ) -> Result<
        (
            Token,
            Win,
            crate::show_win::Phase,
            sequence::SummaryBehavior,
        ),
        Error,
    > {
        let Command::Show {
            token,
            phase,
            summary,
            wait_for_end_effects,
            ..
        } = self.command
        else {
            return Err(Error::Input);
        };
        let phase = crate::show_win::Phase::ordinary(phase).ok_or(Error::Input)?;
        if wait_for_end_effects != (phase == crate::show_win::Phase::Idle) {
            return Err(Error::Input);
        }
        Ok((token, self.win.ok_or(Error::Input)?, phase, summary))
    }
}
impl<const N: usize, A: Copy + Default> Show<N, A> {
    pub fn win(&self) -> Win {
        self.win
    }
    /// Only the source start arguments for grid phases are cloned/rewritten.
    /// Hide/show masks, publication area and the captured financial win remain
    /// the original object, including count, amount, factor and multipliers.
    pub fn start_win(&self) -> Win {
        let mut win = self.win;
        if self.parent.phase().whole_grid() {
            win.mask = (1 << 25) - 1;
            win.symbol = None;
        }
        win
    }
    /// Invoke at Event::Complete, after the real caller subscription fires.
    /// Signal alone, a wall age, a discarded round or an unrelated callback
    /// cannot resolve this sequencer token. Visual tails are deliberately kept.
    pub fn resolve(&mut self, run: &mut Run) -> Result<(), Error> {
        if self.resolved || !self.parent.completed() {
            return Err(Error::Input);
        }
        run.resolve(self.token)?;
        self.resolved = true;
        Ok(())
    }
}
pub struct Run {
    award: Award,
    sequence: Sequence,
    summary: Win,
    wins: [Win; Sequence::MAX_WINS],
    len: usize,
}
impl Run {
    /// `run_id` is a unique presentation callback generation supplied by the
    /// caller, separate from Award.token's actual u64 native reveal identity.
    /// Handler flags are captured here; later renderer filters remain separate
    /// scene inputs, as in the original client. No u64 identity is truncated.
    pub fn ordinary(run_id: u32, award: Award, mut context: Context) -> Result<Self, Error> {
        let wins = award.wins?;
        let mode = match award.mode {
            crate::game::Mode::Base => sequence::Mode::Base,
            crate::game::Mode::Train => sequence::Mode::Train,
            _ => return Err(Error::Input),
        };
        if context.mode != mode || award.total != wins.total_cents() {
            return Err(Error::Input);
        }
        let groups = wins.grouped()?;
        context.any_win_multipliers = groups.any_win_multipliers();
        let len = groups.as_slice().len();
        let mut selected = [EMPTY; Sequence::MAX_WINS];
        for (i, slot) in selected[..len].iter_mut().enumerate() {
            *slot = Self::group(&wins, i)?;
        }
        let summary = summarize(&selected[..len])?;
        if summary.cents != award.total {
            return Err(Error::Input);
        }
        let sequence = Sequence::ordinary(run_id, context, len)?;
        Ok(Self {
            award,
            sequence,
            summary,
            wins: selected,
            len,
        })
    }
    fn group(wins: &Awards, index: usize) -> Result<Win, Error> {
        let g = wins.grouped_win(index)?;
        let cents = u64::try_from(g.amount).map_err(|_| Error::Input)?;
        let text = wins.text_input(index)?;
        let stake = win_events::currency_amount(u64::from(wins.stake_cents()))?;
        if stake <= 0. {
            return Err(Error::Input);
        }
        Ok(Win {
            symbol: Some(g.symbol),
            mask: g.mask,
            count: g.count,
            cents,
            factor: text.amount / stake,
            text,
        })
    }
    pub fn award(&self) -> &Award {
        &self.award
    }
    pub fn summary(&self) -> Win {
        self.summary
    }
    pub fn execution(&self) -> sequence::Execution {
        self.sequence.execution()
    }
    pub fn finished(&self) -> bool {
        self.sequence.finished()
    }
    pub fn cancelled(&self) -> bool {
        self.sequence.cancelled()
    }
    pub fn resolve(&mut self, token: Token) -> Result<(), Error> {
        Ok(self.sequence.resolve(token)?)
    }
    pub fn reveal_started(&mut self, active_idle_or_special: bool, super_turbo_now: bool) {
        self.sequence
            .reveal_started(active_idle_or_special, super_turbo_now)
    }
    /// Drain after every real callback, before resuming that same traversal.
    /// This cannot finish a timer or join a missing visual actor on its own.
    pub fn next_step(&mut self) -> Result<Option<Step>, Error> {
        let Some(command) = self.sequence.next_command() else {
            return Ok(None);
        };
        let win = if let Command::Show { selection, .. } = command {
            Some(match selection {
                Selection::Win(i) => *self
                    .wins
                    .get(usize::from(i))
                    .filter(|_| usize::from(i) < self.len)
                    .ok_or(Error::Input)?,
                Selection::Summary => self.summary,
            })
        } else {
            None
        };
        Ok(Some(Step { command, win }))
    }
}

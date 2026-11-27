//! Wanted's client-side `Pc` grid-win grouping (official 1.75.1, byte1151783).
//! Merge by symbol and the source multiplier-string key, union masks, sum the
//! signed64-bit amounts, and keep the first event's other metadata. This is a
//! presentation transform, never a second payout or an outcome generator.
//!
//! Inputs are decoded semantic fields: masks are row-major25-bit masks and
//! multipliers are the game's integer values. Server ordering/weights and the
//! native outcome-to-event adapter are separate, still unverified contracts.
pub const MAX_WINS: usize = 15;
const GRID_MASK: u32 = (1 << 25) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Multipliers {
    pub values: [u16; 5],
    pub len: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Win {
    /// A unique native ID for a source symbol; equality alone is significant.
    pub symbol: u8,
    pub mask: u32,
    pub count: u8,
    pub amount: i64,
    pub base_amount: Option<i64>,
    /// None represents null/absent; Some(len0) is a present empty JS array.
    pub multipliers: Option<Multipliers>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub first_index: u8,
    pub mask: u32,
    pub count: u8,
    pub amount: i64,
    pub base_amount: Option<i64>,
}
impl Group {
    const EMPTY: Self = Self {
        first_index: 0,
        mask: 0,
        count: 0,
        amount: 0,
        base_amount: None,
    };
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Mask,
    Multipliers,
    /// Source parsing would fail when the first group member has a base amount
    /// but a later member of that same key does not. No state is mutated here.
    MissingBaseAmount,
}
pub struct Groups<'a> {
    source: &'a [Win],
    groups: [Group; MAX_WINS],
    len: usize,
}
impl Groups<'_> {
    pub fn as_slice(&self) -> &[Group] {
        &self.groups[..self.len]
    }
    pub fn first(&self, group: &Group) -> Option<&Win> {
        self.source.get(usize::from(group.first_index))
    }
    /// Matches the grouped events' JS array truthiness, including empty arrays.
    pub fn any_win_multipliers(&self) -> bool {
        self.as_slice().iter().any(|g| {
            self.source[usize::from(g.first_index)]
                .multipliers
                .is_some()
        })
    }
}
fn null_key(m: Option<Multipliers>) -> bool {
    m.is_none_or(|m| m.len == 1 && m.values[0] == 0)
}
fn same_key(a: &Win, b: &Win) -> bool {
    if a.symbol != b.symbol {
        return false;
    }
    // The literal source spells absent arrays as "0", colliding with [0].
    // Empty arrays spell "" and remain distinct; reversing numeric joins is
    // injective for the supported nonnegative integer lists otherwise.
    if null_key(a.multipliers) && null_key(b.multipliers) {
        return true;
    }
    match (a.multipliers, b.multipliers) {
        (Some(a), Some(b)) => {
            a.len == b.len && a.values[..usize::from(a.len)] == b.values[..usize::from(b.len)]
        }
        _ => false,
    }
}
pub fn group(wins: &[Win]) -> Result<Groups<'_>, Error> {
    if wins.len() > MAX_WINS {
        return Err(Error::Capacity);
    }
    for win in wins {
        if win.mask & !GRID_MASK != 0 {
            return Err(Error::Mask);
        }
        if win
            .multipliers
            .is_some_and(|m| usize::from(m.len) > m.values.len())
        {
            return Err(Error::Multipliers);
        }
    }
    let mut out = Groups {
        source: wins,
        groups: [Group::EMPTY; MAX_WINS],
        len: 0,
    };
    for (index, win) in wins.iter().enumerate() {
        let existing = out.groups[..out.len]
            .iter()
            .position(|g| same_key(&wins[usize::from(g.first_index)], win));
        if let Some(index) = existing {
            let group = &mut out.groups[index];
            group.mask |= win.mask;
            group.amount = group.amount.wrapping_add(win.amount);
            if let Some(base) = group.base_amount.as_mut() {
                *base = base.wrapping_add(win.base_amount.ok_or(Error::MissingBaseAmount)?);
            }
            group.count = group.count.min(win.count);
        } else {
            out.groups[out.len] = Group {
                first_index: index as u8,
                mask: win.mask,
                count: win.count,
                amount: win.amount,
                base_amount: win.base_amount,
            };
            out.len += 1;
        }
    }
    Ok(out)
}

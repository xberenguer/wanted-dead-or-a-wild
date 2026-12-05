//! Literal Wanted renderer phase lists and admission predicates for the native
//! 17-name symbol projection. Catalog flags, retained object identities and
//! live scene inputs are supplied explicitly; no server IDs/metadata are guessed.
use crate::{
    win_presentation::LineVariant,
    win_sequence::{SummaryBehavior, TextVariant},
};
mod generated;
const ALL: u32 = (1 << 25) - 1;
const SYMBOLS: u32 = (1 << 17) - 1;
const LISTS: usize = 11;
pub const CAPACITY: usize = 80;
const CAP: usize = CAPACITY;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Catalog,
    Mask,
    Capacity,
    Registration,
    Binding,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Catalog {
    pub wild: u32,
    pub scatter: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Registration(u8);
impl Registration {
    pub fn index(self) -> u8 {
        self.0
    }
    pub fn from_index(i: u8) -> Result<Self, Error> {
        if i < 147 {
            Ok(Self(i))
        } else {
            Err(Error::Registration)
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Animation { symbol: u8, profile: u8 },
    Tween { symbol: u8, profile: u8 },
    GlobalTween(u8),
    Text(TextVariant),
    Line(LineVariant),
    Action(u8),
}
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub kind: Kind,
    rules: (u16, u16),
    action_first: bool,
    pub completion_override: Option<f64>,
    pub column_delay: f64,
}
impl Registration {
    pub fn spec(self) -> &'static Spec {
        &generated::SPECS[self.0 as usize]
    }
}
#[derive(Clone, Copy, Debug)]
enum Rule {
    Symbols {
        include: u32,
        exclude: u32,
        has_include: bool,
    },
    Sticky(bool),
    State {
        include: u8,
        exclude: u8,
        has_include: bool,
    },
    Settings {
        mask: u8,
        value: u8,
    },
    Reveal {
        include: u8,
        exclude: u8,
        has_include: bool,
    },
    Large(bool),
    TotalFactor {
        min: f64,
        max: f64,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    FullColor,
    HalfColor,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Attention,
    Drop,
    GridInit,
    Init,
    Wins,
    Exit,
    GridExit,
    IdleGridInit,
    IdleInit,
    Idle,
    IdleExit,
    IdleGridExit,
    Special(Special),
    Lock,
}
impl Phase {
    /// Only renderer Show phases; timer-only orchestration phases have no list.
    pub const fn ordinary(phase: crate::win_sequence::Phase) -> Option<Self> {
        use crate::win_sequence::Phase as P;
        Some(match phase {
            P::GridInit => Self::GridInit,
            P::Init => Self::Init,
            P::Wins => Self::Wins,
            P::Exit => Self::Exit,
            P::GridExit => Self::GridExit,
            P::IdleGridInit => Self::IdleGridInit,
            P::IdleInit => Self::IdleInit,
            P::Idle => Self::Idle,
            P::TrainMinimum | P::IdleGap => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Other,
    Idle,
    TrainResult,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reveal {
    Other,
    Multiplier,
    FullDuel,
    BonusFeatureWon,
}
#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub turbo: bool,
    pub autoplay: bool,
    pub super_turbo: bool,
    pub state: State,
    pub reveal: Reveal,
    pub large_win: bool,
    pub total_factor: f64,
    pub tier_offset: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub symbol: u8,
    pub object: u16,
}
/// All grids are row-major5x5. Object values are the caller's actual retained
/// identity keys, not freshly generated per-cell or per-frame identities.
/// Optional result presence is the event/result grid passed as filter argument
/// `result`, not the separate pass-through result. Zero-valued entries count
/// as present, matching JavaScript's non-null checks.
pub struct Grids<'a> {
    pub visible: &'a [Option<Cell>; 25],
    pub stickied: Option<&'a [Option<Cell>; 25]>,
    pub sticky_present: u32,
    pub result_present: Option<u32>,
}
/// Resolve actual pooled objects from a retained binding snapshot. The caller
/// owns their lifetime; no cell index or checkout generation replaces identity.
pub fn bound_cells<const N: usize, const K: usize>(
    model: &crate::reel_objects::Retained<N, K>,
    bindings: &crate::reel_objects::Bindings,
) -> Result<[Option<Cell>; 25], Error> {
    let mut cells = [None; 25];
    for (out, handle) in cells.iter_mut().zip(bindings.cells) {
        if let Some(handle) = handle {
            let state = model.state(handle).map_err(|_| Error::Binding)?;
            if state.kind >= 17 {
                return Err(Error::Catalog);
            }
            *out = Some(Cell {
                symbol: state.kind,
                object: handle.key(),
            });
        }
    }
    Ok(cells)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Win {
    pub symbol: Option<u8>,
    pub mask: u32,
    pub count: u8,
    pub cents: u64,
    pub position: Option<[u8; 2]>,
}
impl Win {
    /// Position is explicit source event metadata. A rendered midpoint is not
    /// substituted. Amount/count/mask/symbol come from the already paid snapshot.
    pub fn native(win: &crate::win_run::Win, position: Option<[u8; 2]>) -> Self {
        Self {
            symbol: win.symbol,
            mask: win.mask,
            count: win.count,
            cents: win.cents,
            position,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    Skip,
    Start { cells: u32 },
}
#[derive(Clone, Copy)]
struct List {
    ids: [Registration; CAP],
    len: usize,
}
impl List {
    const EMPTY: Self = Self {
        ids: [Registration(0); CAP],
        len: 0,
    };
    fn push(&mut self, id: u8) -> Result<(), Error> {
        if self.len == CAP {
            return Err(Error::Capacity);
        }
        self.ids[self.len] = Registration(id);
        self.len += 1;
        Ok(())
    }
}
/// Cursors refer to this dispatcher arena. Separate nested cursors observe the
/// same live phase list, including source in-place sort mutations.
pub struct Cursor {
    list: usize,
    index: usize,
    pub phase: Phase,
    pub summary: SummaryBehavior,
    pub win: Win,
    pub publishes_areas: bool,
}
pub struct Dispatcher {
    catalog: Catalog,
    lists: [List; LISTS],
}
impl Dispatcher {
    fn list_index(phase: Phase) -> usize {
        match phase {
            Phase::Attention | Phase::Drop | Phase::GridInit => 0,
            Phase::Init | Phase::IdleInit => 1,
            Phase::Wins => 2,
            Phase::Exit | Phase::IdleExit => 3,
            Phase::GridExit => 4,
            Phase::IdleGridInit => 5,
            Phase::Idle => 6,
            Phase::IdleGridExit => 7,
            Phase::Special(Special::FullColor) => 8,
            Phase::Special(Special::HalfColor) => 9,
            Phase::Special(Special::Other) | Phase::Lock => 10,
        }
    }
    /// Capacity preflight only; this does not sort/mutate the live phase list.
    pub fn phase_len(&self, phase: Phase) -> usize {
        self.lists[Self::list_index(phase)].len
    }
    pub fn new(catalog: Catalog) -> Result<Self, Error> {
        if (catalog.wild | catalog.scatter) & !SYMBOLS != 0 {
            return Err(Error::Catalog);
        }
        let mut out = Self {
            catalog,
            lists: [List::EMPTY; LISTS],
        };
        out.lists[1].push(125)?;
        for s in 0..17 {
            out.lists[2].push(s * 7 + 2)?;
        }
        for s in 0..17 {
            if catalog.scatter & (1 << s) == 0 {
                out.lists[2].push(s * 7 + 3)?;
                out.lists[2].push(s * 7 + 4)?
            } else if s == 11 {
                out.lists[2].push(s * 7 + 5)?;
                out.lists[2].push(s * 7 + 6)?
            } else {
                out.lists[2].push(s * 7)?
            }
        }
        for i in 126..=140 {
            out.lists[2].push(i)?
        }
        out.lists[5].push(141)?;
        out.lists[5].push(142)?;
        for s in 0..17 {
            if catalog.scatter & (1 << s) == 0 || s == 11 {
                out.lists[6].push(s * 7 + 1)?
            }
        }
        for i in 143..=146 {
            out.lists[6].push(i)?
        }
        for i in 119..=121 {
            out.lists[8].push(i)?
        }
        for i in 122..=124 {
            out.lists[9].push(i)?
        }
        Ok(out)
    }
    pub fn begin(
        &mut self,
        phase: Phase,
        summary: SummaryBehavior,
        mut win: Win,
    ) -> Result<Cursor, Error> {
        if win.mask & !ALL != 0 {
            return Err(Error::Mask);
        }
        let list = Self::list_index(phase);
        let g = &mut self.lists[list];
        sort(&mut g.ids[..g.len]);
        if g.len != 0
            && matches!(
                phase,
                Phase::GridInit | Phase::GridExit | Phase::IdleGridInit | Phase::IdleGridExit
            )
        {
            win.mask = ALL;
            win.symbol = None
        }
        Ok(Cursor {
            list,
            index: 0,
            phase,
            summary,
            win,
            publishes_areas: matches!(
                phase,
                Phase::Wins
                    | Phase::Idle
                    | Phase::Attention
                    | Phase::Drop
                    | Phase::Special(_)
                    | Phase::Lock
            ),
        })
    }
    pub fn next(&self, c: &mut Cursor) -> Option<Registration> {
        let g = &self.lists[c.list];
        if c.index == g.len {
            return None;
        }
        let r = g.ids[c.index];
        c.index += 1;
        Some(r)
    }
    pub fn admit(&self, r: Registration, c: &Cursor, ctx: Context, grids: &Grids<'_>) -> Admission {
        let spec = r.spec();
        let is_text = matches!(spec.kind, Kind::Text(_));
        let is_line = matches!(spec.kind, Kind::Line(_));
        if is_text {
            if c.win.cents == 0 || c.summary == SummaryBehavior::Individual {
                return Admission::Skip;
            }
        } else if c.summary == SummaryBehavior::Summary {
            return Admission::Skip;
        }
        if is_line && c.win.cents == 0 {
            return Admission::Skip;
        }
        if matches!(spec.kind, Kind::Text(_) | Kind::Line(_) | Kind::Action(_)) {
            return if self.filter(spec, ctx, c.win.symbol, None, c.win.mask, grids, false) {
                Admission::Start { cells: 0 }
            } else {
                Admission::Skip
            };
        }
        let mut cells = 0;
        let mut seen = [0u16; 25];
        let mut count = 0;
        for i in 0..25 {
            if c.win.mask & (1 << i) == 0
                || c.win
                    .position
                    .is_some_and(|p| p != [(i % 5) as u8, (i / 5) as u8])
            {
                continue;
            }
            let cell = grids.stickied.and_then(|g| g[i]).or(grids.visible[i]);
            let Some(cell) = cell.filter(|s| s.symbol < 17) else {
                continue;
            };
            if !self.filter(
                spec,
                ctx,
                Some(cell.symbol),
                Some(i),
                c.win.mask,
                grids,
                true,
            ) {
                continue;
            }
            if seen[..count].contains(&cell.object) {
                continue;
            }
            seen[count] = cell.object;
            count += 1;
            cells |= 1 << i;
        }
        // Kc.start creates its instance before per-cell filtering, and returns a
        // start future even when the resulting cell list is empty.
        Admission::Start { cells }
    }
    fn filter(
        &self,
        s: &Spec,
        c: Context,
        symbol: Option<u8>,
        cell: Option<usize>,
        mask: u32,
        g: &Grids<'_>,
        merged: bool,
    ) -> bool {
        generated::RULES[s.rules.0 as usize..s.rules.1 as usize]
            .iter()
            .all(|rule| match *rule {
                Rule::Symbols {
                    mut include,
                    exclude,
                    has_include,
                } => {
                    let Some(symbol) = symbol.filter(|&s| s < 17) else {
                        return !has_include;
                    };
                    let bit = 1 << symbol;
                    if self.catalog.wild & exclude & bit != 0 {
                        return !has_include;
                    }
                    let mut present = 0;
                    for i in 0..25 {
                        if mask & (1 << i) != 0 {
                            let cell = if merged {
                                g.stickied.and_then(|s| s[i]).or(g.visible[i])
                            } else {
                                g.visible[i]
                            };
                            if let Some(cell) = cell.filter(|c| c.symbol < 17) {
                                present |= 1 << cell.symbol
                            }
                        }
                    }
                    include &= !(self.catalog.wild & !present);
                    (include & bit != 0 || !has_include) && exclude & bit == 0
                }
                Rule::Sticky(want) => {
                    let present = cell.is_some_and(|i| {
                        let result = g.result_present.map_or_else(
                            || g.stickied.and_then(|s| s[i]).or(g.visible[i]).is_some(),
                            |m| m & (1 << i) != 0,
                        );
                        result && g.sticky_present & (1 << i) != 0
                    });
                    present == want
                }
                Rule::State {
                    include,
                    exclude,
                    has_include,
                } => {
                    let bit = match c.state {
                        State::Other => 0,
                        State::Idle => 1,
                        State::TrainResult => 2,
                    };
                    (!has_include || include & bit != 0) && exclude & bit == 0
                }
                Rule::Settings { mask, value } => {
                    let flags = u8::from(c.turbo)
                        | u8::from(c.autoplay) << 1
                        | u8::from(c.super_turbo) << 2;
                    flags & mask == value
                }
                Rule::Reveal {
                    include,
                    exclude,
                    has_include,
                } => {
                    let bit = match c.reveal {
                        Reveal::Other => 0,
                        Reveal::Multiplier => 1,
                        Reveal::FullDuel => 2,
                        Reveal::BonusFeatureWon => 4,
                    };
                    (!has_include || include & bit != 0) && exclude & bit == 0
                }
                Rule::Large(want) => c.large_win == want,
                Rule::TotalFactor { min, max } => {
                    let value = c.total_factor - c.tier_offset;
                    let reduced = if value <= 0. { 0. } else { value };
                    reduced >= min && reduced <= max
                }
            })
    }
}
// Literal haxe.ds.ArraySort with the renderer's intentionally asymmetric
// comparator. General-purpose sorting would silently change source call order.
fn cmp(a: Registration, _b: Registration) -> i32 {
    if a.spec().action_first { -1 } else { 1 }
}
fn sort(a: &mut [Registration]) {
    rec(a, 0, a.len())
}
fn rec(a: &mut [Registration], lo: usize, hi: usize) {
    let mid = (lo + hi) >> 1;
    if hi - lo < 12 {
        for i in lo + 1..hi {
            let mut j = i;
            while j > lo && cmp(a[j], a[j - 1]) < 0 {
                a.swap(j, j - 1);
                j -= 1
            }
        }
    } else {
        rec(a, lo, mid);
        rec(a, mid, hi);
        merge(a, lo, mid, hi, mid - lo, hi - mid)
    }
}
fn merge(
    a: &mut [Registration],
    mut lo: usize,
    mut mid: usize,
    hi: usize,
    mut left: usize,
    mut right: usize,
) {
    loop {
        if left == 0 || right == 0 {
            return;
        }
        if left + right == 2 {
            if cmp(a[mid], a[lo]) < 0 {
                a.swap(mid, lo)
            }
            return;
        }
        let (cut1, cut2, nleft, nright) = if right < left {
            let n = left >> 1;
            let c1 = lo + n;
            let c2 = lower(a, mid, hi, c1);
            (c1, c2, n, c2 - mid)
        } else {
            let n = right >> 1;
            let c2 = mid + n;
            let c1 = upper(a, lo, mid, c2);
            (c1, c2, c1 - lo, n)
        };
        rotate(a, cut1, mid, cut2);
        let newmid = cut1 + nright;
        merge(a, lo, cut1, newmid, nleft, nright);
        lo = newmid;
        mid = cut2;
        left -= nleft;
        right -= nright
    }
}
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let n = a % b;
        a = b;
        b = n
    }
    a
}
fn rotate(a: &mut [Registration], lo: usize, mid: usize, hi: usize) {
    if lo == mid || mid == hi {
        return;
    }
    let mut n = gcd(hi - lo, mid - lo);
    while n != 0 {
        n -= 1;
        let value = a[lo + n];
        let step = mid - lo;
        let mut at = lo + n;
        let mut next = lo + n + step;
        while next != lo + n {
            a[at] = a[next];
            at = next;
            next = if step < hi - at {
                next + step
            } else {
                lo + (step - (hi - next))
            }
        }
        a[at] = value
    }
}
fn lower(a: &[Registration], mut lo: usize, hi: usize, pivot: usize) -> usize {
    let mut n = hi - lo;
    while n > 0 {
        let half = n >> 1;
        let mid = lo + half;
        if cmp(a[mid], a[pivot]) < 0 {
            lo = mid + 1;
            n -= half + 1
        } else {
            n = half
        }
    }
    lo
}
fn upper(a: &[Registration], mut lo: usize, hi: usize, pivot: usize) -> usize {
    let mut n = hi - lo;
    while n > 0 {
        let half = n >> 1;
        let mid = lo + half;
        if cmp(a[pivot], a[mid]) < 0 {
            n = half
        } else {
            lo = mid + 1;
            n -= half + 1
        }
    }
    lo
}

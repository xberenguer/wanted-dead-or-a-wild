//! Phoenix-derived custom credit entry. No separate wallet or outcome RNG.
//! The owner admits insertion into the existing game balance. Source commit:
//! xberenguer/phoenix-link-confucius-say 6de826e4421e2371b6180d7154537bad46bef0fe.
pub const MAX_AMOUNT_MINOR: u32 = 999_999_999;
pub const DIGITS: u8 = 9;
pub const INSERT: u8 = 9;
pub const CANCEL: u8 = 10;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Select,
    Next,
    HoldSelect,
    HoldNext,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    None,
    AboveZero,
    AdditionUnavailable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Inserted { amount_minor: u32 },
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    None,
    Button,
    Selection,
    CashIn,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub consumed: bool,
    pub effect: Effect,
    pub cue: Cue,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Editor {
    amount: u32,
    focus: u8,
    open: bool,
    notice: Notice,
}
impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}
impl Editor {
    pub const fn new() -> Self {
        Self {
            amount: 0,
            focus: 3,
            open: true,
            notice: Notice::None,
        }
    }
    pub const fn amount_minor(&self) -> u32 {
        self.amount
    }
    pub const fn focus(&self) -> u8 {
        self.focus
    }
    pub const fn is_open(&self) -> bool {
        self.open
    }
    pub const fn notice(&self) -> Notice {
        self.notice
    }
    pub fn first_visible_digit(&self) -> u8 {
        let (mut first, mut place) = (0, 100_000_000);
        while first < 6 && self.amount < place {
            first += 1;
            place /= 10;
        }
        if self.focus < first {
            self.focus
        } else {
            first
        }
    }
    /// Amount editing consumes the event before any new Game action can see it.
    /// `insert` must atomically validate/admit funding against the existing Game
    /// and persist according to Wanted's own save contract. Only true closes;
    /// false must have made no balance/save change. It never spends a wager.
    pub fn input(&mut self, input: Input, mut insert: impl FnMut(u32) -> bool) -> Reply {
        if !self.open {
            return Reply {
                consumed: false,
                effect: Effect::None,
                cue: Cue::None,
            };
        }
        let mut effect = Effect::None;
        let mut cue = Cue::None;
        match input {
            Input::Select => match self.focus {
                INSERT => {
                    if self.amount == 0 {
                        self.notice = Notice::AboveZero
                    } else if self.amount > MAX_AMOUNT_MINOR || !insert(self.amount) {
                        self.notice = Notice::AdditionUnavailable
                    } else {
                        self.open = false;
                        self.notice = Notice::None;
                        effect = Effect::Inserted {
                            amount_minor: self.amount,
                        };
                        cue = Cue::CashIn
                    }
                }
                CANCEL => {
                    self.open = false;
                    self.notice = Notice::None;
                    effect = Effect::Cancelled;
                    cue = Cue::Button
                }
                index => {
                    let mut place = 1;
                    for _ in index + 1..DIGITS {
                        place *= 10
                    }
                    let old = self.amount / place % 10;
                    self.amount = self.amount - old * place + (old + 1) % 10 * place;
                    self.notice = Notice::None;
                    cue = Cue::Selection
                }
            },
            Input::Next => {
                self.focus = (self.focus + 1) % (DIGITS + 2);
                cue = Cue::Button
            }
            Input::HoldSelect => {
                self.focus = if self.focus < DIGITS {
                    self.focus.saturating_sub(1)
                } else {
                    DIGITS - 1
                };
                self.notice = Notice::None
            }
            Input::HoldNext => {
                self.open = false;
                self.notice = Notice::None;
                effect = Effect::Cancelled
            }
        }
        Reply {
            consumed: true,
            effect,
            cue,
        }
    }
    /// Exact source amount text, including focused leading zeros. No font widths
    /// are guessed here; the future renderer receives digit indices separately.
    pub fn amount_ascii<'a>(&self, out: &'a mut [u8; 16]) -> &'a str {
        self.amount_ascii_from(self.first_visible_digit(), out)
    }
    /// Wanted device presentation: retain at least four integer digits, even
    /// when Insert/Cancel is focused. The source editor model stays unchanged.
    pub fn display_first_digit(&self) -> u8 {
        self.first_visible_digit().min(3)
    }
    pub fn display_amount_ascii<'a>(&self, out: &'a mut [u8; 16]) -> &'a str {
        self.amount_ascii_from(self.display_first_digit(), out)
    }
    fn amount_ascii_from<'a>(&self, first: u8, out: &'a mut [u8; 16]) -> &'a str {
        let mut digits = [b'0'; 9];
        let mut n = self.amount;
        for d in digits.iter_mut().rev() {
            *d += (n % 10) as u8;
            n /= 10;
        }
        let mut at = 0;
        out[at] = b'$';
        at += 1;
        for i in first..9 {
            if i == 7 {
                out[at] = b'.';
                at += 1
            }
            out[at] = digits[i as usize];
            at += 1;
            if i < 6 && (6 - i).is_multiple_of(3) {
                out[at] = b',';
                at += 1
            }
        }
        // ASCII bytes above are fixed punctuation or decimal digits.
        core::str::from_utf8(&out[..at]).unwrap()
    }
    pub fn amount_words<'a>(&self, out: &'a mut [u8; 128]) -> &'a str {
        let mut writer = Words { out, used: 0 };
        let dollars = self.amount / 100;
        let cents = self.amount % 100;
        writer.integer(dollars);
        writer.push(if dollars == 1 { " DOLLAR" } else { " DOLLARS" });
        if cents > 0 {
            writer.push(" AND ");
            writer.integer(cents);
            writer.push(if cents == 1 { " CENT" } else { " CENTS" });
        } else {
            writer.push(" EXACTLY");
        }
        let len = writer.used;
        core::str::from_utf8(&out[..len]).unwrap()
    }
}
struct Words<'a> {
    out: &'a mut [u8; 128],
    used: usize,
}
impl Words<'_> {
    fn push(&mut self, s: &str) {
        self.out[self.used..self.used + s.len()].copy_from_slice(s.as_bytes());
        self.used += s.len();
    }
    fn integer(&mut self, n: u32) {
        const SMALL: [&str; 20] = [
            "ZERO",
            "ONE",
            "TWO",
            "THREE",
            "FOUR",
            "FIVE",
            "SIX",
            "SEVEN",
            "EIGHT",
            "NINE",
            "TEN",
            "ELEVEN",
            "TWELVE",
            "THIRTEEN",
            "FOURTEEN",
            "FIFTEEN",
            "SIXTEEN",
            "SEVENTEEN",
            "EIGHTEEN",
            "NINETEEN",
        ];
        const TENS: [&str; 10] = [
            "", "", "TWENTY", "THIRTY", "FORTY", "FIFTY", "SIXTY", "SEVENTY", "EIGHTY", "NINETY",
        ];
        if n < 20 {
            self.push(SMALL[n as usize]);
            return;
        }
        if n < 100 {
            self.push(TENS[(n / 10) as usize]);
            if !n.is_multiple_of(10) {
                self.push(" ");
                self.integer(n % 10)
            }
            return;
        }
        let (unit, label) = if n >= 1_000_000 {
            (1_000_000, " MILLION")
        } else if n >= 1000 {
            (1000, " THOUSAND")
        } else {
            (100, " HUNDRED")
        };
        self.integer(n / unit);
        self.push(label);
        if !n.is_multiple_of(unit) {
            self.push(" ");
            self.integer(n % unit)
        }
    }
}
/// Display-only identity, matching the upstream cosmetic algorithm. It never
/// reads/seeds an outcome RNG. The caller supplies already-public data only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub opened_ms: u32,
    pub sequence: u32,
    pub code: [u8; 18],
}
impl Identity {
    pub fn open(
        opened_ms: u32,
        previous_sequence: u32,
        public_meter: u32,
        public_symbols: &[u8],
    ) -> Self {
        let sequence = previous_sequence.wrapping_add(1);
        let mut seed = 0x8d2537ab ^ opened_ms ^ sequence.wrapping_mul(0x9e3779b9) ^ public_meter;
        for &symbol in public_symbols {
            seed = (seed ^ u32::from(symbol)).wrapping_mul(16_777_619)
        }
        if seed == 0 {
            seed = 1
        }
        let mut code = [0; 18];
        for digit in &mut code {
            *digit = b'0' + (cosmetic(&mut seed) % 10) as u8
        }
        code[0] = b'1' + (cosmetic(&mut seed) % 9) as u8;
        Self {
            opened_ms,
            sequence,
            code,
        }
    }
}
fn cosmetic(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

/// The upstream funding bank limit, in minor units. Below u64 overflow even
/// with the existing maximum round award; it does not cap game payouts.
pub const MAX_BALANCE_MINOR: u64 = 1_000_000_000_000_000;
pub fn added_balance(balance: u64, amount: u32) -> Option<u64> {
    if amount == 0 || amount > MAX_AMOUNT_MINOR {
        return None;
    }
    balance
        .checked_add(u64::from(amount))
        .filter(|&next| next <= MAX_BALANCE_MINOR)
}

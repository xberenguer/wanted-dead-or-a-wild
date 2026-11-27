//! Versioned, validated resume record. No native struct layouts or padding.
use crate::{
    app::App,
    game::{Mode, Phase, evaluate},
};
pub const SIZE: usize = 512;
const MOTION: usize = 368;
const EFFECT_TIMER: usize = 357;
const STAKE: usize = 402;
const AUTOPLAY: usize = 408;
const DUELS: usize = 420;
const STICKIES: usize = 450;
// WANTSV01 originally stored only an index into this exact15-item list. Freeze
// it here so inserting supported stakes never changes a resumed actual amount.
const LEGACY_BETS: [u32; 15] = [
    20, 40, 60, 80, 100, 120, 160, 200, 300, 400, 500, 1000, 2000, 5000, 10000,
];
/// Keep flash erase/program operations out of an ongoing VS sequence. Durable
/// outcome/phase/settings changes still checkpoint normally. A reboot replays
/// from the saved sequence entry or later settings checkpoint; encoding itself
/// retains exact current progress for callers and transactional resume tests.
pub fn same_checkpoint(a: &[u8; SIZE], b: &[u8; SIZE]) -> bool {
    a[..EFFECT_TIMER] == b[..EFFECT_TIMER]
        && a[MOTION..DUELS + 17] == b[MOTION..DUELS + 17]
        && a[DUELS + 24..STICKIES] == b[DUELS + 24..STICKIES]
}
#[inline(never)]
pub fn crc(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ (0xedb88320u32 & 0u32.wrapping_sub(c & 1))
        }
    }
    !c
}
pub fn encode(a: &App) -> [u8; SIZE] {
    let g = &a.game;
    let stake = g.bet();
    // Preserve the meaning of this legacy field for old firmware too. New-only
    // amounts use its first invalid index, so a downgrade rejects rather than
    // silently selecting a different stake. New readers use the tagged amount.
    let legacy_bet_index = LEGACY_BETS
        .iter()
        .position(|&v| v == stake)
        .unwrap_or(LEGACY_BETS.len());
    let mut b = [0u8; SIZE];
    b[..8].copy_from_slice(b"WANTSV01");
    let mut p = 8;
    macro_rules! put {
        ($v:expr) => {{
            let x = ($v as u64).to_le_bytes();
            b[p..p + 8].copy_from_slice(&x);
            p += 8;
        }};
    }
    for row in g.grid {
        for s in row {
            b[p] = s;
            p += 1
        }
    }
    for v in [
        g.sticky as u64,
        g.vs_reels as u64,
        g.mode as u64,
        g.pending as u64,
        g.phase as u64,
        g.credits,
        legacy_bet_index as u64,
        g.last_win,
        g.round_win,
        g.bonus_win,
        g.remaining as u64,
        g.collected as u64,
        g.multiplier as u64,
        g.spins as u64,
        g.history_at as u64,
        g.max_win as u64,
        g.rng,
        g.turbo as u64,
    ] {
        put!(v)
    }
    for v in g.mults {
        put!(v)
    }
    for v in g.opponents {
        put!(v)
    }
    for v in g.history {
        put!(v)
    }
    // Active autoplay intentionally needs restarting after power/reboot.
    b[p] = a.sound as u8;
    b[p + 1] = a.music as u8;
    b[p + 2] = a.volume;
    b[p + 3] = a.brightness;
    b[EFFECT_TIMER..EFFECT_TIMER + 3].copy_from_slice(b"DT1");
    b[EFFECT_TIMER + 3..MOTION].copy_from_slice(&a.effect_timer.snapshot().to_le_bytes());
    // Optional tail extension preserves compatibility with existing WANTSV01
    // records while allowing a resumed spin to replay from its previous grid.
    b[MOTION..MOTION + 8].copy_from_slice(b"REELMV01");
    for (i, &symbol) in g.previous_grid.iter().flatten().enumerate() {
        b[MOTION + 8 + i] = symbol;
    }
    b[MOTION + 33] = g.spin_turbo as u8;
    // Six previously unused bytes between motion and autoplay. The amount is
    // authoritative; the original index remains for the fixed record layout.
    b[STAKE..STAKE + 2].copy_from_slice(b"BT");
    b[STAKE + 2..AUTOPLAY].copy_from_slice(&stake.to_le_bytes());
    // Optional extension: these are selections, never an active-session flag.
    // The new menu mapping is Infinite,10,25,50,100,250. Older WANTSV01 records
    // did not persist these choices and retain App::new's safe defaults.
    b[AUTOPLAY..AUTOPLAY + 8].copy_from_slice(b"AUTOPL01");
    b[AUTOPLAY + 8] = a.auto_choice as u8;
    b[AUTOPLAY + 9] = a.loss_choice as u8;
    b[AUTOPLAY + 10] = a.win_choice as u8;
    b[DUELS..DUELS + 8].copy_from_slice(b"VSDUEL01");
    b[DUELS + 8..DUELS + 16].copy_from_slice(&g.visual_rng.to_le_bytes());
    b[DUELS + 16] = g.duels.count;
    b[DUELS + 17] = g.duels.completed;
    b[DUELS + 18..DUELS + 20].copy_from_slice(&g.duels.rate.to_le_bytes());
    b[DUELS + 20..DUELS + 24].copy_from_slice(&g.duels.source_us.to_le_bytes());
    for (i, action) in g.duels.actions[..g.duels.count as usize].iter().enumerate() {
        b[DUELS + 24 + i] = action.row * 5 + action.column | (u8::from(action.bottom_wins) << 5);
    }
    // Canonicalize a copy so direct engine mutations cannot save a new sticky
    // mask with stale visual cells. This queues only new bits, consumes no RNG
    // and never advances an existing clock during serialization.
    let mut sticky_clocks = a.sticky_clocks;
    let _ = sticky_clocks.sync(g.sticky, g.mode);
    b[STICKIES..STICKIES + 8].copy_from_slice(b"STICKY01");
    b[STICKIES + 8..SIZE - 4].copy_from_slice(&sticky_clocks.compact_snapshot());
    // Outgoing cleanup lasts at most200ms, overlaps an already saved new spin,
    // and is deliberately omitted on reboot. Current/held VS poses are retained.
    let c = crc(&b[..SIZE - 4]);
    b[SIZE - 4..].copy_from_slice(&c.to_le_bytes());
    b
}
#[cfg_attr(target_arch = "xtensa", optimize(size))]
#[cold]
#[inline(never)]
pub fn decode(b: &[u8; SIZE], now: u32) -> Option<App> {
    if &b[..8] != b"WANTSV01"
        || crc(&b[..SIZE - 4]) != u32::from_le_bytes(b[SIZE - 4..].try_into().ok()?)
    {
        return None;
    }
    let mut a = App::new(1);
    let g = &mut a.game;
    let mut p = 8;
    for row in &mut g.grid {
        for s in row {
            *s = b[p];
            if *s > 16 {
                return None;
            }
            p += 1
        }
    }
    macro_rules! get {
        () => {{
            let x = u64::from_le_bytes(b[p..p + 8].try_into().ok()?);
            p += 8;
            x
        }};
    }
    fn mode(n: u64) -> Option<Mode> {
        Some(match n {
            0 => Mode::Base,
            1 => Mode::Train,
            2 => Mode::Duel,
            3 => Mode::Collect,
            4 => Mode::Showdown,
            _ => return None,
        })
    }
    g.sticky = get!() as u32;
    g.vs_reels = get!() as u8;
    g.mode = mode(get!())?;
    g.pending = mode(get!())?;
    g.phase = match get!() {
        0 => Phase::Ready,
        1 => Phase::Spin,
        2 => Phase::Duel,
        3 => Phase::Award,
        4 => Phase::Intro,
        5 => Phase::Summary,
        _ => return None,
    };
    g.credits = get!();
    let saved_bet_index = get!();
    let stake = if &b[STAKE..STAKE + 2] == b"BT" {
        u32::from_le_bytes(b[STAKE + 2..AUTOPLAY].try_into().ok()?)
    } else if b[STAKE..AUTOPLAY].iter().all(|&v| v == 0) {
        *LEGACY_BETS.get(usize::try_from(saved_bet_index).ok()?)?
    } else {
        // A damaged/unknown extension must not silently reinterpret its index.
        return None;
    };
    g.bet_index = crate::game::BETS.iter().position(|&v| v == stake)?;
    g.last_win = get!();
    g.round_win = get!();
    g.bonus_win = get!();
    g.remaining = get!() as u8;
    g.collected = get!() as u8;
    g.multiplier = get!() as u16;
    g.spins = get!() as u32;
    g.history_at = get!() as usize;
    g.max_win = get!() != 0;
    g.rng = get!();
    g.turbo = get!() != 0;
    for v in &mut g.mults {
        *v = get!() as u16
    }
    for v in &mut g.opponents {
        *v = get!() as u16
    }
    for v in &mut g.history {
        *v = get!()
    }
    if g.remaining > 10
        || g.collected > 25
        || g.rng == 0
        // At base-game idle, a changed bet does not change the previous round's
        // displayed winnings. Its original stake can therefore exceed this bet.
        || (!(g.mode == Mode::Base && g.phase == Phase::Ready)
            && g.round_win > g.bet() as u64 * 12500)
        || g.mults.iter().any(|&v| v > 100)
    {
        return None;
    }
    a.sound = b[p] != 0;
    a.music = b[p + 1] != 0;
    a.volume = b[p + 2].min(100);
    a.brightness = b[p + 3].clamp(40, 240);
    if &b[EFFECT_TIMER..EFFECT_TIMER + 3] == b"DT1" {
        a.effect_timer = crate::sticky_presentation::SourceTimer::restore(f64::from_le_bytes(
            b[EFFECT_TIMER + 3..MOTION].try_into().ok()?,
        ))
        .ok()?;
    } else if b[EFFECT_TIMER..MOTION].iter().any(|&v| v != 0) {
        return None;
    }
    if &b[STICKIES..STICKIES + 8] == b"STICKY01" {
        let mask = if g.mode == Mode::Train { g.sticky } else { 0 };
        a.sticky_clocks = crate::sticky_presentation::StickyClocks::restore_compact(
            mask,
            g.mode,
            b[STICKIES + 8..SIZE - 4].try_into().ok()?,
        )
        .ok()?;
    } else if b[STICKIES..SIZE - 4].iter().any(|&v| v != 0) {
        return None;
    } else {
        a.sticky_clocks.sync(g.sticky, g.mode).ok()?;
    }
    if &b[AUTOPLAY..AUTOPLAY + 8] == b"AUTOPL01" {
        a.auto_choice = b[AUTOPLAY + 8] as usize;
        a.loss_choice = b[AUTOPLAY + 9] as usize;
        a.win_choice = b[AUTOPLAY + 10] as usize;
        if a.auto_choice >= crate::app::AUTO_CHOICES.len()
            || a.loss_choice >= 5
            || a.win_choice >= 5
        {
            return None;
        }
    }
    if &b[MOTION..MOTION + 8] == b"REELMV01" {
        for (i, symbol) in g.previous_grid.iter_mut().flatten().enumerate() {
            *symbol = b[MOTION + 8 + i];
            if *symbol > 16 {
                return None;
            }
        }
        g.spin_turbo = b[MOTION + 33] != 0;
    } else {
        // Old records have no previous display grid. Keep their outcome and
        // credits intact and use that stored grid as the visual replay start.
        g.previous_grid = g.grid;
        g.spin_turbo = g.turbo;
    }
    g.since = now;
    g.stopped = if g.phase == Phase::Spin { 0 } else { 5 };
    if &b[DUELS..DUELS + 8] == b"VSDUEL01" {
        g.visual_rng = u64::from_le_bytes(b[DUELS + 8..DUELS + 16].try_into().ok()?);
        let count = b[DUELS + 16];
        let completed = b[DUELS + 17];
        let rate = u16::from_le_bytes(b[DUELS + 18..DUELS + 20].try_into().ok()?);
        let progress = u32::from_le_bytes(b[DUELS + 20..DUELS + 24].try_into().ok()?);
        if count > 5
            || completed > count
            || ![1, 5, 500].contains(&rate)
            || progress > crate::duel::DURATION_US
            || g.visual_rng == 0
        {
            return None;
        }
        let mut seen = 0u8;
        let mut actions = [crate::duel::Duel::EMPTY; 5];
        for i in 0..count as usize {
            let pos = b[DUELS + 24 + i];
            let cell = pos & 31;
            if cell >= 25 || pos & 0xc0 != 0 {
                return None;
            }
            let column = cell % 5;
            let row = cell / 5;
            let mask = 1 << column;
            if seen & mask != 0
                || g.vs_reels & mask == 0
                || g.grid[row as usize][column as usize] != crate::game::VS
                || !crate::game::MULTIPLIERS.contains(&g.mults[column as usize])
                || !crate::game::MULTIPLIERS.contains(&g.opponents[column as usize])
            {
                return None;
            }
            seen |= mask;
            actions[i] = crate::duel::Duel {
                column,
                row,
                bottom_wins: pos & 32 != 0,
                winner: g.mults[column as usize],
                loser: g.opponents[column as usize],
            };
        }
        g.duels = crate::duel::Sequence {
            actions,
            count,
            completed,
            source_us: progress,
            rate,
            clock_ms: now,
        };
        if g.phase == Phase::Duel && (count == 0 || completed == count) {
            return None;
        }
    } else if g.phase == Phase::Duel {
        // Legacy active duels still contain landed symbols: replay their genuine
        // row variants. Old awards have already lost those rows, so have no VS
        // overlay instead of fabricating a middle-row clip or cosmetic winner.
        g.resume_legacy_duels(now);
    }
    if g.mode != Mode::Collect && g.phase != Phase::Spin && g.phase != Phase::Duel {
        let mut evaluated = g.grid;
        for column in 0..5 {
            if g.vs_reels & (1 << column) != 0 {
                for row in &mut evaluated {
                    row[column] = crate::game::WILD;
                }
            }
        }
        g.result = evaluate(
            &evaluated,
            &g.mults,
            g.bet(),
            if g.mode == Mode::Showdown {
                g.multiplier
            } else {
                1
            },
        );
    }
    Some(a)
}

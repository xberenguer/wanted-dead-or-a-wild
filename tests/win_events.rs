use wanted_round::game::{BETS, Game, Mode, Phase, evaluate};
use wanted_round::win_events::{Awards, Error, currency_amount};
#[path = "fixtures/win_events/evaluate-v011.rs"]
mod previous;

fn unchanged_evaluation(
    grid: &wanted_round::game::Grid,
    mults: &[u16; 5],
    stake: u32,
    global: u16,
) {
    let old = previous::evaluate(grid, mults, stake, global);
    let new = evaluate(grid, mults, stake, global);
    assert_eq!(
        (new.total, new.mask, new.count),
        (old.total, old.mask, old.count)
    );
    for (a, b) in new.lines.iter().zip(old.lines) {
        assert_eq!(
            (a.line, a.len, a.symbol, a.value, a.multiplier),
            (b.line, b.len, b.symbol, b.value, b.multiplier)
        );
        if a.value != 0 {
            assert_eq!(
                a.base_value,
                u64::from(previous::PAY[a.symbol as usize][a.len as usize - 3]) * u64::from(stake)
                    / 10
            );
        }
    }
}

#[test]
fn retained_base_amount_does_not_change_the_previous_evaluator() {
    assert_eq!(wanted_round::game::LINES, previous::LINES);
    assert_eq!(wanted_round::game::PAY, previous::PAY);
    for stake in BETS {
        for symbol in 0..=10 {
            for mask in 0..32u8 {
                let mults = core::array::from_fn(|c| {
                    if mask & (1 << c) != 0 {
                        [2, 3, 5, 50, 100][c]
                    } else {
                        0
                    }
                });
                for global in [1, 13] {
                    unchanged_evaluation(&[[symbol; 5]; 5], &mults, stake, global);
                }
            }
        }
    }
    // Fixed deterministic fixture generator, separate from the game's RNG.
    let mut x = 0x6a09e667f3bcc909u64;
    for case in 0..4096 {
        let mut grid = [[0; 5]; 5];
        for row in &mut grid {
            for symbol in row {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                *symbol = (x % 17) as u8;
            }
        }
        let mults = core::array::from_fn(|c| {
            if x & (1 << c) != 0 {
                [2, 3, 5, 50, 100][c]
            } else {
                0
            }
        });
        unchanged_evaluation(
            &grid,
            &mults,
            BETS[case % BETS.len()],
            if case % 3 == 0 { 0 } else { 7 },
        );
    }
    // Public evaluator rounding is unchanged even outside the admitted stake
    // ladder. The ordinary adapter separately rejects such stake contexts.
    unchanged_evaluation(&[[1; 5]; 5], &[2, 0, 0, 0, 0], 7, 1);
}

#[test]
fn every_vs_expansion_uses_actual_matched_columns_and_retained_base() {
    use wanted_round::game::{VS, WILD};
    for stake_index in 0..BETS.len() {
        for mask in 0..32u8 {
            let mut g = award(stake_index);
            g.vs_reels = mask;
            g.mults = core::array::from_fn(|c| {
                if mask & (1 << c) != 0 {
                    [2, 3, 4, 5, 6][c]
                } else {
                    0
                }
            });
            let mut evaluated = g.grid;
            for column in 0..5 {
                if mask & (1 << column) != 0 {
                    g.grid[(column + 1) % 5][column] = VS;
                    for row in &mut evaluated {
                        row[column] = WILD;
                    }
                }
            }
            g.result = evaluate(&evaluated, &g.mults, g.bet(), 1);
            g.last_win = g.result.total;
            let before = g.clone();
            let wins = Awards::from_game(&g).unwrap();
            assert_eq!(g, before, "snapshot mutates no ledger, RNG or visual state");
            assert_eq!(wins.total_cents(), g.last_win);
            for (win, line) in wins.raw().iter().zip(&g.result.lines) {
                assert_eq!(win.amount, line.value as i64);
                let expected: Vec<_> = g.mults[..line.len as usize]
                    .iter()
                    .copied()
                    .filter(|m| *m != 0)
                    .collect();
                if let Some(m) = win.multipliers {
                    assert_eq!(&m.values[..m.len as usize], expected);
                    assert_eq!(win.base_amount, Some(line.base_value as i64));
                } else {
                    assert!(expected.is_empty());
                    assert!(win.base_amount.is_none());
                }
            }
        }
    }
}

#[test]
fn malformed_vs_flags_and_multiplier_overflow_reject_without_panicking() {
    let mut g = award(7);
    g.vs_reels = 0x80;
    assert!(matches!(
        Awards::from_game(&g),
        Err(Error::InvalidEvaluation)
    ));
    let mut g = award(7);
    g.mults = [u16::MAX; 5];
    assert!(matches!(
        Awards::from_game(&g),
        Err(Error::InvalidEvaluation)
    ));
}

#[test]
fn original_grouping_reaches_text_inputs_without_repaying_or_losing_metadata() {
    let mut g = award(7);
    g.mults = [2, 0, 3, 0, 0];
    g.result = evaluate(&g.grid, &g.mults, g.bet(), 1);
    g.last_win = g.result.total;
    let before = g.clone();
    let wins = Awards::from_game(&g).unwrap();
    let group = wins.grouped_win(0).unwrap();
    assert_eq!(group.amount, 15 * 200 * 5);
    assert_eq!(group.base_amount, Some(15 * 200));
    assert_eq!(group.count, 5);
    assert_eq!(group.mask, (1 << 25) - 1);
    let input = wins.text_input(0).unwrap();
    assert_eq!(input.amount, 150.);
    assert_eq!(input.base_amount, Some(30.));
    assert_eq!(input.multipliers.unwrap().values, [2., 3., 0., 0., 0.]);
    assert_eq!(input.multipliers.unwrap().len, 2);
    assert!(
        wanted_round::text_presentation::Actor::new(
            wanted_round::win_sequence::TextVariant::MultiplierNormal,
            input
        )
        .is_ok()
    );
    assert_eq!(g, before);
    assert_eq!(wins.stake_cents(), 200);
    for index in [1, usize::MAX] {
        assert_eq!(wins.grouped_win(index), Err(Error::GroupIndex));
        assert_eq!(wins.text_input(index), Err(Error::GroupIndex));
    }
    // The input owns its amounts after later logical game changes.
    g.result.lines[0].value = 0;
    g.last_win = 0;
    assert_eq!(wins.text_input(0).unwrap(), input);
}

fn award(index: usize) -> Game {
    let mut game = Game::new(17);
    game.grid = [[1; 5]; 5];
    game.bet_index = index;
    game.phase = Phase::Award;
    game.result = evaluate(&game.grid, &game.mults, BETS[index], 1);
    game.last_win = game.result.total;
    game
}

#[test]
fn invalid_stakes_return_an_error_without_panicking() {
    for index in [BETS.len(), BETS.len() + 1, usize::MAX] {
        let mut game = award(7);
        game.bet_index = index;
        assert!(matches!(
            Awards::from_game(&game),
            Err(Error::InvalidEvaluation)
        ));
    }
}

#[test]
fn every_supported_stake_retains_all_local_evaluator_amounts_and_line_order() {
    for (index, &stake) in BETS.iter().enumerate() {
        for mode in [Mode::Base, Mode::Train] {
            let mut game = award(index);
            game.mode = mode;
            let before = game.clone();
            let snapshot = Awards::from_game(&game).unwrap();
            assert_eq!(snapshot.total_cents(), u64::from(stake) * 15);
            assert_eq!(snapshot.raw().len(), 15);
            for (win, line) in snapshot.raw().iter().zip(&game.result.lines) {
                assert_eq!(win.amount, line.value as i64);
                assert_eq!(win.count, line.len);
                assert_eq!(win.symbol, line.symbol);
            }
            assert!(snapshot.grouped().is_ok());
            assert_eq!(
                (game.credits, game.rng, game.visual_rng, game.spins),
                (before.credits, before.rng, before.visual_rng, before.spins)
            );
            assert_eq!(game.result.total, before.result.total);
        }
    }
}

#[test]
fn malformed_line_tables_masks_and_totals_are_rejected() {
    for field in 0..9 {
        let mut game = award(7);
        match field {
            0 => game.result.count = usize::MAX,
            1 => game.result.lines[0].line = 255,
            2 => game.result.lines[0].len = 2,
            3 => game.result.lines[0].symbol = 255,
            4 => game.result.lines[0].value += 1,
            5 => game.result.mask ^= 1,
            6 => game.result.lines[1].line = game.result.lines[0].line,
            7 => game.result.lines[0].base_value += 1,
            _ => game.grid[0][0] = wanted_round::game::BLANK,
        }
        assert!(
            matches!(Awards::from_game(&game), Err(Error::InvalidEvaluation)),
            "field {field}"
        );
    }
    let mut game = award(7);
    game.result.total += 1;
    game.last_win = game.result.total;
    assert!(matches!(
        Awards::from_game(&game),
        Err(Error::InvalidEvaluation)
    ));
}

#[test]
fn unsupported_cinematics_and_cap_distribution_stay_explicit() {
    let mut game = award(7);
    game.phase = Phase::Ready;
    assert!(matches!(Awards::from_game(&game), Err(Error::NotAward)));
    for mode in [Mode::Duel, Mode::Collect, Mode::Showdown] {
        game = award(7);
        game.mode = mode;
        assert!(matches!(
            Awards::from_game(&game),
            Err(Error::UnsupportedMode)
        ));
    }
    game = award(7);
    game.last_win -= 1;
    assert!(matches!(Awards::from_game(&game), Err(Error::CappedAward)));
}

#[test]
fn signed_source_currency_boundary_is_preserved() {
    for (cents, amount) in [(0, 0.0), (1, 0.01), (99, 0.99), (100, 1.0), (101, 1.01)] {
        assert_eq!(currency_amount(cents).unwrap(), amount);
    }
    assert!(currency_amount(i64::MAX as u64).unwrap().is_finite());
    assert_eq!(
        currency_amount(i64::MAX as u64 + 1),
        Err(Error::AmountRange)
    );
}

#[test]
fn exact_amount_max_win_closure_still_requires_its_own_presentation_contract() {
    let mut game = award(7);
    game.max_win = true;
    assert_eq!(game.last_win, game.result.total);
    assert!(matches!(Awards::from_game(&game), Err(Error::CappedAward)));
}

#[test]
fn diagnostic_multiplier_inputs_keep_the_matched_prefix_and_group_base_amount() {
    // Deliberately constructed adapter input, not a claimed natural non-VS
    // outcome. It exercises multiplier/base_amount admission for later wiring.
    for matched in [3, 5] {
        let mut game = award(7);
        if matched == 3 {
            for row in &mut game.grid {
                row[3..].fill(2);
            }
        }
        game.mults = [2, 0, 3, 100, 100];
        game.result = evaluate(&game.grid, &game.mults, 200, 1);
        game.last_win = game.result.total;
        let (base, factor, expected) = if matched == 3 {
            (20, 5, &[2, 3][..])
        } else {
            (200, 205, &[2, 3, 100, 100][..])
        };
        let snapshot = Awards::from_game(&game).unwrap();
        assert_eq!(snapshot.raw().len(), 15);
        for win in snapshot.raw() {
            assert_eq!(win.count, matched);
            assert_eq!(win.base_amount, Some(base));
            assert_eq!(win.amount, base * factor);
            let values = win.multipliers.unwrap();
            assert_eq!(&values.values[..usize::from(values.len)], expected);
        }
        let grouped = snapshot.grouped().unwrap();
        assert_eq!(grouped.as_slice().len(), 1);
        assert_eq!(grouped.as_slice()[0].base_amount, Some(base * 15));
        assert_eq!(grouped.as_slice()[0].amount, base * factor * 15);
        assert_eq!(snapshot.total_cents(), (base * factor * 15) as u64);
        game.result.lines[0].multiplier += 1;
        assert!(matches!(
            Awards::from_game(&game),
            Err(Error::InvalidEvaluation)
        ));
    }
}

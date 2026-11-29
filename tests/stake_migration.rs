use wanted_round::{
    app::App,
    game::{BETS, Game, Mode, Phase},
    render::{Canvas, PIXELS, W},
    save,
};

const LEGACY: [u32; 15] = [
    20, 40, 60, 80, 100, 120, 160, 200, 300, 400, 500, 1000, 2000, 5000, 10000,
];
const STAKE: usize = 402;
const INDEX: usize = 8 + 25 + 6 * 8;
const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");

fn reseal(record: &mut [u8; save::SIZE]) {
    let crc = save::crc(&record[..save::SIZE - 4]);
    record[save::SIZE - 4..].copy_from_slice(&crc.to_le_bytes());
}
fn index_of(stake: u32) -> usize {
    BETS.iter().position(|&v| v == stake).unwrap()
}
fn legacy_record(index: usize) -> [u8; save::SIZE] {
    let mut app = App::new(0x91a7);
    app.game.bet_index = index_of(LEGACY[index]);
    app.game.mode = Mode::Train;
    app.game.phase = Phase::Summary;
    // Exercises active-round validation at the ACTUAL old amount's win cap.
    app.game.round_win = u64::from(LEGACY[index]) * 12500;
    app.game.bonus_win = app.game.round_win - 17;
    app.game.last_win = 0;
    app.game.credits = 7_654_321;
    app.game.history = core::array::from_fn(|i| (i as u64 + 1) * 1234);
    app.game.history_at = 19;
    let mut record = save::encode(&app);
    record[INDEX..INDEX + 8].copy_from_slice(&(index as u64).to_le_bytes());
    record[STAKE..STAKE + 6].fill(0);
    reseal(&mut record);
    record
}

#[test]
fn supported_stakes_add_observed_eight_and_twenty_five_without_losing_old_levels() {
    assert_eq!(BETS.len(), 17);
    assert!(BETS.windows(2).all(|pair| pair[0] < pair[1]));
    for amount in LEGACY {
        assert!(BETS.contains(&amount));
    }
    assert!(BETS.contains(&800));
    assert!(BETS.contains(&2500));
    assert_eq!(Game::new(11).bet(), 200);
}

#[test]
fn every_legacy_index_migrates_to_its_actual_amount_and_preserves_money_history() {
    for (old_index, amount) in LEGACY.into_iter().enumerate() {
        let record = legacy_record(old_index);
        let app = save::decode(&record, 45_000).unwrap();
        assert_eq!(app.game.bet(), amount, "legacy index {old_index}");
        assert_eq!(app.game.bet_index, index_of(amount));
        assert_eq!(app.game.round_win, u64::from(amount) * 12500);
        assert_eq!(app.game.bonus_win, app.game.round_win - 17);
        assert_eq!(app.game.last_win, 0);
        assert_eq!(app.game.credits, 7_654_321);
        assert_eq!(
            app.game.history,
            core::array::from_fn(|i| (i as u64 + 1) * 1234)
        );
        assert_eq!(app.game.history_at, 19);
        let upgraded = save::encode(&app);
        assert_eq!(&upgraded[STAKE..STAKE + 2], b"BT");
        assert_eq!(
            u32::from_le_bytes(upgraded[STAKE + 2..408].try_into().unwrap()),
            amount
        );
        assert_eq!(save::decode(&upgraded, 80_000).unwrap().game.bet(), amount);
    }
}

#[test]
fn old_records_without_any_motion_extension_still_use_the_frozen_stake_indices() {
    for old_index in 0..LEGACY.len() {
        let mut record = legacy_record(old_index);
        record[368..402].fill(0);
        reseal(&mut record);
        let app = save::decode(&record, 60_000).unwrap();
        assert_eq!(app.game.bet(), LEGACY[old_index]);
        assert_eq!(app.game.previous_grid, app.game.grid);
    }
}

#[test]
fn all_seventeen_new_stakes_roundtrip_with_the_adjacent_extensions_unchanged() {
    for (index, amount) in BETS.into_iter().enumerate() {
        let mut app = App::new(123);
        app.game.bet_index = index;
        app.game.previous_grid = core::array::from_fn(|row| {
            core::array::from_fn(|column| ((row * 5 + column) % 17) as u8)
        });
        app.game.spin_turbo = true;
        app.game.credits = 812_345;
        app.game.last_win = 71;
        app.game.round_win = 1234;
        app.game.bonus_win = 999;
        app.game.history = [91; 12];
        app.game.history_at = 7;
        app.auto_choice = 5;
        app.loss_choice = 2;
        app.win_choice = 4;
        app.volume = 1;
        let record = save::encode(&app);
        assert_eq!(&record[368..376], b"REELMV01");
        assert_eq!(record[401], 1);
        assert_eq!(&record[STAKE..STAKE + 2], b"BT");
        assert_eq!(
            u32::from_le_bytes(record[STAKE + 2..408].try_into().unwrap()),
            amount
        );
        assert_eq!(&record[408..416], b"AUTOPL01");
        assert_eq!(&record[420..428], b"VSDUEL01");
        let restored = save::decode(&record, 50_000).unwrap();
        assert_eq!(restored.game.bet_index, index);
        assert_eq!(restored.game.bet(), amount);
        assert_eq!(restored.game.credits, app.game.credits);
        assert_eq!(restored.game.last_win, 71);
        assert_eq!(restored.game.round_win, 1234);
        assert_eq!(restored.game.bonus_win, 999);
        assert_eq!(restored.game.history, app.game.history);
        assert_eq!(restored.game.previous_grid, app.game.previous_grid);
        assert!(restored.game.spin_turbo);
        assert_eq!(
            (
                restored.auto_choice,
                restored.loss_choice,
                restored.win_choice
            ),
            (5, 2, 4)
        );
        assert_eq!(restored.volume, 1);
        assert_eq!(save::encode(&restored), record);
    }
}

#[test]
fn tagged_amount_is_authoritative_even_when_the_stored_index_is_stale_or_invalid() {
    for (index, amount) in BETS.into_iter().enumerate() {
        let mut app = App::new(92);
        app.game.bet_index = index;
        for saved_index in [0, 14, 16, 999, u64::MAX] {
            let mut record = save::encode(&app);
            record[INDEX..INDEX + 8].copy_from_slice(&saved_index.to_le_bytes());
            reseal(&mut record);
            let restored = save::decode(&record, 1000).unwrap();
            assert_eq!(restored.game.bet(), amount);
            assert_eq!(restored.game.bet_index, index);
        }
    }
}

#[test]
fn encoded_legacy_hint_preserves_old_amounts_and_rejects_new_only_stakes_on_downgrade() {
    for (index, amount) in BETS.into_iter().enumerate() {
        let mut app = App::new(593);
        app.game.bet_index = index;
        let mut record = save::encode(&app);
        let hint = u64::from_le_bytes(record[INDEX..INDEX + 8].try_into().unwrap());
        // v0.2.4 ignores BT and uses only its15-item indexed list.
        if let Some(old_index) = LEGACY.iter().position(|&v| v == amount) {
            assert_eq!(hint, old_index as u64);
            assert_eq!(LEGACY[hint as usize], amount);
            record[STAKE..408].fill(0);
            reseal(&mut record);
            assert_eq!(save::decode(&record, 0).unwrap().game.bet(), amount);
        } else {
            assert_eq!(hint, LEGACY.len() as u64);
            assert!(LEGACY.get(hint as usize).is_none());
            record[STAKE..408].fill(0);
            reseal(&mut record);
            assert!(save::decode(&record, 0).is_none());
        }
    }
}

#[test]
fn unsupported_amounts_and_malformed_nonzero_tails_never_fall_back_to_an_index() {
    let app = App::new(42);
    for amount in [0u32, 1, 25, 799, 801, 2499, 2501, u32::MAX] {
        let mut record = save::encode(&app);
        record[STAKE + 2..408].copy_from_slice(&amount.to_le_bytes());
        reseal(&mut record);
        assert!(save::decode(&record, 0).is_none(), "unknown stake {amount}");
    }
    for tail in [
        *b"BX\xc8\0\0\0",
        *b"\0T\xc8\0\0\0",
        *b"B\0\xc8\0\0\0",
        *b"\0\0\xc8\0\0\0",
        [0, 0, 0, 0, 0, 1],
    ] {
        let mut record = save::encode(&app);
        record[STAKE..408].copy_from_slice(&tail);
        reseal(&mut record);
        assert!(save::decode(&record, 0).is_none());
    }
    for invalid in [15u64, 16, 999, 0x1_0000_0007, u64::MAX] {
        let mut record = legacy_record(7);
        record[INDEX..INDEX + 8].copy_from_slice(&invalid.to_le_bytes());
        reseal(&mut record);
        assert!(save::decode(&record, 0).is_none(), "legacy index {invalid}");
    }
}

#[test]
fn stake_extension_changes_are_durable_checkpoints() {
    let before = save::encode(&App::new(16));
    let mut after = before;
    after[STAKE + 2..408].copy_from_slice(&800u32.to_le_bytes());
    reseal(&mut after);
    assert_eq!(save::decode(&after, 0).unwrap().game.bet(), 800);
    assert!(!save::same_checkpoint(&before, &after));
}

#[test]
fn summary_exit_updates_base_win_without_settling_or_recording_the_round_twice() {
    for mode in [Mode::Train, Mode::Duel, Mode::Showdown] {
        let mut app = App::new(765);
        let g = &mut app.game;
        g.mode = mode;
        g.phase = Phase::Award;
        g.remaining = 0;
        g.round_win = 12_345;
        g.bonus_win = 11_111;
        g.last_win = 0; // A losing final free spin must not erase the full round.
        g.credits = 876_543;
        g.history = [27; 12];
        g.history_at = 3;
        let rng = (g.rng, g.visual_rng);
        assert!(g.activate(6000));
        assert_eq!(g.phase, Phase::Summary);
        assert_eq!(g.history_at, 4);
        assert_eq!(g.history[3], 12_345);
        let history = g.history;
        assert!(g.activate(6100));
        assert_eq!((g.mode, g.phase), (Mode::Base, Phase::Ready));
        assert_eq!(g.last_win, 12_345);
        assert_eq!(
            (g.round_win, g.bonus_win, g.credits),
            (12_345, 11_111, 876_543)
        );
        assert_eq!(g.history_at, 4);
        assert_eq!(g.history, history);
        assert_eq!((g.rng, g.visual_rng), rng);
        let restored = save::decode(&save::encode(&app), 8000).unwrap();
        assert_eq!(
            (restored.game.last_win, restored.game.credits),
            (12_345, 876_543)
        );
        assert_eq!(restored.game.history, history);
    }
}

#[test]
fn summary_aggregate_reaches_only_the_base_win_value_on_the_hud() {
    fn hud(app: &App) -> Box<[u16; PIXELS]> {
        let mut out: Box<[u16; PIXELS]> =
            vec![0x1274; PIXELS].into_boxed_slice().try_into().unwrap();
        Canvas {
            pixels: &mut out,
            data: DATA,
            sprites: None,
        }
        .draw_hud(app);
        out
    }
    let mut app = App::new(7);
    app.game.mode = Mode::Collect;
    app.game.phase = Phase::Summary;
    app.game.round_win = 12_345;
    app.game.last_win = 0;
    app.game.bonus_win = 11_111;
    app.game.activate(9000);
    assert_eq!(app.game.last_win, 12_345);
    let actual = hud(&app);
    app.game.last_win = 0;
    let stale = hud(&app);
    let mut changed = 0;
    for (i, (&a, &b)) in actual.iter().zip(stale.iter()).enumerate() {
        if a != b {
            changed += 1;
            // v0.2.16 moved WIN left to leave room for the original autoplay icon.
            assert!((246..329).contains(&(i % W)) && (409..430).contains(&(i / W)));
        }
    }
    assert!(changed > 0);
}

#[test]
fn new_stakes_select_and_debit_normally_without_changing_the_outcome_stream() {
    let mut normal = Game::new(981);
    let mut eight = normal.clone();
    let mut twenty_five = normal.clone();
    eight.bet_index = index_of(500);
    twenty_five.bet_index = index_of(2000);
    let rng = (normal.rng, normal.visual_rng);
    eight.change_bet(1);
    twenty_five.change_bet(1);
    assert_eq!((eight.bet(), twenty_five.bet()), (800, 2500));
    assert_eq!((eight.rng, eight.visual_rng), rng);
    assert_eq!((twenty_five.rng, twenty_five.visual_rng), rng);
    let credits = normal.credits;
    assert!(normal.spin(1000));
    assert!(eight.spin(1000));
    assert!(twenty_five.spin(1000));
    assert_eq!(
        (normal.credits, eight.credits, twenty_five.credits),
        (credits - 200, credits - 800, credits - 2500)
    );
    assert_eq!(normal.grid, eight.grid);
    assert_eq!(normal.grid, twenty_five.grid);
    assert_eq!(normal.rng, eight.rng);
    assert_eq!(normal.rng, twenty_five.rng);
}

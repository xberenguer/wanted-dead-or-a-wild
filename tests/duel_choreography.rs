use wanted_round::{
    app::App,
    duel::{self, Duel, Sequence},
    game::{BLANK, Cue, Game, Phase, VS, WILD},
    save,
};

fn action(column: u8, row: u8, bottom_wins: bool) -> Duel {
    Duel {
        column,
        row,
        bottom_wins,
        winner: 25,
        loser: 3,
    }
}
fn triggered(columns: &[usize], turbo: bool) -> Game {
    let mut g = Game::new(123);
    g.grid = [[BLANK; 5]; 5];
    g.grid[0] = [1, 1, 1, 1, 1];
    for &c in columns {
        g.grid[(c + 1) % 5][c] = VS;
    }
    g.phase = Phase::Spin;
    g.turbo = turbo;
    g.tick(3000);
    assert_eq!(g.phase, Phase::Duel);
    while g.take_cue().is_some() {}
    g
}

#[test]
fn exact_authored_events_and_final_pose_on_both_winner_sides() {
    for bottom in [false, true] {
        let d = action(2, 4, bottom);
        let mut s = Sequence::new(&[d], false, 100);
        assert_eq!(s.started(), &[d]);
        let delivered_ms = 100 + d.shot_us().div_ceil(1000);
        assert!(!s.tick(delivered_ms - 1, false).shot);
        let e = s.tick(delivered_ms, false);
        assert!(e.shot && e.normal_shot);
        assert!(!s.tick(4333, false).skull);
        assert!(s.tick(4334, false).skull);
        assert!(!s.tick(4733, false).finished);
        assert!(s.tick(4734, false).finished);
        assert_eq!(s.progress_at(99_000), duel::DURATION_US);
        assert_eq!(s.started(), &[d]);
        assert_eq!(s.mask(), 4);
        assert_eq!(s.tick(100_000, false), Default::default());
    }
}

#[test]
fn clicks_accelerate_current_progress_and_next_action_resets_its_rate() {
    let mut s = Sequence::new(&[action(0, 0, true), action(4, 4, false)], false, 0);
    s.tick(1000, false);
    s.accelerate();
    assert_eq!(s.source_us, 1_000_000);
    assert_eq!(s.progress_at(1001), 1_500_000);
    assert!(!s.tick(1003, false).shot);
    let e = s.tick(1004, false);
    assert!(e.shot && !e.normal_shot);
    let e = s.tick(1008, false);
    assert!(e.next && !e.finished && !e.skull);
    assert_eq!((s.completed, s.rate, s.source_us), (1, 1, 0));
    assert_eq!(s.started().len(), 2);
    assert_eq!(s.progress_at(1009), 1000);
}

#[test]
fn all_five_initially_force_normal_even_in_turbo_and_keep_actual_rows() {
    let mut five = triggered(&[0, 1, 2, 3, 4], true);
    assert_eq!(five.duels.rate, 1);
    assert_eq!(five.duels.count, 5);
    assert_eq!(five.duels.started().len(), 1);
    for (c, d) in five.duels.actions.iter().enumerate() {
        assert_eq!((d.column, d.row), (c as u8, ((c + 1) % 5) as u8));
    }
    five.tick(7634);
    assert_eq!((five.duels.completed, five.duels.rate), (1, 1));
    let one = triggered(&[2], true);
    assert_eq!(one.duels.rate, 5);
}

#[test]
fn landed_grid_is_retained_while_evaluation_expands_and_held_overlay_fades_during_next_spin() {
    let mut g = triggered(&[1, 3], false);
    let landed = g.grid;
    let before = g.credits;
    g.tick(7634);
    assert_eq!(g.phase, Phase::Duel);
    assert_eq!(g.duels.completed, 1);
    g.tick(12268);
    assert_eq!(g.phase, Phase::Award);
    assert_eq!(g.grid, landed);
    let mut expanded = landed;
    for row in &mut expanded {
        row[1] = WILD;
        row[3] = WILD;
    }
    let expected = wanted_round::game::evaluate(&expanded, &g.mults, g.bet(), 1);
    assert_eq!(g.last_win, expected.total);
    assert_eq!(g.credits, before + expected.total);
    assert_eq!(g.duels.started().len(), 2);
    g.activate(13000);
    assert_eq!(g.phase, Phase::Ready);
    assert!(g.spin(14000));
    assert_eq!(g.previous_grid, landed);
    assert_eq!(g.duels.count, 0);
    assert_eq!(g.outgoing_duels.sequence.count, 2);
    assert_eq!(g.outgoing_duels.alpha(14000), 255);
    assert_eq!(g.outgoing_duels.alpha(14100), 127);
    assert_eq!(g.outgoing_duels.alpha(14200), 0);
    assert_eq!(g.phase, Phase::Spin);
}

#[test]
fn presentation_rng_is_independent_and_tap_emits_cancel_without_skipping_endpoint() {
    let mut a = triggered(&[2], false);
    let mut b = a.clone();
    a.tick(4000);
    b.tick(4000);
    let rng = a.rng;
    assert!(a.activate(4000));
    assert_eq!(a.phase, Phase::Duel);
    assert_eq!(a.duels.source_us, 1_000_000);
    assert_eq!(a.duels.rate, 500);
    assert_eq!(a.take_cue(), Some(Cue::DuelCancel));
    assert_eq!(a.rng, rng);
    a.tick(4008);
    assert_eq!(a.phase, Phase::Award);
    assert_eq!(a.random(1000), b.random(1000));
}

#[test]
fn save_retains_rows_sides_authored_progress_and_landed_grid_without_autoplay() {
    let mut a = App::new(8);
    a.game = triggered(&[0, 2, 4], false);
    a.game.tick(7634);
    a.game.tick(8634);
    a.game.activate(8634);
    a.volume = 1;
    let saved = save::encode(&a);
    let loaded = save::decode(&saved, 90_000).unwrap();
    assert_eq!(loaded.game.duels.actions, a.game.duels.actions);
    assert_eq!(loaded.game.duels.source_us, a.game.duels.source_us);
    assert_eq!(loaded.game.duels.rate, 500);
    assert_eq!(loaded.game.duels.completed, 1);
    assert_eq!(loaded.game.duels.progress_at(90_001), 1_500_000);
    assert_eq!(loaded.game.grid, a.game.grid);
    assert_eq!((loaded.volume, loaded.auto), (1, 0));
    a.game.tick(8635);
    assert_ne!(saved, save::encode(&a));
    assert!(save::same_checkpoint(&saved, &save::encode(&a)));
    a.volume = 2;
    assert!(!save::same_checkpoint(&saved, &save::encode(&a)));
}

fn checksum(record: &mut [u8; save::SIZE]) {
    let crc = save::crc(&record[..save::SIZE - 4]);
    record[save::SIZE - 4..].copy_from_slice(&crc.to_le_bytes());
}
#[test]
fn legacy_active_duel_recovers_real_row_but_legacy_expanded_award_never_invents_one() {
    let mut a = App::new(15);
    a.game = triggered(&[3], false);
    let mut record = save::encode(&a);
    record[420..508].fill(0);
    checksum(&mut record);
    let replay = save::decode(&record, 20_000).unwrap();
    assert_eq!(replay.game.duels.count, 1);
    assert_eq!(
        (
            replay.game.duels.actions[0].column,
            replay.game.duels.actions[0].row
        ),
        (3, 4)
    );
    assert_eq!(replay.game.rng, a.game.rng);
    a.game.tick(7634);
    for row in &mut a.game.grid {
        row[3] = WILD;
    }
    let mut record = save::encode(&a);
    record[420..508].fill(0);
    checksum(&mut record);
    let old_award = save::decode(&record, 30_000).unwrap();
    assert_eq!(old_award.game.phase, Phase::Award);
    assert_eq!(old_award.game.duels.count, 0);
    assert_eq!(old_award.game.credits, a.game.credits);
    assert_eq!(old_award.game.grid, a.game.grid);
}
#[test]
fn corrupted_visual_extension_is_rejected_even_with_recomputed_record_crc() {
    let mut a = App::new(11);
    a.game = triggered(&[0, 2], false);
    let record = save::encode(&a);
    for (offset, value) in [(436, 6), (437, 3), (438, 0), (444, 255), (445, 255)] {
        let mut bad = record;
        bad[offset] = value;
        checksum(&mut bad);
        assert!(save::decode(&bad, 1000).is_none(), "offset {offset}");
    }
    let mut duplicate = record;
    duplicate[445] = duplicate[444];
    checksum(&mut duplicate);
    assert!(save::decode(&duplicate, 1000).is_none());
}

#[test]
fn animation_updates_do_not_request_flash_erases_but_awards_and_settings_do() {
    let mut a = App::new(24);
    a.game = triggered(&[0, 2, 4], false);
    let entry = save::encode(&a);
    a.game.tick(7634); // First completed body; next action, no monetary change.
    assert_eq!(a.game.duels.completed, 1);
    assert!(save::same_checkpoint(&entry, &save::encode(&a)));
    a.game.activate(8000); // Accelerate current action, preserving exact source time.
    assert!(save::same_checkpoint(&entry, &save::encode(&a)));
    let exact = save::decode(&save::encode(&a), 90000).unwrap();
    assert_eq!(exact.game.duels.completed, 1);
    assert_eq!(exact.game.duels.rate, 500);
    let original_volume = a.volume;
    a.volume = original_volume + 1;
    assert!(!save::same_checkpoint(&entry, &save::encode(&a)));
    a.volume = original_volume;
    a.game.tick(8010);
    a.game.tick(13000);
    assert_eq!(a.game.phase, Phase::Award);
    assert!(!save::same_checkpoint(&entry, &save::encode(&a)));
}

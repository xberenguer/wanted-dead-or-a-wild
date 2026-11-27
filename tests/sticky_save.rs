use wanted_round::{
    app::App,
    game::{Mode, Phase, WILD},
    save,
    sticky_presentation::{COMPACT_PHASE_ERROR_SECONDS, GRID_MASK},
};

fn train() -> App {
    let mut app = App::new(784);
    app.game.mode = Mode::Train;
    app.game.phase = Phase::Ready;
    app.game.sticky = 3;
    app.game.grid[0][0] = WILD;
    app.game.grid[0][1] = WILD;
    app.game.credits = 918_273;
    app.game.last_win = 700;
    app.game.round_win = 1200;
    app.game.bonus_win = 1000;
    app
}
fn stamp(bytes: &mut [u8; save::SIZE]) {
    let crc = save::crc(&bytes[..508]);
    bytes[508..].copy_from_slice(&crc.to_le_bytes());
}
#[test]
fn all_cells_retain_displayed_frames_and_exact_global_delta_without_repaying_awards() {
    let mut app = train();
    for _ in 0..12 {
        app.advance_effects(0.029).unwrap();
    }
    app.game.sticky = GRID_MASK;
    for _ in 0..17 {
        app.advance_effects(0.037).unwrap();
    }
    let source = app.sticky_clocks.snapshot();
    let encoded = save::encode(&app);
    let restored = save::decode(&encoded, 50_000).unwrap();
    assert_eq!(
        restored.effect_timer.dt().to_bits(),
        app.effect_timer.dt().to_bits()
    );
    assert_eq!(
        restored.sticky_clocks.draws().collect::<Vec<_>>(),
        app.sticky_clocks.draws().collect::<Vec<_>>()
    );
    let actual = restored.sticky_clocks.snapshot();
    for (before, after) in source.cells.into_iter().zip(actual.cells) {
        let (before, after) = (before.unwrap(), after.unwrap());
        assert!(
            (before.clip_remaining - after.clip_remaining).abs()
                <= COMPACT_PHASE_ERROR_SECONDS + 1e-12
        );
    }
    assert_eq!(
        (
            restored.game.credits,
            restored.game.last_win,
            restored.game.round_win,
            restored.game.bonus_win
        ),
        (918_273, 700, 1200, 1000)
    );
    assert_eq!(restored.game.rng, app.game.rng);
    assert_eq!(save::encode(&restored), encoded);
}
#[test]
fn clock_progress_does_not_write_flash_while_mask_settings_and_phase_still_checkpoint() {
    let mut app = train();
    app.advance_effects(0.025).unwrap();
    let before = save::encode(&app);
    for _ in 0..100 {
        app.advance_effects(0.035).unwrap();
    }
    let animated = save::encode(&app);
    assert_ne!(before, animated);
    assert!(save::same_checkpoint(&before, &animated));
    app.game.sticky |= 1 << 12;
    assert!(!save::same_checkpoint(&animated, &save::encode(&app)));
    app.game.sticky &= !(1 << 12);
    app.volume = 0;
    assert!(!save::same_checkpoint(&animated, &save::encode(&app)));
    app.volume = 10;
    app.game.phase = Phase::Award;
    assert!(!save::same_checkpoint(&animated, &save::encode(&app)));
}
#[test]
fn old_zero_tails_upgrade_without_changing_stakes_outcomes_or_quiet_settings() {
    let mut app = train();
    app.volume = 1;
    let mut old = save::encode(&app);
    old[357..368].fill(0);
    old[450..508].fill(0);
    stamp(&mut old);
    let mut restored = save::decode(&old, 4000).unwrap();
    assert_eq!(restored.game.bet(), 200);
    assert_eq!(restored.volume, 1);
    assert_eq!(restored.sticky_clocks.pending_mask(), 3);
    assert_eq!(restored.sticky_clocks.draw_mask(), 0);
    for _ in 0..12 {
        restored.advance_effects(1. / 30.).unwrap();
    }
    assert_eq!(restored.sticky_clocks.draw_mask(), 3);
    assert_eq!(restored.game.credits, 918_273);
}
#[test]
fn encoding_a_new_mask_queues_only_new_cells_without_advancing_live_clocks() {
    let mut app = train();
    for _ in 0..20 {
        app.advance_effects(0.03).unwrap();
    }
    let before = app.sticky_clocks.compact_snapshot();
    app.game.sticky |= 1 << 24;
    let restored = save::decode(&save::encode(&app), 5000).unwrap();
    assert_eq!(
        &restored.sticky_clocks.compact_snapshot()[..48],
        &before[..48]
    );
    assert_eq!(restored.sticky_clocks.pending_mask(), 1 << 24);
    assert_eq!(app.sticky_clocks.mask(), 3, "serialization is read-only");
}
#[test]
fn malformed_timer_and_sticky_extensions_are_rejected_even_with_valid_crc() {
    let record = save::encode(&train());
    for value in [f64::NAN, f64::INFINITY, -0.1, 0.5, 1.] {
        let mut b = record;
        b[360..368].copy_from_slice(&value.to_le_bytes());
        stamp(&mut b);
        assert!(save::decode(&b, 0).is_none());
    }
    for at in [357, 358, 359, 450, 455, 457, 507] {
        let mut b = record;
        b[at] ^= 0xff;
        stamp(&mut b);
        assert!(save::decode(&b, 0).is_none(), "byte{at}");
    }
    let mut bad_phase = record;
    bad_phase[460..462].copy_from_slice(&0xc000u16.to_le_bytes());
    stamp(&mut bad_phase);
    assert!(save::decode(&bad_phase, 0).is_none());
}
#[test]
fn mode_exit_clears_sticky_visuals_and_cannot_keep_a_stale_tail_on_the_next_feature() {
    let mut app = train();
    for _ in 0..8 {
        app.advance_effects(0.04).unwrap();
    }
    app.game.mode = Mode::Base;
    app.game.sticky = 0;
    let restored = save::decode(&save::encode(&app), 5000).unwrap();
    assert_eq!(restored.sticky_clocks.mask(), 0);
    assert_eq!(restored.sticky_clocks.draw_mask(), 0);
    assert_eq!(restored.sticky_clocks.mode(), Mode::Base);
}

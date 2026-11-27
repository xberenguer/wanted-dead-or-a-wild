use wanted_round::{game::Mode, sticky_presentation::*, win_presentation::TileSnapshot};
fn double(bytes: &[u8], at: &mut usize) -> f64 {
    let value = f64::from_le_bytes(bytes[*at..*at + 8].try_into().unwrap());
    *at += 8;
    value
}
fn dword(bytes: &[u8], at: &mut usize) -> u32 {
    let value = u32::from_le_bytes(bytes[*at..*at + 4].try_into().unwrap());
    *at += 4;
    value
}
fn compare(a: StickySnapshot, b: StickySnapshot) {
    assert_eq!((a.mode, a.mask), (b.mode, b.mask));
    for (a, b) in a.cells.into_iter().zip(b.cells) {
        assert_eq!(a.is_some(), b.is_some());
        if let (Some(a), Some(b)) = (a, b) {
            assert_eq!(
                (a.frames, a.fps, a.looping, a.active, a.displayed, a.loops),
                (b.frames, b.fps, b.looping, b.active, b.displayed, b.loops)
            );
            assert_eq!(a.delay_remaining.to_bits(), b.delay_remaining.to_bits());
            assert_eq!(a.clip_remaining.to_bits(), b.clip_remaining.to_bits());
        }
    }
}
fn clock() -> StickyClocks {
    let mut c = StickyClocks::new();
    c.sync(1, Mode::Train).unwrap();
    c
}
#[test]
fn source_timer_matches_six_literal_original_js_traces_and_exact_native_dt_resume() {
    let bytes = include_bytes!("fixtures/winfx/source-timer.bin");
    let mut at = 0;
    assert_eq!(dword(bytes, &mut at), 6);
    let mut samples = 0;
    for case in 0..6 {
        let mut timer = SourceTimer::new();
        let count = dword(bytes, &mut at);
        for sample in 0..count {
            let elapsed = double(bytes, &mut at);
            let expected = double(bytes, &mut at);
            let dt = timer.elapsed(elapsed).unwrap();
            assert!(
                (dt - expected).abs() < 1e-15,
                "case{case} sample{sample}: {dt} vs{expected}"
            );
            timer = SourceTimer::restore(timer.snapshot()).unwrap();
            samples += 1;
        }
    }
    assert_eq!(samples, 378);
    assert_eq!(at, bytes.len());
}
#[test]
fn unchanged_cells_survive_spin_sync_while_new_removed_and_readded_cells_keep_own_births() {
    let mut c = clock();
    c.advance_once(0.15).unwrap();
    let old = c.snapshot().cells[0].unwrap();
    for _ in 0..50 {
        assert_eq!(c.sync(1, Mode::Train).unwrap(), MaskChanges::default());
    }
    assert_eq!(
        c.snapshot().cells[0].unwrap().clip_remaining,
        old.clip_remaining
    );
    assert_eq!(
        c.sync(1 | (1 << 24), Mode::Train).unwrap(),
        MaskChanges {
            added: 1 << 24,
            removed: 0
        }
    );
    assert_eq!(c.draw_mask(), 1);
    assert_eq!(c.pending_mask(), 1 << 24);
    assert_eq!(c.active_mask(), 1);
    assert_eq!(
        c.snapshot().cells[0].unwrap().clip_remaining,
        old.clip_remaining
    );
    c.advance_once(0.04).unwrap();
    assert_eq!(c.pending_mask(), 1 << 24);
    c.sync(1 << 24, Mode::Train).unwrap();
    assert_eq!(c.mask(), 1 << 24);
    assert_eq!(c.frame(0, 0), None);
    c.sync(1 | (1 << 24), Mode::Train).unwrap();
    let new = c.snapshot().cells[0].unwrap();
    assert_eq!(new.delay_remaining, 0.1);
    assert_eq!(new.displayed, None);
    assert_eq!(new.loops, 0);
    c.sync(GRID_MASK, Mode::Base).unwrap();
    assert_eq!(c.mask(), 0);
    assert_eq!(c.draws().count(), 0);
    c.sync(1, Mode::Train).unwrap();
    assert_eq!(c.pending_mask(), 1);
}
#[test]
fn draw_access_never_advances_clocks_and_iteration_preserves_row_major_overlap_order() {
    let mut c = clock();
    c.advance_once(0.2).unwrap();
    c.sync(1 | (1 << 6) | (1 << 17) | (1 << 24), Mode::Train)
        .unwrap();
    let before = c.snapshot();
    for _ in 0..100 {
        let _ = c.draws().collect::<Vec<_>>();
        let _ = c.frame(0, 0);
        let _ = c.active_mask();
        let _ = c.pending_mask();
    }
    compare(before, c.snapshot());
    assert_eq!(
        c.draws().map(|d| (d.row, d.column)).collect::<Vec<_>>(),
        [(0, 0)]
    );
    c.advance_once(0.11).unwrap();
    assert_eq!(
        c.draws().map(|d| (d.row, d.column)).collect::<Vec<_>>(),
        [(0, 0), (1, 1), (3, 2), (4, 4)]
    );
    assert_ne!(c.frame(0, 0), c.frame(1, 1));
    assert_eq!(c.frame(5, 0), None);
    assert_eq!(c.frame(0, 5), None);
    assert_eq!(c.draw_mask(), c.mask());
}
#[test]
fn exact_ram_snapshot_restores_all_individual_accumulators_and_future_frames() {
    let mut a = clock();
    a.advance_once(0.15).unwrap();
    a.sync(0b10101, Mode::Train).unwrap();
    let mut b = StickyClocks::restore(a.snapshot()).unwrap();
    for step in [
        0., 0.016, 0.017, 0.033, 0.05, 0.1, 0.25, 0.37, 0.1, 0.2, 1.1, 0.016, 0.5, 0.34, 0.9,
    ]
    .into_iter()
    .cycle()
    .take(300)
    {
        assert_eq!(a.advance_once(step).unwrap(), b.advance_once(step).unwrap());
        compare(a.snapshot(), b.snapshot());
        b = StickyClocks::restore(b.snapshot()).unwrap();
    }
}
fn snapshot_one(delay: f64, remaining: f64, displayed: Option<u16>) -> StickySnapshot {
    let mut s = clock().snapshot();
    s.cells[0] = Some(TileSnapshot {
        frames: 25,
        fps: 30,
        looping: true,
        delay_remaining: delay,
        clip_remaining: remaining,
        active: true,
        displayed,
        loops: 107,
    });
    s
}
#[test]
fn compact_codec_retains_every_displayed_frame_and_declares_bounded_phase_and_delay_error() {
    assert_eq!(COMPACT_BYTES, 50);
    for frame in 0..25 {
        for fraction in [0.001, 0.25, 0.5, 0.999] {
            let remaining = STICKY_DURATION_SECONDS * (1. - (f64::from(frame) + fraction) / 25.);
            let c = StickyClocks::restore(snapshot_one(0., remaining, Some(frame))).unwrap();
            let restored =
                StickyClocks::restore_compact(1, Mode::Train, &c.compact_snapshot()).unwrap();
            let actual = restored.snapshot().cells[0].unwrap();
            assert_eq!(actual.displayed, Some(frame));
            assert_eq!(actual.loops, 0);
            assert!(
                (actual.clip_remaining - remaining).abs() <= COMPACT_PHASE_ERROR_SECONDS + 1e-15
            );
        }
    }
    for delay in [0., 1e-9, 1e-6, 0.000003, 0.05, 0.099999999, 0.1] {
        let c = StickyClocks::restore(snapshot_one(delay, STICKY_DURATION_SECONDS, None)).unwrap();
        let r = StickyClocks::restore_compact(1, Mode::Train, &c.compact_snapshot())
            .unwrap()
            .snapshot()
            .cells[0]
            .unwrap();
        assert_eq!(r.displayed, None);
        assert!((r.delay_remaining - delay).abs() <= COMPACT_DELAY_ERROR_SECONDS + 1e-15);
    }
    let mut all = StickyClocks::new();
    all.sync(GRID_MASK, Mode::Train).unwrap();
    all.advance_once(0.34).unwrap();
    let r = StickyClocks::restore_compact(GRID_MASK, Mode::Train, &all.compact_snapshot()).unwrap();
    assert_eq!(
        all.draws().collect::<Vec<_>>(),
        r.draws().collect::<Vec<_>>()
    );
}
#[test]
fn compact_codec_preserves_the_held_last_frame_when_the_source_loop_discards_overshoot() {
    let mut c = clock();
    c.advance_once(1.1).unwrap();
    let before = c.snapshot().cells[0].unwrap();
    assert_eq!(before.displayed, Some(24));
    assert_eq!(before.clip_remaining, STICKY_DURATION_SECONDS);
    assert_eq!(before.loops, 1);
    let mut r = StickyClocks::restore_compact(1, Mode::Train, &c.compact_snapshot()).unwrap();
    assert_eq!(r.frame(0, 0), Some(24));
    assert_eq!(
        r.snapshot().cells[0].unwrap().clip_remaining,
        STICKY_DURATION_SECONDS
    );
    c.advance_once(0.).unwrap();
    r.advance_once(0.).unwrap();
    assert_eq!(c.frame(0, 0), Some(0));
    assert_eq!(c.frame(0, 0), r.frame(0, 0));
}
#[test]
fn invalid_input_and_snapshot_encodings_are_rejected_without_partial_updates() {
    let mut c = clock();
    let before = c.snapshot();
    for delta in [f64::NAN, f64::INFINITY, -1.] {
        assert!(c.advance_once(delta).is_err());
        compare(before, c.snapshot());
    }
    assert!(c.sync(1 << 25, Mode::Train).is_err());
    compare(before, c.snapshot());
    let mut timer = SourceTimer::new();
    let old = timer.snapshot();
    for delta in [f64::NAN, f64::INFINITY, -1.] {
        assert!(timer.elapsed(delta).is_err());
        assert_eq!(timer.snapshot(), old);
    }
    for state in [f64::NAN, f64::INFINITY, -0.1, 0.5, 1.] {
        assert!(SourceTimer::restore(state).is_err());
    }
    for word in [1u16, 0xc000, 0x8000 | (25 << 9), 0x8000 | (10 << 9) | 511] {
        let mut b = [0; COMPACT_BYTES];
        b[..2].copy_from_slice(&word.to_le_bytes());
        assert!(
            StickyClocks::restore_compact(1, Mode::Train, &b).is_err(),
            "word{word:x}"
        );
    }
    let bytes = c.compact_snapshot();
    assert!(StickyClocks::restore_compact(0, Mode::Train, &bytes).is_err());
    assert!(StickyClocks::restore_compact(1, Mode::Base, &bytes).is_err());
    assert!(StickyClocks::restore_compact(1 << 25, Mode::Train, &[0; COMPACT_BYTES]).is_err());
    for field in 0..7 {
        let mut s = c.snapshot();
        let t = s.cells[0].as_mut().unwrap();
        match field {
            0 => t.frames = 24,
            1 => t.fps = 35,
            2 => t.looping = false,
            3 => t.active = false,
            4 => t.delay_remaining = -1.,
            5 => t.clip_remaining = f64::NAN,
            _ => t.displayed = Some(25),
        }
        assert!(StickyClocks::restore(s).is_err(), "field{field}");
    }
}

#[test]
fn compact_roundtrips_natural_jittered_cadences_and_changing_masks_without_invalid_phase_words() {
    let mut clocks = StickyClocks::new();
    let mut timer = SourceTimer::new();
    let mut rng = 0x81a2_3c55u32;
    for tick in 0..2500 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        if tick % 13 == 0 {
            clocks
                .sync(
                    rng & GRID_MASK,
                    if tick % 311 == 0 {
                        Mode::Base
                    } else {
                        Mode::Train
                    },
                )
                .unwrap();
        }
        let wall = if tick % 127 == 0 {
            3.
        } else {
            f64::from(rng % 90000) / 1_000_000.
        };
        clocks.advance_once(timer.elapsed(wall).unwrap()).unwrap();
        let restored =
            StickyClocks::restore_compact(clocks.mask(), clocks.mode(), &clocks.compact_snapshot())
                .unwrap();
        assert_eq!(
            clocks.draws().collect::<Vec<_>>(),
            restored.draws().collect::<Vec<_>>(),
            "tick{tick}"
        );
        for (original, decoded) in clocks
            .snapshot()
            .cells
            .into_iter()
            .zip(restored.snapshot().cells)
        {
            if let (Some(original), Some(decoded)) = (original, decoded) {
                assert!(
                    (original.delay_remaining - decoded.delay_remaining).abs()
                        <= COMPACT_DELAY_ERROR_SECONDS + 1e-15
                );
                assert!(
                    (original.clip_remaining - decoded.clip_remaining).abs()
                        <= COMPACT_PHASE_ERROR_SECONDS + 1e-15
                );
            }
        }
    }
}

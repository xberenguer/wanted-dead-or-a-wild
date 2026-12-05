//! Actual firmware owner over genuine public funding/spin input. No forced result.
#[path = "../firmware/src/reel_owner.rs"]
mod owner;
use wanted_round::{
    app::App,
    game::{Mode, Phase},
    reel_objects::{Provenance, Registration},
    vs_renderer::Placements,
};
#[test]
fn firmware_owner_keeps_base_vs_live_through_next_spin_and_falls_back_on_unknown_scene() {
    let mut app = App::fresh_boot(2, None);
    assert!(app.open_credits(0));
    for _ in 0..5 {
        app.large_button(false, 0);
    }
    for _ in 0..6 {
        app.small_button(false, 0);
    }
    app.large_button(false, 0);
    let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    });
    let mut arena = Box::<owner::Arena>::new_uninit();
    let mut reels = owner::Owner::initialize(
        &mut arena,
        &app,
        0,
        &regs,
        Provenance::NativePolicy {
            sha256: owner::POLICY_SHA256,
        },
    )
    .unwrap();
    assert_eq!(reels.targets().registered_count(), 85);
    assert!(reels.targets().eager_updates >= 25);
    assert_eq!(reels.targets().last_error, None);
    app.large_button(false, 100);
    reels.observe(&app);
    let mut now = 100;
    let mut duel_seen = false;
    for tick in 1..=1000 {
        now = 100 + tick * 33;
        app.tick(now);
        reels.observe(&app);
        reels.update(&app, now);
        assert!(reels.usable(), "{:?}", reels.last_error);
        if app.game.phase == Phase::Duel {
            duel_seen = true;
            assert!(reels.retained_vs(&app.game));
            let p = reels.bodies(&app.game).placement(false, 0).unwrap();
            assert_eq!((p.dx, p.dy), (0, 0));
        }
        if app.game.phase == Phase::Award {
            break;
        }
    }
    assert!(duel_seen);
    assert_eq!(app.game.pending, Mode::Base);
    app.large_button(false, now + 1);
    reels.observe(&app);
    app.large_button(false, now + 2);
    reels.observe(&app);
    let mut translated = false;
    let mut detached = false;
    for step in 1..=65 {
        let at = now + 2 + step * 25;
        app.tick(at);
        reels.observe(&app);
        reels.update(&app, at);
        assert!(reels.usable(), "{:?}", reels.last_error);
        match reels.bodies(&app.game).placement(true, 0) {
            Some(p) => translated |= p.dx != 0 || p.dy != 0,
            None => detached = true,
        }
    }
    assert!(translated && detached);
    assert_eq!(reels.faults, 0);
    app.game.mode = Mode::Collect;
    reels.observe(&app);
    assert!(!reels.usable());
    assert!(!reels.retained_vs(&app.game));
    let p = reels.bodies(&app.game).placement(false, 0).unwrap();
    assert_eq!((p.dx, p.dy), (0, 0));
    reels.observe(&app);
    assert_eq!(reels.faults, 1, "fault is latched without reseeding");
}

#[test]
fn firmware_draw_input_retains_actor_sequence_after_bonus_model_reset() {
    let mut app = App::fresh_boot(2, None);
    assert!(app.open_credits(0));
    for _ in 0..5 {
        app.large_button(false, 0);
    }
    for _ in 0..6 {
        app.small_button(false, 0);
    }
    app.large_button(false, 0);
    let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    });
    let mut arena = Box::<owner::Arena>::new_uninit();
    let mut reels = owner::Owner::initialize(
        &mut arena,
        &app,
        0,
        &regs,
        Provenance::NativePolicy {
            sha256: owner::POLICY_SHA256,
        },
    )
    .unwrap();
    app.large_button(false, 100);
    reels.observe(&app);
    let mut now = 100;
    while app.game.phase != Phase::Award {
        now += 33;
        app.tick(now);
        reels.observe(&app);
        reels.update(&app, now);
        assert!(reels.usable(), "{:?}", reels.last_error);
        assert!(now < 100000);
    }
    assert!(app.game.duels.count > 0);
    let old = app.game.duels;
    app.large_button(false, now + 1);
    reels.observe(&app);
    assert!(app.game.buy(Mode::Duel, now + 2));
    reels.observe(&app);
    app.large_button(false, now + 3);
    reels.observe(&app);
    assert_eq!(app.game.duels.count, 0);
    assert_eq!(*reels.sequences(&app.game).0, old);
    assert!(reels.retained_vs(&app.game));
    assert!(reels.bodies(&app.game).placement(false, 0).is_some());
    app.large_button(false, now + 4);
    reels.observe(&app);
    assert_eq!(reels.sequences(&app.game).1.sequence, old);
    assert_eq!(app.game.outgoing_duels.sequence.count, 0);
    for step in 1..=8 {
        let at = now + 4 + step * 25;
        app.tick(at);
        reels.observe(&app);
        reels.update(&app, at);
        assert!(reels.usable(), "{:?}", reels.last_error);
    }
    assert!(!reels.retained_vs(&app.game));
    assert_eq!(reels.faults, 0);
}

#[test]
fn genuine_duel_feature_keeps_retained_backings_and_bodies_attached_during_result_entry() {
    let mut summaries = 0;
    let mut final_vs = 0;
    // Recorded diagnostic seeds include zero, one and two final VS bodies.
    for seed in [2, 17, 20] {
        let mut app = App::new(seed);
        app.game.credits = 1_000_000;
        let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
            kind: kind as u8,
            preallocate: 5,
        });
        let mut arena = Box::<owner::Arena>::new_uninit();
        let mut reels = owner::Owner::initialize(
            &mut arena,
            &app,
            0,
            &regs,
            Provenance::NativePolicy {
                sha256: owner::POLICY_SHA256,
            },
        )
        .unwrap();
        app.small_button(true, 0);
        reels.observe(&app);
        app.small_button(false, 0);
        reels.observe(&app);
        for now in 1..=3 {
            app.large_button(false, now);
            reels.observe(&app);
        }
        assert_eq!(app.game.mode, Mode::Duel);
        app.large_button(true, 4);
        reels.observe(&app);
        let mut reached = false;
        for now in (25..200000).step_by(25) {
            app.tick(now);
            reels.observe(&app);
            reels.update(&app, now);
            assert!(reels.usable(), "seed{seed} {:?}", reels.last_error);
            if app.game.phase == Phase::Summary {
                summaries += 1;
                let sequence = *reels.sequences(&app.game).0;
                let ledger = wanted_round::save::encode(&app);
                for age in [0, 25, 125, 249] {
                    let at = now + age;
                    app.tick(at);
                    reels.observe(&app);
                    reels.update(&app, at);
                    assert!(reels.usable());
                    assert_eq!(*reels.sequences(&app.game).0, sequence);
                    assert_eq!(wanted_round::save::encode(&app), ledger);
                    if sequence.count > 0 {
                        final_vs += 1;
                        assert!(reels.retained_vs(&app.game));
                        assert!(reels.bodies(&app.game).placement(false, 0).is_some());
                    }
                }
                reached = true;
                break;
            }
        }
        assert!(reached);
    }
    assert_eq!(summaries, 3);
    assert!(
        final_vs > 0,
        "natural fixture must actually include a final VS body"
    );
}

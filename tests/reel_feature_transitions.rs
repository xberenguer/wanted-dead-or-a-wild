//! Genuine offline outcomes and actual public feature purchases. Presentation
//! ownership must survive scenes while the independent Game remains identical.
use wanted_round::{
    app::{AUTO_INFINITE, App, Screen},
    game::{Mode, Phase},
    reel_objects::{Provenance, Registration, Retained},
    reel_vs::{Error, native::Session},
};
fn funded(seed: u64) -> App {
    let mut a = App::fresh_boot(seed, None);assert!(a.open_credits(0));
    for _ in 0..5 {
        a.large_button(false, 0);
    }
    for _ in 0..6 {
        a.small_button(false, 0);
    }
    a.large_button(false, 0);
    assert_eq!(a.screen, Screen::Game);
    assert_eq!(a.game.credits, 500000);
    a
}
fn regs() -> [Registration; 17] {
    core::array::from_fn(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    })
}
#[test]
fn all_three_purchases_finish_and_resume_infinite_paid_play_without_reseeding() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        for seed in [2, 7, 19, 43] {
            let mut app = funded(seed);
            let mut control = app.clone();
            let mut storage = Box::<Retained<768, 17>>::new_uninit();
            let m = Retained::initialize(
                &mut storage,
                &regs(),
                Provenance::NativePolicy { sha256: [3; 32] },
            )
            .unwrap();
            let mut s = Session::<768, 16>::seed(m, &app.game, 0).unwrap();
            let initial = m.freeze_visible();
            assert!(app.game.buy(mode, 1));
            assert!(control.game.buy(mode, 1));
            s.observe(m, &app.game).unwrap();
            assert_eq!(
                initial,
                m.freeze_visible(),
                "entry cannot allocate a new registry"
            );
            app.start_autoplay(AUTO_INFINITE);
            control.start_autoplay(AUTO_INFINITE);
            let mut showdown = false;
            let mut summary = false;
            let mut feature_spins = 0;
            let mut last_token = 0;
            let mut resumed = false;
            let mut exit_snapshot = None;
            for tick in 1..=60000u32 {
                let now = 1 + tick * 33;
                app.tick(now);
                control.tick(now);
                s.observe(m, &app.game).unwrap_or_else(|e| {
                    panic!(
                        "{mode:?} seed{seed} tick{tick} {:?}/{:?}: observe {e:?}",
                        app.game.mode, app.game.phase
                    )
                });
                s.update(m, &app.game, now, tick as u64)
                    .unwrap_or_else(|e| {
                        panic!(
                            "{mode:?} seed{seed} tick{tick} {:?}/{:?}: update {e:?}",
                            app.game.mode, app.game.phase
                        )
                    });
                assert_eq!(
                    app.game, control.game,
                    "presentation cannot change any financial, cue, RNG or history field"
                );
                assert_eq!(app.auto, AUTO_INFINITE);
                showdown |= app.game.mode == Mode::Showdown;
                summary |= app.game.phase == Phase::Summary;
                if s.token() != last_token {
                    assert_eq!(s.token(), last_token + 1);
                    last_token = s.token();
                    if app.game.mode != Mode::Base {
                        feature_spins += 1;
                    }
                }
                if app.game.phase == Phase::Summary && exit_snapshot.is_none() {
                    exit_snapshot = Some((
                        m.freeze_visible(),
                        *s.sequences().0,
                        s.token(),
                        s.element(false, 0),
                    ));
                }
                if app.game.mode == Mode::Base && app.game.phase == Phase::Ready {
                    let (bindings, sequence, token, element) =
                        exit_snapshot.expect("summary must have been observed");
                    assert_eq!(
                        m.freeze_visible(),
                        bindings,
                        "exit rebind preserves actual holder identities"
                    );
                    assert_eq!(
                        *s.sequences().0,
                        sequence,
                        "exit keeps completed actor until next spin"
                    );
                    assert_eq!(s.token(), token);
                    assert_eq!(s.element(false, 0), element);
                    assert_eq!(app.game.duels.count, 0);
                }
                if app.game.mode == Mode::Base && app.game.phase == Phase::Spin {
                    assert!(summary);
                    resumed = true;
                    break;
                }
            }
            assert!(resumed, "{mode:?} seed{seed}: did not resume base");
            assert_eq!(showdown, mode == Mode::Collect);
            assert!(feature_spins >= if mode == Mode::Collect { 6 } else { 10 });
            assert!(s.usable());
        }
    }
}
#[test]
fn completed_base_vs_survives_duel_and_dead_entry_until_next_spin_cleanup() {
    for mode in [Mode::Duel, Mode::Collect] {
        let mut app = funded(2);
        let mut control = app.clone();
        let mut storage = Box::<Retained<768, 17>>::new_uninit();
        let m = Retained::initialize(
            &mut storage,
            &regs(),
            Provenance::NativePolicy { sha256: [4; 32] },
        )
        .unwrap();
        let mut s = Session::<768, 16>::seed(m, &app.game, 0).unwrap();
        app.large_button(false, 100);
        control.large_button(false, 100);
        s.observe(m, &app.game).unwrap();
        let mut now = 100;
        let mut traversal = 0;
        while app.game.phase != Phase::Award {
            now += 33;
            traversal += 1;
            app.tick(now);
            control.tick(now);
            s.observe(m, &app.game).unwrap();
            s.update(m, &app.game, now, traversal).unwrap();
            assert!(now < 100000);
        }
        assert!(app.game.duels.count > 0);
        assert_eq!(app.game.pending, Mode::Base);
        let old = s.element(false, 0).unwrap();
        let old_sequence = *s.sequences().0;
        let action = s.placement(m, false, 0).unwrap().action;
        let object = m
            .grid()
            .at(action.column as usize, action.row as usize)
            .unwrap();
        let rank = m.state(object).unwrap().uid_rank;
        app.large_button(false, now + 1);
        control.large_button(false, now + 1);
        s.observe(m, &app.game).unwrap();
        let bindings = m.freeze_visible();
        let token = s.token();
        assert!(app.game.buy(mode, now + 2));
        assert!(control.game.buy(mode, now + 2));
        s.observe(m, &app.game).unwrap();
        assert_eq!(app.game.duels.count, 0);
        assert_eq!(
            *s.sequences().0,
            old_sequence,
            "actor owns completed overlay after logical model reset"
        );
        assert_eq!(s.element(false, 0), Some(old));
        assert_eq!(m.freeze_visible(), bindings);
        assert_eq!(m.state(object).unwrap().uid_rank, rank);
        app.large_button(false, now + 3);
        control.large_button(false, now + 3);
        s.observe(m, &app.game).unwrap();
        assert!(s.draw_coherent(&app.game));
        assert_eq!(s.token(), token);
        assert!(s.placement(m, false, 0).unwrap().attached);
        assert_eq!(m.freeze_visible(), bindings);
        assert_eq!(m.state(object).unwrap().uid_rank, rank);
        now += 4;
        app.large_button(false, now);
        control.large_button(false, now);
        s.observe(m, &app.game).unwrap();
        assert_eq!(s.token(), token + 1);
        assert_eq!(s.element(true, 0), Some(old));
        assert_eq!(s.sequences().1.sequence, old_sequence);
        assert_eq!(
            app.game.outgoing_duels.sequence.count, 0,
            "logical model no longer holds this history"
        );
        for _ in 0..8 {
            now += 25;
            traversal += 1;
            app.tick(now);
            control.tick(now);
            s.observe(m, &app.game).unwrap();
            s.update(m, &app.game, now, traversal).unwrap();
        }
        assert!(!s.placement(m, true, 0).unwrap().attached);
        assert_eq!(s.sequences().1.sequence.count, 0);
        assert_eq!(app.game, control.game);
    }
}
#[test]
fn unobserved_scene_changes_still_fail_closed_without_reseeding() {
    let mut app = funded(2);
    let mut storage = Box::<Retained<768, 17>>::new_uninit();
    let m = Retained::initialize(
        &mut storage,
        &regs(),
        Provenance::NativePolicy { sha256: [4; 32] },
    )
    .unwrap();
    let mut s = Session::<768, 16>::seed(m, &app.game, 0).unwrap();
    let bindings = m.freeze_visible();
    app.game.mode = Mode::Duel;
    assert_eq!(s.observe(m, &app.game), Err(Error::Unsupported));
    assert_eq!(m.freeze_visible(), bindings);
    assert!(!s.usable());
}

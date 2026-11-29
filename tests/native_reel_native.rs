use retained::{Provenance, Registration, Retained};
use wanted_round::reel_producer::*;
use wanted_round::{
    app::{App, Screen},
    game::{Mode, Phase},
};
fn regs() -> [Registration; 17] {
    core::array::from_fn(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    })
}
fn funded(seed: u64) -> App {
    let mut a = App::fresh_boot(seed, None);assert!(a.open_credits(0));
    // Explicit credit editor setup; each tap increments the selected digit.
    for _ in 0..5 {
        a.large_button(false, 0)
    }
    for _ in 0..6 {
        a.small_button(false, 0)
    }
    a.large_button(false, 0);
    assert_eq!(a.screen, Screen::Game);
    assert_eq!(a.game.credits, 500000);
    a
}
#[test]
fn actual_paid_spin_admission_once_update_and_two_draw_reads_do_not_mutate_rng_or_settlement() {
    let mut successes = 0;
    for seed in 1..=40 {
        let mut app = funded(seed);
        let mut control = funded(seed);
        let mut arena = Box::<Retained<768, 17>>::new_uninit();
        let m = Retained::initialize(
            &mut arena,
            &regs(),
            Provenance::NativePolicy { sha256: [1; 32] },
        )
        .unwrap();
        let mut s = native::NativeSession::seed(m, &app.game, 0, &mut NoHooks).unwrap();
        app.large_button(false, 100);
        control.large_button(false, 100);
        assert_eq!(app.game.credits, 499800);
        s.observe(m, &app.game, &mut NoHooks).unwrap();
        let mut supported = true;
        for n in 1..=120 {
            let now = 100 + n * 33;
            app.tick(now);
            control.tick(now);
            // Several real input observations can occur at the same timestamp. They
            // must not drain deferred callbacks or write any source poses/depths.
            let before = m.freeze_visible();
            s.observe(m, &app.game, &mut NoHooks).unwrap_or_else(|e| {
                assert_eq!(e, Error::Unsupported);
                supported = false;
            });
            if !supported {
                assert!(!s.usable());
                break;
            }
            s.observe(m, &app.game, &mut NoHooks).unwrap();
            assert_eq!(before, m.freeze_visible());
            s.update(m, &app.game, now, n as u64, &mut NoHooks)
                .unwrap_or_else(|e| panic!("seed{seed} n{n} phase{:?}: {e:?}", app.game.phase));
            assert_eq!(
                s.update(m, &app.game, now, n as u64, &mut NoHooks),
                Err(Error::State)
            );
            assert!(s.usable());
            let frozen = m.freeze_visible();
            let updates = m.identity().active_count();
            for _ in 0..2 {
                let seed = m.identity().first_handle().unwrap();
                let mut scratch = [seed; 768];
                let mut view = [seed; 60];
                let _ = m.update_order(&mut scratch, &mut view).unwrap();
            }
            assert_eq!(frozen, m.freeze_visible());
            assert_eq!(updates, m.identity().active_count());
            assert_eq!(app.game.rng, control.game.rng);
            assert_eq!(app.game.grid, control.game.grid);
            assert_eq!(app.game.credits, control.game.credits);
            assert_eq!(app.game.round_win, control.game.round_win);
            if app.game.phase == Phase::Award {
                let a = s.award.unwrap();
                assert_eq!(a.mode, Mode::Base);
                assert_eq!(a.total, app.game.last_win);
                assert_eq!(a.landed, app.game.grid);
                successes += 1;
                break;
            }
        }
    }
    assert!(
        successes > 10,
        "genuine seeded ordinary spins supported: {successes}"
    );
}
#[test]
fn manual_fast_stop_is_not_new_identity_run_and_gap_falls_back_coherently() {
    let mut app = funded(1);
    let mut arena = Box::<Retained<768, 17>>::new_uninit();
    let m = Retained::initialize(
        &mut arena,
        &regs(),
        Provenance::NativePolicy { sha256: [1; 32] },
    )
    .unwrap();
    let mut s = native::NativeSession::seed(m, &app.game, 0, &mut NoHooks).unwrap();
    app.large_button(false, 100);
    s.observe(m, &app.game, &mut NoHooks).unwrap();
    s.update(m, &app.game, 133, 1, &mut NoHooks).unwrap();
    let token = s.producer.spin_token();
    app.large_button(false, 140);
    assert_eq!(
        s.observe(m, &app.game, &mut NoHooks),
        Err(Error::Unsupported)
    );
    assert_eq!(s.producer.spin_token(), token);
    app.tick(166);
    let result = s.update(m, &app.game, 166, 2, &mut NoHooks);
    assert!(matches!(result, Err(Error::State)), "{result:?}");
    assert!(!s.usable());
    assert_eq!(
        s.update(m, &app.game, 200, 3, &mut NoHooks),
        Err(Error::State)
    );
}

#[test]
fn capped_and_mismatched_awards_are_refused_before_next_effect_traversal() {
    // Diagnostic flag/amount injections only test unsupported-boundary guards;
    // they are not natural gameplay recordings or new outcomes/payment logic.
    for max_cap in [true, false] {
        let mut app = funded(1);
        let mut arena = Box::<Retained<768, 17>>::new_uninit();
        let m = Retained::initialize(
            &mut arena,
            &regs(),
            Provenance::NativePolicy { sha256: [1; 32] },
        )
        .unwrap();
        let mut session = native::NativeSession::seed(m, &app.game, 0, &mut NoHooks).unwrap();
        app.large_button(false, 100);
        session.observe(m, &app.game, &mut NoHooks).unwrap();
        for n in 1..=100 {
            let now = 100 + n * 33;
            app.tick(now);
            session
                .update(m, &app.game, now, n as u64, &mut NoHooks)
                .unwrap();
            if app.game.phase == Phase::Award {
                break;
            }
        }
        assert_eq!(app.game.phase, Phase::Award);
        assert!(session.draw_coherent(&app.game));
        if max_cap {
            app.game.max_win = true
        } else {
            app.game.last_win = app.game.result.total.saturating_add(1)
        }
        // No owner update/traversal is inserted between Game admission and draw.
        assert!(
            !session.draw_coherent(&app.game),
            "draw must select whole legacy frame immediately"
        );
        assert!(session.usable());
        assert_eq!(
            session.observe(m, &app.game, &mut NoHooks),
            Err(Error::Unsupported)
        );
        assert!(!session.usable());
    }
}

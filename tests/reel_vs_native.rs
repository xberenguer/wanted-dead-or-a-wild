use objects::{Provenance, Registration};
use wanted_round::reel_vs::*;
use wanted_round::{
    app::{App, Screen},
    game::{Mode, Phase},
};
fn funded(seed: u64) -> App {
    let mut a = App::fresh_boot(seed, None);assert!(a.open_credits(0));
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
fn genuine_base_vs_keeps_identity_and_continues_next_paid_spin_without_reseed() {
    let mut found = None;
    for seed in 1..=128 {
        let mut app = funded(seed);
        let mut control = funded(seed);
        let mut arena = Box::<Retained<768, 17>>::new_uninit();
        let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
            kind: kind as u8,
            preallocate: 5,
        });
        let m = Retained::initialize(
            &mut arena,
            &regs,
            Provenance::NativePolicy { sha256: [2; 32] },
        )
        .unwrap();
        let mut s = native::Session::<768, 16>::seed(m, &app.game, 0).unwrap();
        app.large_button(false, 100);
        control.large_button(false, 100);
        s.observe(m, &app.game).unwrap();
        let mut vs_seen = false;
        let mut source_owner = None;
        let mut n = 0;
        for tick in 1..=1000 {
            n = tick;
            let now = 100 + tick * 33;
            app.tick(now);
            control.tick(now);
            s.observe(m, &app.game).unwrap();
            s.update(m, &app.game, now, tick as u64).unwrap();
            while app.game.take_cue().is_some() {}
            while control.game.take_cue().is_some() {}
            assert_eq!(app.game.grid, control.game.grid);
            assert_eq!(app.game.rng, control.game.rng);
            assert_eq!(app.game.visual_rng, control.game.visual_rng);
            assert_eq!(app.game.credits, control.game.credits);
            if app.game.phase == Phase::Duel {
                vs_seen = true;
                assert!(s.draw_coherent(&app.game));
                if source_owner.is_none() {
                    let p = s.placement(m, false, 0).unwrap();
                    assert!(p.attached);
                    source_owner = Some((
                        s.element(false, 0).unwrap(),
                        m.grid()
                            .at(p.action.column as usize, p.action.row as usize)
                            .unwrap(),
                    ));
                }
            }
            if app.game.phase == Phase::Award {
                break;
            }
        }
        if !vs_seen || app.game.pending != Mode::Base {
            continue;
        }
        assert_eq!(app.game.phase, Phase::Award);
        assert!(s.usable());
        let old_token = s.token();
        let (element, owner) = source_owner.unwrap();
        let rank = m.state(owner).unwrap().uid_rank;
        assert!(rank.is_some());
        assert_eq!(m.state(owner).unwrap().references, Some(1));
        assert!(s.vs.override_duel(owner).unwrap());
        let captured = *s.award.as_ref().unwrap();
        let wins = captured.wins.unwrap();
        assert_eq!(wins.total_cents(), app.game.last_win);
        assert_eq!(wins.stake_cents(), app.game.bet());
        assert_eq!(captured.total, wins.total_cents());
        for (index, group) in wins.grouped().unwrap().as_slice().iter().enumerate() {
            let input = wins.text_input(index).unwrap();
            assert_eq!(
                input.amount,
                wanted_round::win_events::currency_amount(group.amount as u64).unwrap()
            );
        }
        // Repeated stopped-reel traversals retain one owned capture and do not
        // change a single logical game/ledger/RNG field.
        let game_before = app.game.clone();
        for i in 1..=5 {
            s.update(m, &app.game, 100 + (n + i) * 33, (n + i) as u64)
                .unwrap();
            assert_eq!(s.award.as_ref(), Some(&captured));
            assert_eq!(app.game, game_before);
        }
        n += 5;
        let frozen = captured.bindings;
        let credit = app.game.credits;
        let now = 100 + n * 33 + 1;
        app.large_button(false, now);
        control.large_button(false, now);
        s.observe(m, &app.game).unwrap();
        assert_eq!(app.game.phase, Phase::Ready);
        app.large_button(false, now + 1);
        control.large_button(false, now + 1);
        s.observe(m, &app.game).unwrap();
        assert_eq!(s.token(), old_token + 1);
        assert_eq!(app.game.credits, credit - app.game.bet() as u64);
        assert_eq!(frozen, m.freeze_visible());
        assert!(s.placement(m, true, 0).unwrap().attached);
        let mut moved = false;
        let mut detached = false;
        for i in 1..=65 {
            let t = now + 1 + i * 25;
            app.tick(t);
            control.tick(t);
            s.observe(m, &app.game).unwrap();
            s.update(m, &app.game, t, n as u64 + i as u64).unwrap();
            if let Some(p) = s.placement(m, true, 0) {
                moved |= p.dy_world.abs() > 0.;
                detached |= !p.attached;
            } else {
                detached = true;
            }
            // Two draw/read passes cannot run native callbacks/source time twice.
            let refs = m.state(owner).unwrap().references;
            let pending = s.vs.pending_plays();
            for _ in 0..2 {
                let _ = s.placement(m, true, 0);
                let _ = s.draw_coherent(&app.game);
            }
            assert_eq!(refs, m.state(owner).unwrap().references);
            assert_eq!(pending, s.vs.pending_plays());
            assert_eq!(app.game.credits, control.game.credits);
            assert_eq!(app.game.rng, control.game.rng);
        }
        assert!(moved, "outgoing child follows holder");
        assert!(detached, "reset/disposal suppresses old child");
        assert_eq!(m.state(owner).unwrap().uid_rank, rank);
        assert!(s.usable());
        assert!(s.vs.pose(m, element).is_err() || !s.vs.pose(m, element).unwrap().attached);
        found = Some(seed);
        break;
    }
    assert!(
        found.is_some(),
        "genuine VS Base round with no pending bonus found"
    );
    println!("genuine VS continuation seed{}", found.unwrap());
}

#[test]
fn ready_result_with_existing_vs_history_cannot_seed_a_new_registry() {
    let mut app = funded(2);
    app.large_button(false, 100);
    let mut now = 100;
    for tick in 1..=1000 {
        now = 100 + tick * 33;
        app.tick(now);
        if app.game.phase == Phase::Award {
            break;
        }
    }
    assert_eq!(app.game.phase, Phase::Award);
    assert!(app.game.duels.count > 0);
    assert_eq!(app.game.pending, Mode::Base);
    app.large_button(false, now + 1);
    assert_eq!(app.game.phase, Phase::Ready);
    let mut arena = Box::<Retained<768, 17>>::new_uninit();
    let regs = core::array::from_fn::<_, 17, _>(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    });
    let model = Retained::initialize(
        &mut arena,
        &regs,
        Provenance::NativePolicy { sha256: [2; 32] },
    )
    .unwrap();
    let before = model.freeze_visible();
    assert!(matches!(
        native::Session::<768, 16>::seed(model, &app.game, now + 1),
        Err(Error::Unsupported)
    ));
    assert_eq!(
        model.freeze_visible(),
        before,
        "refusal must precede any holder checkout"
    );
}

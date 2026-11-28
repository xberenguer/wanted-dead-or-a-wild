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
    app.large_button(false, 0);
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

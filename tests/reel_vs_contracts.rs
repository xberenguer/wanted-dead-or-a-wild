use objects::{Fresh, Provenance, Registration, depth};
use wanted_round::reel_vs::*;
fn grid() -> [[u8; 5]; 5] {
    let mut g = core::array::from_fn(|r| core::array::from_fn(|c| 1 + ((r * 5 + c) % 10) as u8));
    g[1][2] = 11;
    g[3][4] = 11;
    g
}
fn regs() -> [Registration; 17] {
    core::array::from_fn(|kind| Registration {
        kind: kind as u8,
        preallocate: 5,
    })
}
fn prepare<const N: usize>(
    m: &mut Retained<N, 17>,
    p: &Producer,
    v: &mut Vs<N, 16>,
    a: Action,
) -> Triggered {
    let plan = v.prepare(m, a, 11).unwrap();
    p.activate(m, Vs::<N, 16>::owner(plan), true, &mut NoHooks)
        .unwrap();
    v.played(m, plan, 1).unwrap()
}
#[test]
fn actual_holder_lifetime_group_disposal_and_no_wild_replacement() {
    let mut arena = Box::<Retained<256, 17>>::new_uninit();
    let m = Retained::initialize(
        &mut arena,
        &regs(),
        Provenance::NativePolicy { sha256: [1; 32] },
    )
    .unwrap();
    let mut p = Producer::new(producer::Config::wanted_backings()).unwrap();
    p.seed(m, grid(), &mut NoHooks).unwrap();
    let old = m.freeze_visible();
    let mut v = Vs::<256, 16>::new();
    v.begin_result(1).unwrap();
    let a = prepare(
        m,
        &p,
        &mut v,
        Action {
            row: 1,
            column: 2,
            bottom_wins: false,
            winner: 50,
            loser: 2,
        },
    );
    assert_eq!(m.state(a.owner).unwrap().references, Some(1));
    v.completed(m, a.play).unwrap();
    assert!(v.override_duel(old.at(1, 2).unwrap()).unwrap());
    assert_eq!(m.freeze_visible(), old);
    let b = prepare(
        m,
        &p,
        &mut v,
        Action {
            row: 3,
            column: 4,
            bottom_wins: true,
            winner: 2,
            loser: 100,
        },
    );
    v.set_rate(b.element, 500).unwrap();
    assert_eq!(v.pending_plays(), 1);
    v.completed(m, b.play).unwrap();
    assert_eq!(m.state(a.owner).unwrap().references, Some(1));
    assert_eq!(m.state(b.owner).unwrap().references, Some(1));
    assert_eq!(m.freeze_visible(), old);
    let mut tweens = [None; 5];
    v.cleanup(false, &mut tweens).unwrap();
    assert_eq!(tweens[0].unwrap().element, a.element);
    assert_eq!(tweens[1].unwrap().element, b.element);
    assert_eq!(tweens[0].unwrap().duration, 0.2);
    assert!(v.pose(m, a.element).unwrap().attached);
    m.depth_event(depth::Event::Position {
        object: a.owner,
        x: 0.,
        y: 0.3,
    })
    .unwrap();
    assert!((v.pose(m, a.element).unwrap().delta_y + 0.2).abs() < 1e-12);
    {
        let mut h = ResetHooks {
            state: &mut v,
            peer: &mut NoHooks,
        };
        p.remove_symbol(m, a.owner, &mut h).unwrap();
    }
    assert!(!v.pose(m, a.element).unwrap().attached);
    assert_eq!(m.state(a.owner).unwrap().references, None);
    assert!(!v.override_duel(a.owner).unwrap());
    assert!(!v.tween_completed(a.element).unwrap());
    assert!(!v.pose(m, b.element).unwrap().disposed);
    assert!(v.tween_completed(b.element).unwrap());
    assert!(v.pose(m, b.element).unwrap().disposed);
    assert_eq!(m.state(b.owner).unwrap().references, Some(1)); // cleanup did not deactivate
}
#[test]
fn real_callback_raw_current_view_mask_and_no_reset_completion() {
    let mut arena = Box::<Retained<256, 17>>::new_uninit();
    let m = Retained::initialize(
        &mut arena,
        &regs(),
        Provenance::NativePolicy { sha256: [1; 32] },
    )
    .unwrap();
    let mut p = Producer::new(producer::Config::wanted_backings()).unwrap();
    p.seed(m, grid(), &mut NoHooks).unwrap();
    let mut v = Vs::<256, 16>::new();
    v.begin_result(1).unwrap();
    let a = prepare(
        m,
        &p,
        &mut v,
        Action {
            row: 1,
            column: 2,
            bottom_wins: false,
            winner: 50,
            loser: 2,
        },
    );
    let mut top = [None; 5];
    let mut bottom = [None; 5];
    for c in 0..5 {
        for row in [&mut top, &mut bottom] {
            let h = m
                .checkout(
                    1,
                    Fresh {
                        x: 0.,
                        y: 0.,
                        z: 0.,
                        resting_z: 0.,
                        visible: true,
                        layer: 0,
                        flags: 0,
                        stenciled: Some(false),
                    },
                )
                .unwrap();
            m.parent_write(h, true).unwrap();
            row[c] = Some(h)
        }
    }
    m.prepend(top).unwrap();
    m.append(bottom).unwrap();
    {
        let mut hook = ResetHooks {
            state: &mut v,
            peer: &mut NoHooks,
        };
        p.remove_symbol(m, a.owner, &mut hook).unwrap();
    }
    assert_eq!(v.pending_plays(), 1);
    assert!(!v.override_duel(a.owner).unwrap());
    assert!(matches!(v.begin_result(2), Err(Error::State)));
    // This explicit callback event is supplied only if its actual source future
    // fires; reset itself never manufactures it. It addresses raw top5 rows.
    v.completed(m, a.play).unwrap();
    assert!(v.override_duel(top[2].unwrap()).unwrap());
    assert!(!v.override_duel(m.grid().at(2, 5).unwrap()).unwrap());
    assert_eq!(m.state(a.owner).unwrap().references, None);
}
#[test]
fn quick_stop_protocol_keeps_delayed_actions_and_no_teleport() {
    use wanted_round::reel_vs::quick_stop::{Event, Protocol, Sink};
    #[derive(Default)]
    struct Events(Vec<Event>);
    impl Sink for Events {
        fn event(&mut self, e: Event) {
            self.0.push(e)
        }
    }
    let mut p = Protocol::new();
    let mut log = Events::default();
    p.begin().unwrap();
    let f = p.stop_reel(2, 0.16, 0.7, &mut log).unwrap();
    assert!(log.0.is_empty());
    p.request(false, &mut log).unwrap();
    assert_eq!(p.result(f).unwrap(), Some(false));
    assert_eq!(p.pending_actions(), 1);
    assert_eq!(
        log.0
            .iter()
            .filter(|e| matches!(e, Event::ResetSpeed(_)))
            .count(),
        5
    );
    p.update(0.2, &mut log).unwrap();
    assert!(log.0.contains(&Event::Attention {
        column: 2,
        future: f,
        duration: 0.7,
        with_event_grid: false
    }));
    assert!(!p.attention_complete(f, true, &mut log).unwrap());
    assert_eq!(p.result(f).unwrap(), Some(false));
}

#[test]
fn old_attention_resolver_after_closed_cycle_cannot_resolve_new_stop_future() {
    use wanted_round::reel_vs::quick_stop::{Event, Protocol, Sink};
    struct Events(Vec<Event>);
    impl Sink for Events {
        fn event(&mut self, e: Event) {
            self.0.push(e)
        }
    }
    let mut p = Protocol::new();
    let mut log = Events(Vec::new());
    p.begin().unwrap();
    p.start_complete();
    let old = p.stop_reel(0, 0., 0.7, &mut log).unwrap();
    p.request(false, &mut log).unwrap();
    p.begin().unwrap();
    p.start_complete();
    let new = p.stop_reel(0, 0., 0.7, &mut log).unwrap();
    assert!(!p.attention_complete(old, true, &mut log).unwrap());
    assert_eq!(p.result(new).unwrap(), None);
    assert!(p.attention_complete(new, true, &mut log).unwrap());
}

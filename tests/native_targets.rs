use wanted_round::{
    app::App,
    game::{Mode, Phase},
    reel_objects::{Provenance, Registration, Retained},
    reel_vs::native::Session,
    renderer_admission::Registration as R,
    symbol_animation::Symbol,
    symbol_scene::targets::retained::{Error, Event, Peer, Resources, no_actors},
    symbol_tween as st,
};
type Targets = Resources<768, 128, 128, 256, 32>;
fn app(seed: u64) -> App {
    let mut a = App::fresh_boot(seed, None);
    a.open_credits(0);
    for _ in 0..5 {
        a.large_button(false, 0)
    }
    for _ in 0..6 {
        a.small_button(false, 0)
    }
    a.large_button(false, 0);
    a
}
fn regs() -> [Registration; 17] {
    core::array::from_fn(|i| Registration {
        kind: i as u8,
        preallocate: 5,
    })
}
fn model(memory: &mut core::mem::MaybeUninit<Retained<768, 17>>) -> &mut Retained<768, 17> {
    Retained::initialize(
        memory,
        &regs(),
        Provenance::NativePolicy { sha256: [42; 32] },
    )
    .unwrap()
}
fn same(a: &App, b: &App) {
    assert_eq!(
        (
            a.game.phase,
            a.game.mode,
            a.game.pending,
            a.game.rng,
            a.game.visual_rng,
            a.game.grid,
            a.game.credits,
            a.game.round_win,
            a.game.result
        ),
        (
            b.game.phase,
            b.game.mode,
            b.game.pending,
            b.game.rng,
            b.game.visual_rng,
            b.game.grid,
            b.game.credits,
            b.game.round_win,
            b.game.result
        )
    )
}
#[test]
fn real_native_spins_keep_targets_on_actual_objects_without_mutating_game_or_legacy_scene() {
    let mut a = app(1);
    let mut b = app(1);
    let mut am = Box::<Retained<768, 17>>::new_uninit();
    let m = model(&mut am);
    let mut bm = Box::<Retained<768, 17>>::new_uninit();
    let base = model(&mut bm);
    let mut tm = Box::<Targets>::new_uninit();
    let t = Targets::initialize(&mut tm).unwrap();
    t.preallocate(m).unwrap();
    assert_eq!(t.registered_count(), 85);
    assert_eq!(t.scene.holder_flags(Symbol(85)).unwrap() & 32, 0);
    // Native blank owns a real empty holder, not an invented transparent mesh.
    use wanted_round::symbol_animation::Scene as _;
    assert_eq!(t.scene.child_count(Symbol(85)), 0);
    let mut seen_zero = 0;
    let mut order = Box::new([m.identity().first_handle().unwrap(); 768]);
    let mut emit =
        |resources: &mut Targets, model: &mut Retained<768, 17>, e: Event| -> Result<(), Error> {
            if let Event::Animator { object, dt } = e {
                if dt == 0. {
                    seen_zero += 1;
                }
                assert_eq!(
                    resources
                        .scene
                        .holder_flags(Symbol::pooled(object))
                        .unwrap()
                        & 32
                        != 0,
                    model.state(object).unwrap().pose.attached
                );
            }
            if matches!(e, Event::Completion(_)) {
                return Err(Error::Receiver);
            }
            Ok(())
        };
    let mut session = Session::<768, 16>::seed_with_hooks(
        m,
        &a.game,
        0,
        &mut Peer {
            resources: t,
            emit: &mut emit,
        },
    )
    .unwrap();
    let mut baseline = Session::<768, 16>::seed(base, &b.game, 0).unwrap();
    let mut now = 0;
    let mut traversal = 0;
    for _ in 0..5 {
        now += 1;
        a.large_button(false, now);
        b.large_button(false, now);
        session
            .observe_with_hooks(
                m,
                &a.game,
                &mut Peer {
                    resources: t,
                    emit: &mut emit,
                },
            )
            .unwrap();
        baseline.observe(base, &b.game).unwrap();
        while a.game.phase != Phase::Award {
            now += 33;
            traversal += 1;
            a.tick(now);
            b.tick(now);
            same(&a, &b);
            session
                .observe_with_hooks(
                    m,
                    &a.game,
                    &mut Peer {
                        resources: t,
                        emit: &mut emit,
                    },
                )
                .unwrap();
            baseline.observe(base, &b.game).unwrap();
            session
                .update_with_hooks(
                    m,
                    &a.game,
                    now,
                    traversal,
                    &mut Peer {
                        resources: t,
                        emit: &mut emit,
                    },
                )
                .unwrap();
            baseline.update(base, &b.game, now, traversal).unwrap();
            t.update(m, 0.033, &mut order, &mut emit).unwrap();
            assert_eq!(m.freeze_visible(), base.freeze_visible());
            assert!(now < 100000);
        }
        assert_eq!(a.game.pending, Mode::Base);
        now += 1;
        a.large_button(false, now);
        b.large_button(false, now);
        session
            .observe_with_hooks(
                m,
                &a.game,
                &mut Peer {
                    resources: t,
                    emit: &mut emit,
                },
            )
            .unwrap();
        baseline.observe(base, &b.game).unwrap();
        same(&a, &b);
    }
    assert!(seen_zero > 100);
    assert!(t.updates > 100);
    assert_eq!(t.last_error, None);
    assert_eq!(t.players.active_players(), 0);
    t.scene.audit().unwrap();
}
#[test]
fn old_property_future_survives_native_reset_and_completes_on_actual_parentless_update() {
    let a = app(1);
    let mut mm = Box::<Retained<768, 17>>::new_uninit();
    let m = model(&mut mm);
    let mut tm = Box::<Targets>::new_uninit();
    let t = Targets::initialize(&mut tm).unwrap();
    t.preallocate(m).unwrap();
    Session::<768, 16>::seed_with_hooks(
        m,
        &a.game,
        0,
        &mut Peer {
            resources: t,
            emit: &mut no_actors,
        },
    )
    .unwrap();
    let h = m.freeze_visible().cells[0].unwrap();
    let mut completions = vec![];
    let mut emit =
        |_: &mut Targets, model: &mut Retained<768, 17>, e: Event| -> Result<(), Error> {
            if let Event::Completion(done) = e {
                completions.push((done, model.state(h).unwrap().pose.attached));
            }
            Ok(())
        };
    let recipe = st::registration(R::from_index(6).unwrap()).unwrap();
    let ticket = t.begin(h, recipe.start, m, &mut emit).unwrap();
    let producer = wanted_round::reel_producer::Producer::new(
        wanted_round::reel_producer::Config::wanted_backings(),
    )
    .unwrap();
    producer
        .remove_symbol(
            m,
            h,
            &mut Peer {
                resources: t,
                emit: &mut emit,
            },
        )
        .unwrap();
    assert!(t.players.same_epoch(ticket));
    // Source cancel/reset does not complete updateComplete futures or erase their
    // identity. This later real activate eager(0) invokes the old listener.
    let kind = m.identity().kind(h).unwrap();
    let reused = m
        .checkout(
            kind,
            wanted_round::reel_objects::Fresh {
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
    assert_eq!(reused, h);
    m.parent_write(h, true).unwrap();
    t.mirror_parent(h, m).unwrap();
    producer
        .activate(
            m,
            h,
            true,
            &mut Peer {
                resources: t,
                emit: &mut emit,
            },
        )
        .unwrap();
    assert_eq!(completions.len(), 1);
    assert_eq!(completions[0].0.ticket, ticket);
    assert!(!completions[0].0.success);
    assert!(!completions[0].1);
    assert_eq!(t.players.active_players(), 0);
    assert!(m.state(h).unwrap().pose.attached);
    assert_ne!(t.scene.holder_flags(Symbol::pooled(h)).unwrap() & 32, 0);
}
#[test]
fn missing_actor_receiver_invalidates_unexpected_completion_instead_of_dropping_it() {
    let a = app(1);
    let mut mm = Box::<Retained<768, 17>>::new_uninit();
    let m = model(&mut mm);
    let mut tm = Box::<Targets>::new_uninit();
    let t = Targets::initialize(&mut tm).unwrap();
    t.preallocate(m).unwrap();
    Session::<768, 16>::seed_with_hooks(
        m,
        &a.game,
        0,
        &mut Peer {
            resources: t,
            emit: &mut no_actors,
        },
    )
    .unwrap();
    let h = m.freeze_visible().cells[0].unwrap();
    t.begin(
        h,
        st::registration(R::from_index(121).unwrap()).unwrap().start,
        m,
        &mut no_actors,
    )
    .unwrap();
    let result = t.boundary(
        wanted_round::reel_producer::Boundary::Eager(h),
        m,
        &mut no_actors,
    );
    assert_eq!(result, Err(Error::Receiver));
    assert_eq!(t.last_error, Some(Error::Receiver));
    assert_eq!(
        t.boundary(
            wanted_round::reel_producer::Boundary::Eager(h),
            m,
            &mut no_actors
        ),
        Err(Error::State)
    );
}

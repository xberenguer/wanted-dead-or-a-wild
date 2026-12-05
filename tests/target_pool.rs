use wanted_round::{
    renderer_admission::Registration,
    symbol_animation::{Name, Scene as _, Symbol},
    symbol_scene::{
        self as ss, Construction,
        targets::{
            Scene,
            pool::{Error, Pool},
        },
    },
    symbol_tween as st,
};
fn recipe(id: u8) -> &'static [wanted_round::text_tween::Tween] {
    st::registration(Registration::from_index(id).unwrap())
        .unwrap()
        .start
}
#[test]
fn no_eviction_or_aba_when_an_active_player_is_reused() {
    let mut gm = Box::<ss::Graph<2, 0>>::new_uninit();
    let scene = ss::Graph::initialize(&mut gm).unwrap();
    let elements: [_; 2] = core::array::from_fn(|i| {
        scene
            .bind(
                Symbol(i as u16 + 1),
                Construction::original(Name(0)).unwrap(),
            )
            .unwrap()
    });
    let mut pm = Box::<Pool<2, 1>>::new_uninit();
    let p = Pool::initialize(&mut pm).unwrap();
    for symbol in [Symbol(1), Symbol(2)] {
        p.register(symbol, scene).unwrap()
    }
    assert_eq!(p.register(Symbol(1), scene), Err(Error::Duplicate));
    let first = p.begin(Symbol(1), recipe(4), scene).unwrap();
    assert_eq!(p.begin(Symbol(2), recipe(4), scene), Err(Error::Capacity));
    assert!(p.same_epoch(first));
    assert!(!p.park(Symbol(1)).unwrap());
    assert_eq!(p.unregister(Symbol(1)), Err(Error::Referenced));
    for _ in 0..100 {
        p.advance(Symbol(1), 0.016, scene).unwrap()
    }
    assert!(
        !p.park(Symbol(1)).unwrap(),
        "undelivered completion pins the player"
    );
    assert_eq!(p.next_completion(Symbol(1)).unwrap().unwrap().ticket, first);
    assert!(p.park(Symbol(1)).unwrap());
    assert!(!p.same_epoch(first));
    let cache = p.state(Symbol(1)).unwrap();
    assert_eq!(cache.color, [1.; 4]);
    let second = p.begin(Symbol(2), recipe(121), scene).unwrap();
    assert!(
        !p.park(Symbol(2)).unwrap(),
        "even zero duration needs its object update"
    );
    p.advance(Symbol(2), 0., scene).unwrap();
    assert_eq!(
        p.next_completion(Symbol(2)).unwrap().unwrap().ticket,
        second
    );
    assert!(p.park(Symbol(2)).unwrap());
    // Original inactive update pulls current material, not constructor white.
    scene
        .material_mut(elements[0])
        .unwrap()
        .set_color([0.2, 0.3, 0.4, 0.7])
        .unwrap();
    scene.set_scale(Symbol(1), [0.8, 1.2, 1.]).unwrap();
    p.advance(Symbol(1), 0., scene).unwrap();
    assert_eq!(p.state(Symbol(1)).unwrap().color, [0.2, 0.3, 0.4, 0.7]);
    p.unregister(Symbol(1)).unwrap();
    p.register(Symbol(1), scene).unwrap();
    assert_eq!(p.state(Symbol(1)).unwrap().color, [1.; 4]);
    let third = p.begin(Symbol(1), recipe(4), scene).unwrap();
    assert_eq!(first.group, third.group);
    assert!(third.epoch > first.epoch);
    assert!(!p.same_epoch(first));
    assert!(p.same_epoch(third));
    assert_eq!(p.active_players(), 1);
}
#[test]
fn exhausted_material_store_poisons_target_instead_of_rendering_a_partial_success() {
    let mut gm = Box::<ss::compact::Graph<2, 0, 2, 1>>::new_uninit();
    let scene = ss::compact::Graph::initialize(&mut gm).unwrap();
    for s in [Symbol(1), Symbol(2)] {
        scene
            .bind(s, Construction::original(Name(0)).unwrap())
            .unwrap();
    }
    let mut pm = Box::<Pool<2, 1>>::new_uninit();
    let p = Pool::initialize(&mut pm).unwrap();
    p.register(Symbol(1), scene).unwrap();
    assert_eq!(
        p.begin(Symbol(1), recipe(123), scene),
        Err(Error::Scene(
            wanted_round::symbol_animation::Error::Capacity
        ))
    );
    assert_eq!(p.state(Symbol(1)), Err(Error::State));
    assert_eq!(p.advance(Symbol(1), 0., scene), Err(Error::State));
    assert_eq!(p.next_completion(Symbol(1)), Err(Error::State));
    assert_eq!(p.park(Symbol(1)), Err(Error::State));
    assert_eq!(
        p.active_players(),
        1,
        "failed target cannot free or reuse uncertain work"
    );
    scene.audit().unwrap();
}

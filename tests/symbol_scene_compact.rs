use std::mem::MaybeUninit;
use wanted_round::{
    symbol_animation::{Element, Error, Name, Node, Scene, Symbol},
    symbol_catalog::Catalog,
    symbol_scene::{self as original, Construction, Surface, compact},
    tile_animation::{Material, Tile},
};
fn allocate<const N: usize, const E: usize, const NS: usize, const MS: usize>()
-> Box<MaybeUninit<compact::Graph<N, E, NS, MS>>> {
    Box::new_uninit()
}
fn equal_node(a: Node, b: Node) {
    assert_eq!(a.flags, b.flags);
    assert_eq!(a.mesh_flags, b.mesh_flags);
    for (x, y) in a
        .position
        .into_iter()
        .chain(a.mesh_scale)
        .zip(b.position.into_iter().chain(b.mesh_scale))
    {
        assert_eq!(x.to_bits(), y.to_bits())
    }
}
fn equal_surface(a: &Surface, b: &Surface) {
    assert_eq!(a.stencil, b.stencil);
    for t in 0..2 {
        assert_eq!(a.diffuse(t), b.diffuse(t));
        for (x, y) in [(a.width(t), b.width(t)), (a.height(t), b.height(t))] {
            match (x, y) {
                (Some(x), Some(y)) => assert_eq!(x.to_bits(), y.to_bits()),
                (x, y) => assert_eq!(x, y),
            }
        }
    }
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}
#[test]
fn all768_bindings_share_initial_values_then_mutate_independently() {
    let mut memory = allocate::<768, 64, 128, 256>();
    let g = compact::Graph::initialize(&mut memory).unwrap();
    for i in 1..=768 {
        g.bind(
            Symbol(i),
            Construction::original(Name((i - 1) % 21)).unwrap(),
        )
        .unwrap();
    }
    assert_eq!(g.usage().nodes, 1);
    assert_eq!(g.usage().surfaces, 21);
    g.audit().unwrap();
    let a = g.base(Symbol(1)).unwrap();
    let b = g.base(Symbol(22)).unwrap();
    let before = g.node(b).unwrap();
    let material = *g.surface(b).unwrap();
    g.node_mut(a).unwrap().position[0] = f64::from_bits(0x7ff8_0000_0000_0123);
    g.material_mut(a).unwrap().set_width(0, Some(-0.));
    g.set_stencil(a, Some(987)).unwrap();
    g.compact().unwrap();
    equal_node(g.node(b).unwrap(), before);
    equal_surface(g.surface(b).unwrap(), &material);
    assert_eq!(
        g.node(a).unwrap().position[0].to_bits(),
        0x7ff8_0000_0000_0123
    );
    assert_eq!(
        g.surface(a).unwrap().width(0).unwrap().to_bits(),
        (-0f64).to_bits()
    );
    g.audit().unwrap();
    eprintln!(
        "compact host bytes={} nodes={} surfaces={} node_high={} surface_high={}",
        std::mem::size_of::<compact::Graph<768, 64, 128, 256>>(),
        g.usage().nodes,
        g.usage().surfaces,
        g.usage().node_high,
        g.usage().surface_high
    );
}
#[test]
fn full_value_pool_does_not_mutate_a_shared_owner_or_fail_an_identical_stencil_write() {
    let mut mem = allocate::<2, 0, 1, 1>();
    let g = compact::Graph::initialize(&mut mem).unwrap();
    let a = g
        .bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    let b = g
        .bind(Symbol(2), Construction::original(Name(0)).unwrap())
        .unwrap();
    let n = g.node(a).unwrap();
    let m = *g.surface(a).unwrap();
    assert!(matches!(g.node_mut(a), Err(Error::Capacity)));
    assert!(matches!(g.material_mut(a), Err(Error::Capacity)));
    assert_eq!(g.set_live(Symbol(1), true), Err(Error::Capacity));
    assert_eq!(g.holder_flags(Symbol(1)), Ok(32770));
    assert_eq!(g.set_stencil(a, None), Ok(()));
    assert_eq!(g.set_stencil(a, Some(1)), Err(Error::Capacity));
    equal_node(g.node(a).unwrap(), n);
    equal_node(g.node(b).unwrap(), n);
    equal_surface(g.surface(a).unwrap(), &m);
    equal_surface(g.surface(b).unwrap(), &m);
    g.audit().unwrap();
}
#[test]
fn failed_bind_releases_provisional_node_and_does_not_create_a_holder() {
    let mut mem = allocate::<2, 0, 2, 1>();
    let g = compact::Graph::initialize(&mut mem).unwrap();
    g.bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    assert_eq!(
        g.bind(Symbol(2), Construction::original(Name(1)).unwrap()),
        Err(Error::Capacity)
    );
    assert_eq!(g.base(Symbol(2)), Err(Error::Scene));
    assert_eq!(g.node(Element(2)), Err(Error::Scene));
    assert_eq!(g.usage().nodes, 1);
    assert_eq!(g.usage().surfaces, 1);
    g.audit().unwrap();
    g.bind(Symbol(2), Construction::original(Name(0)).unwrap())
        .unwrap();
    g.audit().unwrap();
}
#[test]
fn group_live_reservation_reuses_equal_results_and_rolls_back_when_truly_full() {
    let mut cat = MaybeUninit::uninit();
    let cat = Catalog::initialize(&mut cat);
    let bank = cat.bank();
    let mut mem = allocate::<2, 3, 2, 8>();
    let g = compact::Graph::initialize(&mut mem).unwrap();
    g.bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    g.bind(Symbol(2), Construction::original(Name(0)).unwrap())
        .unwrap();
    let a = g
        .create_overlay(Symbol(1), Name(4), None, 0, &bank)
        .unwrap();
    let b = g
        .create_overlay(Symbol(1), Name(5), None, 0, &bank)
        .unwrap();
    // Three children can share one desired live state without needing three forks.
    g.set_live(Symbol(1), true).unwrap();
    for i in 0..3 {
        let e = g.child_at(Symbol(1), i).unwrap();
        assert_ne!(g.node(e).unwrap().flags & 32, 0);
    }
    assert_eq!(g.node(g.base(Symbol(2)).unwrap()).unwrap().flags & 32, 0);
    g.audit().unwrap();
    g.set_live(Symbol(1), false).unwrap();
    g.compact().unwrap();
    assert_eq!(g.usage().nodes, 1);
    // Distinct source positions require distinct desired values. Two slots cannot
    // hold all unchanged external and changed child values; the whole call fails.
    g.node_mut(a).unwrap().position[0] = 1.;
    g.attach_at(Symbol(1), a, 0).unwrap();
    let before_a = g.node(a).unwrap();
    let before_b = g.node(b).unwrap();
    let before_base = g.node(Element(1)).unwrap();
    assert_eq!(g.set_live(Symbol(1), true), Err(Error::Capacity));
    equal_node(g.node(a).unwrap(), before_a);
    equal_node(g.node(b).unwrap(), before_b);
    equal_node(g.node(Element(1)).unwrap(), before_base);
    assert_eq!(g.holder_flags(Symbol(1)), Ok(32770));
    g.audit().unwrap();
}
#[test]
fn compaction_never_merges_distinct_nan_payloads_or_signed_zero() {
    let mut mem = allocate::<4, 0, 8, 8>();
    let g = compact::Graph::initialize(&mut mem).unwrap();
    let mut keys = Vec::new();
    for i in 1..=4 {
        keys.push(
            g.bind(Symbol(i), Construction::original(Name(0)).unwrap())
                .unwrap(),
        );
    }
    for (e, bits) in keys.iter().zip([
        0.,
        -0.,
        f64::from_bits(0x7ff8_0000_0000_0001),
        f64::from_bits(0x7ff8_0000_0000_0002),
    ]) {
        g.node_mut(*e).unwrap().position[0] = bits;
        g.material_mut(*e).unwrap().set_width(0, Some(bits));
    }
    g.compact().unwrap();
    assert_eq!(g.usage().nodes, 4);
    assert_eq!(g.usage().surfaces, 4);
    g.audit().unwrap();
}
#[derive(Clone, Copy)]
enum Write {
    Position(usize, f64),
    Scale(usize, f64),
    Flags(u32, u32),
    Tile(u8, Option<Tile>),
    Width(u8, Option<f64>),
    Height(u8, Option<f64>),
    Stencil(Option<u32>),
}
fn write<S: Scene<Surface = Surface>>(s: &mut S, e: Element, w: Write) -> Result<(), Error> {
    match w {
        Write::Position(i, v) => s.node_mut(e)?.position[i] = v,
        Write::Scale(i, v) => s.node_mut(e)?.mesh_scale[i] = v,
        Write::Flags(a, b) => {
            let n = s.node_mut(e)?;
            n.flags = a;
            n.mesh_flags = b;
        }
        Write::Tile(t, v) => s.material_mut(e)?.set_diffuse(t, v),
        Write::Width(t, v) => s.material_mut(e)?.set_width(t, v),
        Write::Height(t, v) => s.material_mut(e)?.set_height(t, v),
        Write::Stencil(v) => s.set_stencil(e, v)?,
    }
    Ok(())
}
fn compare(g: &original::Graph<8, 24>, c: &compact::Graph<8, 24, 96, 96>, keys: &[Element]) {
    for &e in keys {
        match (g.node(e), c.node(e)) {
            (Ok(a), Ok(b)) => {
                equal_node(a, b);
                equal_surface(g.surface(e).unwrap(), c.surface(e).unwrap());
                assert_eq!(g.parent(e), c.parent(e));
                assert_eq!(g.animation_child(e), c.animation_child(e));
            }
            (a, b) => assert_eq!(a.is_err(), b.is_err()),
        }
    }
    for i in 1..=8 {
        let s = Symbol(i);
        assert_eq!(g.holder_flags(s), c.holder_flags(s));
        assert_eq!(g.base(s), c.base(s));
        assert_eq!(g.child_count(s), c.child_count(s));
        for j in 0..g.child_count(s) + 1 {
            assert_eq!(g.child_at(s, j), c.child_at(s, j));
        }
    }
}
#[test]
fn fifty_thousand_mixed_operations_match_the_unshared_owner_including_orphans() {
    let mut plain = Box::<original::Graph<8, 24>>::new_uninit();
    let plain = original::Graph::initialize(&mut plain).unwrap();
    let mut mem = allocate::<8, 24, 96, 96>();
    let compact = compact::Graph::initialize(&mut mem).unwrap();
    let mut cat = MaybeUninit::uninit();
    let cat = Catalog::initialize(&mut cat);
    let bank = cat.bank();
    let mut keys = vec![];
    for i in 1..=8 {
        let c = Construction::original(Name((i - 1) % 3)).unwrap();
        let a = plain.bind(Symbol(i), c).unwrap();
        assert_eq!(compact.bind(Symbol(i), c), Ok(a));
        keys.push(a);
    }
    let mut seed = 0x175c_5ce0u32;
    let mut active = keys.clone();
    for step in 0..50_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let e = active[(seed >> 7) as usize % active.len()];
        let symbol = Symbol(((seed >> 17) % 8 + 1) as u16);
        let t = ((seed >> 12) & 1) as u8;
        let value = [
            0.,
            -0.,
            350.,
            193.5,
            -517.25,
            f64::INFINITY,
            f64::from_bits(0x7ff8_0000_0000_1234),
        ][(seed >> 19) as usize % 7];
        match seed % 12 {
            0 => {
                let a = plain.create_overlay(
                    symbol,
                    Name(((seed >> 8) % 22) as u16),
                    Some(Tile(seed >> 11)),
                    0,
                    &bank,
                );
                let b = compact.create_overlay(
                    symbol,
                    Name(((seed >> 8) % 22) as u16),
                    Some(Tile(seed >> 11)),
                    0,
                    &bank,
                );
                assert_eq!(a, b);
                if let Ok(e) = a {
                    keys.push(e);
                    active.push(e);
                }
            }
            1 => assert_eq!(plain.append(symbol, e), compact.append(symbol, e)),
            2 => assert_eq!(
                plain.attach_at(symbol, e, ((seed >> 9) % 40) as i32 - 10),
                compact.attach_at(symbol, e, ((seed >> 9) % 40) as i32 - 10)
            ),
            3 => assert_eq!(plain.detach(e), compact.detach(e)),
            4 => assert_eq!(
                plain.set_live(symbol, seed & 64 != 0),
                compact.set_live(symbol, seed & 64 != 0)
            ),
            5 => {
                let root = if seed & 32 == 0 { vec![e] } else { vec![] };
                let a = plain.release_detached(e, &root);
                assert_eq!(a, compact.release_detached(e, &root));
                if a.is_ok() {
                    active.retain(|&x| x != e);
                }
            }
            op => {
                let w = match op {
                    6 => Write::Position((seed >> 14) as usize % 3, value),
                    7 => Write::Scale((seed >> 14) as usize % 2, value),
                    8 => Write::Flags(seed & 0xfffff, (seed >> 3) & 0xfffff),
                    9 => Write::Tile(
                        t,
                        if seed & 16 == 0 {
                            None
                        } else {
                            Some(Tile(seed >> 11))
                        },
                    ),
                    10 => Write::Width(t, if seed & 16 == 0 { None } else { Some(value) }),
                    _ => {
                        if seed & 32 == 0 {
                            Write::Height(t, if seed & 16 == 0 { None } else { Some(value) })
                        } else {
                            Write::Stencil(Some(seed >> 8))
                        }
                    }
                };
                assert_eq!(write(plain, e, w), write(compact, e, w));
            }
        }
        if step % 17 == 0 {
            compact.compact().unwrap();
        }
        if step % 101 == 0 {
            compare(plain, compact, &keys);
            compact.audit().unwrap();
        }
    }
    compare(plain, compact, &keys);
    compact.audit().unwrap();
    eprintln!(
        "controlled50k final usage={:?} historical_keys={}",
        compact.usage(),
        keys.len()
    );
}

type Engines = wanted_round::symbol_animation::Symbols<8, 32, 32, 16, 8>;
fn callback_pair(
    scope: wanted_round::symbol_animation::Scope,
    other: wanted_round::symbol_animation::Scope,
    a: &mut Engines,
    b: &mut Engines,
    ga: &mut original::Graph<8, 24>,
    gb: &mut compact::Graph<8, 24, 96, 96>,
    ca: &mut Catalog,
    cb: &mut Catalog,
    events: &mut Vec<u32>,
    keys: &mut Vec<Element>,
) {
    loop {
        let ea = a.next_event(scope, &mut ca.bank(), ga).unwrap();
        let eb = b.next_event(other, &mut cb.bank(), gb).unwrap();
        assert_eq!(ea, eb);
        for i in 1..=8 {
            for j in 0..ga.child_count(Symbol(i)) {
                let e = ga.child_at(Symbol(i), j).unwrap();
                if !keys.contains(&e) {
                    keys.push(e);
                }
            }
        }
        gb.compact().unwrap();
        gb.audit().unwrap();
        compare(ga, gb, keys);
        let Some(wanted_round::symbol_animation::Event::Complete(tag)) = ea else {
            break;
        };
        events.push(tag);
        // Reenter while the parent callback continuation still owns its source scope.
        // Compaction at that boundary cannot retarget either captured element.
        let action = match tag {
            10 => Some((1, 0, 30)),
            20 => Some((2, 11, 40)),
            30 => Some((1, 15, 50)),
            _ => None,
        };
        if let Some((symbol, name, tag)) = action {
            let s = a.begin_cancel(Symbol(symbol)).unwrap();
            let t = b.begin_cancel(Symbol(symbol)).unwrap();
            callback_pair(s, t, a, b, ga, gb, ca, cb, events, keys);
            let s = a
                .begin_play(
                    Symbol(symbol),
                    Name(name),
                    0.,
                    wanted_round::tile_animation::Future::Observed(tag),
                )
                .unwrap();
            let t = b
                .begin_play(
                    Symbol(symbol),
                    Name(name),
                    0.,
                    wanted_round::tile_animation::Future::Observed(tag),
                )
                .unwrap();
            callback_pair(s, t, a, b, ga, gb, ca, cb, events, keys);
        }
    }
}
#[test]
fn shared_values_preserve_reentrant_future_order_and_captured_overlay_materials() {
    let mut ma = Box::<original::Graph<8, 24>>::new_uninit();
    let ga = original::Graph::initialize(&mut ma).unwrap();
    let mut mb = allocate::<8, 24, 96, 96>();
    let gb = compact::Graph::initialize(&mut mb).unwrap();
    let mut ca = MaybeUninit::uninit();
    let ca = Catalog::initialize(&mut ca);
    let mut cb = MaybeUninit::uninit();
    let cb = Catalog::initialize(&mut cb);
    let mut aa = Box::<Engines>::new_uninit();
    let a = Engines::initialize(&mut aa).unwrap();
    let mut bb = Box::<Engines>::new_uninit();
    let b = Engines::initialize(&mut bb).unwrap();
    let mut keys = vec![];
    let mut events = vec![];
    for i in 1..=8 {
        let c = Construction::original(Name((i - 1) % 2)).unwrap();
        keys.push(ga.bind(Symbol(i), c).unwrap());
        gb.bind(Symbol(i), c).unwrap();
        a.register(Symbol(i)).unwrap();
        b.register(Symbol(i)).unwrap();
    }
    for (symbol, name, tag) in [(1, 0, 10), (2, 11, 20), (3, 21, 60)] {
        let s = a
            .begin_play(
                Symbol(symbol),
                Name(name),
                0.,
                wanted_round::tile_animation::Future::Observed(tag),
            )
            .unwrap();
        let t = b
            .begin_play(
                Symbol(symbol),
                Name(name),
                0.,
                wanted_round::tile_animation::Future::Observed(tag),
            )
            .unwrap();
        callback_pair(s, t, a, b, ga, gb, ca, cb, &mut events, &mut keys);
    }
    for _ in 0..180 {
        for i in 1..=3 {
            let s = a.begin_update(Symbol(i), 1. / 60.).unwrap();
            let t = b.begin_update(Symbol(i), 1. / 60.).unwrap();
            callback_pair(s, t, a, b, ga, gb, ca, cb, &mut events, &mut keys);
        }
    }
    for i in 1..=3 {
        let s = a.begin_cancel(Symbol(i)).unwrap();
        let t = b.begin_cancel(Symbol(i)).unwrap();
        callback_pair(s, t, a, b, ga, gb, ca, cb, &mut events, &mut keys);
    }
    assert!(
        events.contains(&10)
            && events.contains(&20)
            && events.contains(&30)
            && events.contains(&40)
            && events.contains(&50)
    );
    gb.audit().unwrap();
    eprintln!("reentrant_callback_order={events:?} usage={:?}", gb.usage());
}
#[test]
fn native_sized_controlled_animation_cycles_fit_without_eviction() {
    type Engine = wanted_round::symbol_animation::Symbols<768, 64, 128, 16, 8>;
    let mut mm = allocate::<768, 64, 128, 256>();
    let g = compact::Graph::initialize(&mut mm).unwrap();
    let mut cat = MaybeUninit::uninit();
    let cat = Catalog::initialize(&mut cat);
    let mut engine = Box::<Engine>::new_uninit();
    let engine = Engine::initialize(&mut engine).unwrap();
    for i in 1..=768 {
        g.bind(
            Symbol(i),
            Construction::original(Name((i - 1) % 16)).unwrap(),
        )
        .unwrap();
        engine.register(Symbol(i)).unwrap();
    }
    let mut calls = 0usize;
    let mut historical = Vec::new();
    for cycle in 0..64usize {
        let symbols: Vec<_> = (0..25)
            .map(|i| Symbol(((cycle * 25 + i) % 768 + 1) as u16))
            .collect();
        for &s in &symbols {
            g.set_live(s, true).unwrap();
            let scope = engine
                .begin_play(
                    s,
                    Name((s.0 - 1) % 16),
                    0.,
                    wanted_round::tile_animation::Future::Silent,
                )
                .unwrap();
            while engine
                .next_event(scope, &mut cat.bank(), g)
                .unwrap()
                .is_some()
            {}
            calls += 1;
            for i in 0..g.child_count(s) {
                let e = g.child_at(s, i).unwrap();
                if e.0 & 0x8000_0000 != 0 {
                    historical.push(e);
                }
            }
        }
        for _ in 0..45 {
            for &s in &symbols {
                let scope = engine.begin_update(s, 1. / 30.).unwrap();
                while engine
                    .next_event(scope, &mut cat.bank(), g)
                    .unwrap()
                    .is_some()
                {}
                calls += 1;
            }
            g.compact().unwrap();
        }
        for &s in &symbols {
            let scope = engine.begin_cancel(s).unwrap();
            while engine
                .next_event(scope, &mut cat.bank(), g)
                .unwrap()
                .is_some()
            {}
            g.set_live(s, false).unwrap();
            calls += 1;
        }
        while let Some(h) = engine.next_releasable() {
            let e = engine.release(h).unwrap();
            if e.0 & 0x8000_0000 != 0 {
                assert_eq!(g.parent(e), Ok(None));
                g.release_detached(e, &[]).unwrap();
            }
        }
        g.compact().unwrap();
        g.audit().unwrap();
        for &e in &historical {
            assert!(g.node(e).is_err());
        }
    }
    let usage = g.usage();
    assert!(usage.node_high <= 128 && usage.surface_high <= 256);
    g.audit().unwrap();
    eprintln!(
        "native_sized_controlled cycles=64 source_calls={calls} retired_overlay_keys={} usage={usage:?}",
        historical.len()
    );
}

#[test]
fn pressure_compaction_reloads_owner_handles_after_value_slots_move() {
    let mut mem = allocate::<4, 0, 3, 3>();
    let g = compact::Graph::initialize(&mut mem).unwrap();
    let mut keys = vec![];
    for i in 1..=3 {
        keys.push(
            g.bind(Symbol(i), Construction::original(Name(0)).unwrap())
                .unwrap(),
        );
    }
    for &e in &keys[..2] {
        g.node_mut(e).unwrap().position[0] = 100.;
        g.material_mut(e).unwrap().set_width(0, Some(100.));
    }
    let mut c = Construction::original(Name(0)).unwrap();
    c.node.position[0] = 100.;
    c.surface.set_width(0, Some(100.));
    keys.push(g.bind(Symbol(4), c).unwrap());
    g.node_mut(keys[2]).unwrap().position[0] = 100.;
    g.material_mut(keys[2]).unwrap().set_width(0, Some(100.));
    assert_eq!(g.usage().nodes, 3);
    assert_eq!(g.usage().surfaces, 3);
    g.audit().unwrap();
    // The shared fourth owner's old private index is folded into an earlier slot.
    // Its new mutable borrow must reload that owner's updated handle before forking.
    g.node_mut(keys[3]).unwrap().position[0] = 200.;
    g.material_mut(keys[3]).unwrap().set_width(0, Some(200.));
    for &e in &keys[..3] {
        assert_eq!(g.node(e).unwrap().position[0], 100.);
        assert_eq!(g.surface(e).unwrap().width(0), Some(100.));
    }
    assert_eq!(g.node(keys[3]).unwrap().position[0], 200.);
    assert_eq!(g.surface(keys[3]).unwrap().width(0), Some(200.));
    assert_eq!(g.usage().nodes, 2);
    assert_eq!(g.usage().surfaces, 2);
    assert!(g.usage().merges >= 4);
    g.audit().unwrap();
}

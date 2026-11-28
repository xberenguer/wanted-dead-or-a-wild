use std::mem::MaybeUninit;
use wanted_round::{
    symbol_animation::{self as anim, Bank, Element, Error, Name, Node, Scene, Symbol},
    symbol_catalog::{self, Catalog},
    symbol_scene::{Construction, INITIAL_PASS, Pass, Surface, Texture, static_tile, texture},
    tile_animation::{Future, Material, Tile},
};
fn storage<const N: usize, const E: usize>() -> Box<MaybeUninit<Graph<N, E>>> {
    Box::<Graph<N, E>>::new_uninit()
}
fn number(v: &str) -> Option<f64> {
    match v {
        "-" => None,
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        v => Some(v.parse().unwrap()),
    }
}
fn same(actual: Option<f64>, value: &str) {
    let expected = number(value);
    match (actual, expected) {
        (Some(a), Some(b)) if b.is_nan() => assert!(a.is_nan()),
        (Some(a), Some(b)) => assert_eq!(a.to_bits(), b.to_bits()),
        (a, b) => assert_eq!(a, b),
    }
}
fn tile(v: &str) -> Option<Tile> {
    match v {
        "-" => None,
        "A" => Some(Tile(1)),
        v => Some(Tile(
            100 + v.strip_prefix('T').unwrap().parse::<u32>().unwrap(),
        )),
    }
}
#[test]
fn twenty_one_actual_static_constructions_match_literal_original_factory() {
    let mut mem = storage::<21, 2>();
    let scene = Graph::initialize(&mut mem).unwrap();
    for (i, line) in include_str!("../fixtures/symbol_scene/fields.tsv")
        .lines()
        .enumerate()
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let name = Name(i as u16);
        assert_eq!(symbol_catalog::label(name), Some(f[0]));
        let c = Construction::original(name).unwrap();
        let e = scene.bind(Symbol(i as u16 + 1), c).unwrap();
        let n = scene.node(e).unwrap();
        assert_eq!(
            scene.holder_flags(Symbol(i as u16 + 1)).unwrap(),
            f[1].parse::<u32>().unwrap()
        );
        assert_eq!(n.flags, f[2].parse::<u32>().unwrap());
        assert_eq!(n.mesh_flags, f[3].parse::<u32>().unwrap());
        assert_eq!(n.position, [0.; 3]);
        same(Some(n.mesh_scale[0]), f[4]);
        same(Some(n.mesh_scale[1]), f[5]);
        assert_eq!(f[6], "1");
        let material = scene.surface(e).unwrap();
        same(material.width(0), f[7]);
        same(material.height(0), f[8]);
        assert_eq!(material.diffuse(0), static_tile(name));
        assert_eq!(scene.stencil(e), Ok(None));
        assert_eq!(scene.parent(e), Ok(Some(Symbol(i as u16 + 1))));
        assert_eq!(scene.base(Symbol(i as u16 + 1)), Ok(e));
        assert_eq!(
            texture(material.diffuse(0).unwrap()),
            Some(Texture::Static(name))
        );
    }
    assert!(Construction::original(Name(21)).is_none());
    assert!(static_tile(Name(21)).is_none());
    assert!(texture(Tile(0)).is_none());
    let c = Construction::from_tile(Some(Tile(9999)), 193.5, 517.25);
    assert_eq!(c.node.mesh_scale, [193.5 / 512., 517.25 / 512.]);
    assert_eq!(c.surface.width(0), Some(193.5));
    assert_eq!(c.surface.height(0), Some(517.25));
    let pass: Vec<_> = include_str!("../fixtures/symbol_scene/pass.tsv")
        .trim()
        .split('\t')
        .collect();
    assert_eq!(INITIAL_PASS.depth_always, pass[0] == "Always");
    assert_eq!(INITIAL_PASS.depth_write, pass[1] == "true");
    assert_eq!(INITIAL_PASS.culling_back, pass[2] == "Back");
    assert_eq!(
        &pass[3..7],
        &["SrcAlpha", "OneMinusSrcAlpha", "One", "OneMinusSrcAlpha"]
    );
    assert_eq!(INITIAL_PASS.layer, pass[7].parse::<i32>().unwrap());
    assert_eq!(INITIAL_PASS.cast_shadows, pass[8] == "true");
    assert_eq!(INITIAL_PASS.receive_shadows, pass[9] == "true");
    assert_eq!(
        INITIAL_PASS,
        Pass {
            layer: 0,
            alpha: true,
            depth_always: true,
            depth_write: true,
            culling_back: true,
            cast_shadows: false,
            receive_shadows: false
        }
    );
}
fn order(scene: &Graph<2, 4>, symbol: Symbol, extra: Element) -> String {
    (0..scene.child_count(symbol))
        .map(|i| {
            if scene.child_at(symbol, i) == Some(extra) {
                "extra"
            } else {
                "base"
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}
fn check_life(scene: &Graph<2, 4>, extra: Element, line: &str) {
    let f: Vec<_> = line.split('\t').collect();
    assert_eq!(f.len(), 8);
    for (actual, expected) in [
        scene.holder_flags(Symbol(1)).unwrap(),
        scene.holder_flags(Symbol(2)).unwrap(),
        scene.node(extra).unwrap().flags,
        scene.node(extra).unwrap().mesh_flags,
    ]
    .into_iter()
    .zip(&f[1..5])
    {
        assert_eq!(actual, expected.parse::<u32>().unwrap(), "{}", f[0]);
    }
    assert_eq!(order(scene, Symbol(1), extra), f[5], "{}", f[0]);
    assert_eq!(order(scene, Symbol(2), extra), f[6], "{}", f[0]);
    assert_eq!(
        scene
            .parent(extra)
            .unwrap()
            .map(|s| if s == Symbol(1) { "a" } else { "b" })
            .unwrap_or("-"),
        f[7],
        "{}",
        f[0]
    );
}
#[test]
fn original_direct_child_order_live_flags_and_tracked_reparent_snapshots_match() {
    let mut mem = storage::<2, 4>();
    let scene = Graph::initialize(&mut mem).unwrap();
    let mut catalog = MaybeUninit::uninit();
    let catalog = Catalog::initialize(&mut catalog);
    let bank = catalog.bank();
    for i in 1..=2 {
        scene
            .bind(Symbol(i), Construction::original(Name(i - 1)).unwrap())
            .unwrap();
        scene.set_live(Symbol(i), true).unwrap();
    }
    let e = scene
        .create_overlay(Symbol(1), Name(77), static_tile(Name(0)), 0, &bank)
        .unwrap();
    let mut expected = include_str!("../fixtures/symbol_scene/life.tsv").lines();
    check_life(scene, e, expected.next().unwrap());
    scene.attach_at(Symbol(1), e, 0).unwrap();
    check_life(scene, e, expected.next().unwrap());
    scene.append(Symbol(2), e).unwrap();
    check_life(scene, e, expected.next().unwrap());
    scene.detach(e).unwrap();
    check_life(scene, e, expected.next().unwrap());
    scene.append(Symbol(1), e).unwrap();
    scene.set_live(Symbol(1), false).unwrap();
    check_life(scene, e, expected.next().unwrap());
    {
        let n = scene.node_mut(e).unwrap();
        n.flags |= 131072;
        n.mesh_flags |= 131072;
    }
    scene.append(Symbol(2), e).unwrap();
    check_life(scene, e, expected.next().unwrap());
    scene.set_live(Symbol(1), true).unwrap();
    scene.node_mut(e).unwrap().mesh_flags &= !32;
    scene.append(Symbol(1), e).unwrap();
    check_life(scene, e, expected.next().unwrap());
    assert!(expected.next().is_none());
}
#[test]
fn actual_material_null_texture_removes_dimensions_and_all259_source_steps_match() {
    let mut surface = Surface::new(Some(Tile(1)), None, None);
    for (i, line) in include_str!("../fixtures/symbol_scene/surface.tsv")
        .lines()
        .enumerate()
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let target = f[1].parse().unwrap();
        match f[0] {
            "tile" => surface.set_diffuse(target, tile(f[2])),
            "width" => surface.set_width(target, number(f[2])),
            "height" => surface.set_height(target, number(f[2])),
            _ => panic!(),
        }
        for t in 0..2 {
            let at = 3 + 3 * t;
            assert_eq!(surface.diffuse(t as u8), tile(f[at]), "step{i}");
            same(surface.width(t as u8), f[at + 1]);
            same(surface.height(t as u8), f[at + 2]);
        }
    }
    let payload = f64::from_bits(0x7ff8_0000_0000_0055);
    surface.set_width(0, Some(payload));
    surface.set_height(0, Some(-0.));
    assert_eq!(surface.width(0).unwrap().to_bits(), payload.to_bits());
    assert_eq!(surface.height(0).unwrap().to_bits(), (-0f64).to_bits());
    surface.set_diffuse(0, None);
    assert_eq!(surface.width(0), None);
    assert_eq!(surface.height(0), None);
}
fn drain<
    const O: usize,
    const E: usize,
    const D: usize,
    const C: usize,
    const T: usize,
    const N: usize,
    const A: usize,
>(
    engine: &mut anim::Symbols<O, E, D, C, T>,
    scene: &mut Graph<N, A>,
    bank: &mut Bank<'_, '_>,
) -> Vec<anim::Event> {
    let mut events = vec![];
    let scope = engine.current_call().unwrap();
    while let Some(event) = engine.next_event(scope, bank, scene).unwrap() {
        events.push(event)
    }
    events
}
#[test]
fn actual_catalog_and_retained_animators_share_live_materials_and_detached_overlays() {
    let mut mem = storage::<2, 4>();
    let scene = Graph::initialize(&mut mem).unwrap();
    let mut cat = MaybeUninit::uninit();
    let cat = Catalog::initialize(&mut cat);
    let mut bank = cat.bank();
    let mut engines = Box::<anim::Symbols<2, 16, 16, 16, 8>>::new_uninit();
    let engines = anim::Symbols::initialize(&mut engines).unwrap();
    for i in 1..=2 {
        scene
            .bind(Symbol(i), Construction::original(Name(i - 1)).unwrap())
            .unwrap();
        engines.register(Symbol(i)).unwrap();
    }
    let base = scene.base(Symbol(1)).unwrap();
    let original = scene.surface(base).unwrap().diffuse(0);
    engines
        .begin_play(Symbol(1), Name(0), 0., Future::Observed(11))
        .unwrap();
    drain(engines, scene, &mut bank);
    assert_eq!(scene.surface(base).unwrap().diffuse(0), original);
    engines.begin_update(Symbol(1), 0.).unwrap();
    drain(engines, scene, &mut bank);
    assert_ne!(scene.surface(base).unwrap().diffuse(0), original);
    assert!(matches!(
        texture(scene.surface(base).unwrap().diffuse(0).unwrap()),
        Some(Texture::Animation(_))
    ));
    engines
        .begin_play(Symbol(2), Name(11), 0., Future::Observed(12))
        .unwrap();
    drain(engines, scene, &mut bank);
    let overlay = scene.overlay(Symbol(2), Name(11)).unwrap();
    assert_eq!(scene.node(overlay).unwrap().mesh_scale, [0., 0.]);
    assert_eq!(scene.node(overlay).unwrap().position, [0., 0., 0.01]);
    assert_eq!(scene.child_count(Symbol(2)), 2);
    let observed = scene.surface(overlay).unwrap().diffuse(0);
    engines.begin_cancel(Symbol(2)).unwrap();
    drain(engines, scene, &mut bank);
    assert_eq!(scene.parent(overlay), Ok(None));
    assert_eq!(scene.overlay(Symbol(2), Name(11)), None);
    assert_eq!(scene.child_count(Symbol(2)), 1);
    assert!(scene.surface(overlay).is_ok());
    // Detached storage remains independent of later overlays; source cancel may
    // restore its texture, but it never frees the material behind the old callback.
    assert!(observed.is_some());
    assert!(scene.release_detached(overlay, &[overlay]).is_err());
    let mut released = false;
    while let Some(h) = engines.next_releasable() {
        let old = engines.release(h).unwrap();
        if old == overlay {
            released = true;
        }
    }
    assert!(released);
    scene.release_detached(overlay, &[]).unwrap();
    assert!(scene.node(overlay).is_err());
    engines
        .begin_play(Symbol(2), Name(11), 0., Future::Observed(13))
        .unwrap();
    drain(engines, scene, &mut bank);
    let replacement = scene.overlay(Symbol(2), Name(11)).unwrap();
    assert_ne!(overlay, replacement);
    assert!(scene.node(overlay).is_err());
    assert!(scene.surface(replacement).is_ok());
    engines.begin_cancel(Symbol(1)).unwrap();
    drain(engines, scene, &mut bank);
    assert_eq!(scene.surface(base).unwrap().diffuse(0), original);
}
#[test]
fn capacity_errors_do_not_evict_or_retarget_live_or_detached_materials() {
    let mut mem = storage::<1, 1>();
    let scene = Graph::initialize(&mut mem).unwrap();
    let mut cat = MaybeUninit::uninit();
    let cat = Catalog::initialize(&mut cat);
    let bank = cat.bank();
    let base = scene
        .bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    assert_eq!(
        scene.bind(Symbol(1), Construction::original(Name(1)).unwrap()),
        Err(Error::State)
    );
    assert_eq!(
        scene.bind(Symbol(0), Construction::original(Name(0)).unwrap()),
        Err(Error::Symbol)
    );
    let e = scene
        .create_overlay(Symbol(1), Name(11), Some(Tile(500)), 0, &bank)
        .unwrap();
    assert_eq!(
        scene.create_overlay(Symbol(1), Name(12), None, 0, &bank),
        Err(Error::Capacity)
    );
    scene.detach(e).unwrap();
    assert_eq!(
        scene.create_overlay(Symbol(1), Name(12), None, 0, &bank),
        Err(Error::Capacity)
    );
    assert!(scene.surface(e).is_ok());
    assert_eq!(scene.release_detached(base, &[]), Err(Error::Referenced));
    scene.release_detached(e, &[]).unwrap();
    let replacement = scene
        .create_overlay(Symbol(1), Name(12), Some(Tile(501)), 0, &bank)
        .unwrap();
    assert_ne!(e, replacement);
    assert_eq!(scene.node(e), Err(Error::Scene));
    assert_eq!(
        scene.surface(replacement).unwrap().diffuse(0),
        Some(Tile(501))
    );
    assert_eq!(scene.node(Element(0)), Err(Error::Scene));
    assert_eq!(scene.child_at(Symbol(1), 999), None);
}
#[test]
fn scene_arena_initializes_all768_actual_native_object_slots_in_place() {
    let mut mem = storage::<768, 64>();
    let scene = Graph::initialize(&mut mem).unwrap();
    for i in 1..=768 {
        scene
            .bind(
                Symbol(i),
                Construction::original(Name((i - 1) % 21)).unwrap(),
            )
            .unwrap();
    }
    for i in 1..=768 {
        assert_eq!(scene.child_count(Symbol(i)), 1);
        assert_eq!(scene.base(Symbol(i)), Ok(Element(u32::from(i))));
    }
    eprintln!(
        "host Graph768_64={} Surface={} Construction={} Node={}",
        std::mem::size_of::<Graph<768, 64>>(),
        std::mem::size_of::<Surface>(),
        std::mem::size_of::<Construction>(),
        std::mem::size_of::<Node>()
    );
}

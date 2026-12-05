use wanted_round::{
    symbol_animation::{self as a, Name, Scene as _, Symbol},
    symbol_catalog::Catalog,
    symbol_scene::{self as ss, animators::Animators},
    tile_animation::{Future, Material},
};
type RefSymbols = a::Symbols<2, 16, 32, 16, 8>;
type Engine = Animators<2, 16, 32, 16, 8, 8>;
struct Reference {
    symbols: Box<RefSymbols>,
    catalogs: [Box<Catalog>; 2],
    scene: Box<ss::Graph<2, 8>>,
}
fn scene() -> Box<ss::Graph<2, 8>> {
    let mut m = Box::<ss::Graph<2, 8>>::new_uninit();
    let g = ss::Graph::initialize(&mut m).unwrap();
    for s in [Symbol(1), Symbol(2)] {
        g.bind(s, ss::Construction::original(Name(0)).unwrap())
            .unwrap();
    }
    unsafe { m.assume_init() }
}
fn compare(r: &mut Reference, e: &mut Engine, g: &ss::Graph<2, 8>) {
    for s in [Symbol(1), Symbol(2)] {
        let left = r.symbols.state(s).unwrap();
        let right = e.symbols().state(s).unwrap();
        assert_eq!(format!("{left:?}"), format!("{right:?}"));
        let mut lh = [a::Handle::EMPTY; 16];
        let mut rh = lh;
        let n = r.symbols.mapped_handles(s, &mut lh).unwrap();
        assert_eq!(n, e.symbols().mapped_handles(s, &mut rh).unwrap());
        for i in 0..n {
            assert_eq!(
                r.symbols.name(lh[i]).unwrap(),
                e.symbols().name(rh[i]).unwrap()
            );
            assert_eq!(
                format!("{:?}", r.symbols.tile_snapshot(lh[i]).unwrap()),
                format!("{:?}", e.symbols().tile_snapshot(rh[i]).unwrap())
            );
        }
        let b = r.catalogs[s.0 as usize - 1].bank();
        for j in 0..22 {
            let (name, tile, fps) = e.descriptor(s, j).unwrap();
            assert_eq!(b.definitions[j].tile, tile);
            assert_eq!(b.definitions[j].name, name);
            assert_eq!(b.clips[j].fps.to_bits(), fps.to_bits());
        }
        let le = r.scene.base(s).unwrap();
        let re = g.base(s).unwrap();
        let lm = r.scene.surface(le).unwrap();
        let rm = g.surface(re).unwrap();
        for target in 0..2 {
            assert_eq!(lm.diffuse(target), rm.diffuse(target));
            assert_eq!(lm.width(target), rm.width(target));
            assert_eq!(lm.height(target), rm.height(target));
        }
    }
}
fn drain(
    r: &mut Reference,
    e: &mut Engine,
    g: &mut ss::Graph<2, 8>,
    rs: a::Scope,
    es: a::Scope,
    s: Symbol,
) {
    loop {
        let l = r
            .symbols
            .next_event(rs, &mut r.catalogs[s.0 as usize - 1].bank(), &mut *r.scene)
            .unwrap();
        let rr = e.next_event(es, g).unwrap();
        assert_eq!(l, rr);
        compare(r, e, g);
        if l.is_none() {
            break;
        }
    }
}
#[test]
fn independent_source_catalogs_match_shared_window_through_speed_aliases_delays_and_cancel() {
    let mut rm = Box::<RefSymbols>::new_uninit();
    let symbols = RefSymbols::initialize(&mut rm).unwrap();
    for s in [Symbol(1), Symbol(2)] {
        symbols.register(s).unwrap();
    }
    let mut r = Reference {
        symbols: unsafe { rm.assume_init() },
        catalogs: core::array::from_fn(|_| {
            let mut p = Box::<Catalog>::new_uninit();
            Catalog::initialize(&mut p);
            unsafe { p.assume_init() }
        }),
        scene: scene(),
    };
    let mut em = Box::<Engine>::new_uninit();
    let e = Engine::initialize(&mut em).unwrap();
    for s in [Symbol(1), Symbol(2)] {
        e.register(s).unwrap();
    }
    let mut g = scene();
    let mut id = 0;
    for round in 0..8 {
        let override_name = if round == 6 { Some(Name(21)) } else { None };
        r.symbols.set_override(Symbol(1), override_name).unwrap();
        e.set_override(Symbol(1), override_name).unwrap();
        for s in [Symbol(1), Symbol(2)] {
            let n = Name(if round % 3 == 0 {
                0
            } else if round % 3 == 1 {
                15
            } else {
                21
            });
            id += 1;
            let d = if round % 2 == 0 { 0.07 } else { 0. };
            let rs = r.symbols.begin_play(s, n, d, Future::Observed(id)).unwrap();
            let es = e.begin_play(s, n, d, Future::Observed(id)).unwrap();
            drain(&mut r, e, &mut g, rs, es, s);
        }
        for tick in 0..60 {
            for s in [Symbol(1), Symbol(2)] {
                if tick == 4 && s == Symbol(1) {
                    let fps = [70., 140., 35.][round % 3];
                    r.symbols
                        .set_speed(s, fps, &mut r.catalogs[0].bank())
                        .unwrap();
                    e.set_speed(s, fps).unwrap();
                    compare(&mut r, e, &g);
                }
                let rs = r.symbols.begin_update(s, 0.033).unwrap();
                let es = e.begin_update(s, 0.033).unwrap();
                drain(&mut r, e, &mut g, rs, es, s);
            }
        }
        for s in [Symbol(1), Symbol(2)] {
            let rs = r.symbols.begin_cancel(s).unwrap();
            let es = e.begin_cancel(s).unwrap();
            drain(&mut r, e, &mut g, rs, es, s);
        }
    }
    assert!(e.speed_overrides() > 0);
}
#[test]
fn sparse_descriptor_capacity_does_not_evict_another_object_or_alias() {
    use wanted_round::symbol_catalog::instances::Catalogs;
    let mut m = Box::<Catalogs<2, 1>>::new_uninit();
    let c = Catalogs::initialize(&mut m).unwrap();
    for s in [Symbol(1), Symbol(2)] {
        c.register(s).unwrap();
    }
    c.bank(Symbol(1)).unwrap().clips[0].fps = 70.;
    c.flush().unwrap();
    assert_eq!(c.speed_overrides(), 1);
    assert_eq!(c.bank(Symbol(2)).unwrap().clips[0].fps, 35.);
    c.bank(Symbol(2)).unwrap().clips[15].fps = 140.;
    assert_eq!(c.flush(), Err(a::Error::Capacity));
    assert_eq!(c.speed_overrides(), 1);
    // The caller can repair an uncommitted working copy; no other object's
    // descriptor was changed or evicted by the rejected flush.
    c.bank(Symbol(2)).unwrap().clips[15].fps = 35.;
    c.flush().unwrap();
    assert_eq!(c.bank(Symbol(1)).unwrap().clips[0].fps, 70.);
    assert_eq!(c.bank(Symbol(1)).unwrap().clips[15].fps, 35.);
}

#[test]
fn actual_named_engine_matches_original_per_object_setspeed_snapshots() {
    let text = include_str!("fixtures/symbol_registrations/independent-catalogs.json");
    let expected: Vec<Vec<f64>> = text
        .split("\"fps\": [")
        .skip(1)
        .map(|block| {
            block
                .split_once("]\n    }")
                .unwrap()
                .0
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .filter(|s| !s.is_empty())
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(expected.len(), 7);
    let mut m = Box::<Engine>::new_uninit();
    let e = Engine::initialize(&mut m).unwrap();
    e.register(Symbol(1)).unwrap();
    e.register(Symbol(2)).unwrap();
    let mut graph = scene();
    fn play(e: &mut Engine, g: &mut ss::Graph<2, 8>, s: Symbol, n: Name) {
        let scope = e.begin_play(s, n, 0., Future::Silent).unwrap();
        while e.next_event(scope, g).unwrap().is_some() {}
    }
    for (stage, values) in expected.iter().enumerate() {
        match stage {
            0 => {}
            1 => {
                play(e, &mut graph, Symbol(1), Name(0));
                play(e, &mut graph, Symbol(2), Name(0));
                e.set_speed(Symbol(1), 70.).unwrap()
            }
            2 => {
                play(e, &mut graph, Symbol(1), Name(15));
                e.set_speed(Symbol(1), 140.).unwrap()
            }
            3 => {
                let scope = e.begin_cancel(Symbol(1)).unwrap();
                while e.next_event(scope, &mut *graph).unwrap().is_some() {}
                e.set_speed(Symbol(1), 35.).unwrap()
            }
            4 => {
                play(e, &mut graph, Symbol(1), Name(0));
                e.set_speed(Symbol(1), 35.).unwrap()
            }
            5 => e.set_speed(Symbol(2), 105.).unwrap(),
            6 => {
                play(e, &mut graph, Symbol(1), Name(21));
                e.set_speed(Symbol(1), 60.).unwrap()
            }
            _ => unreachable!(),
        }
        assert_eq!(values.len(), 44);
        for symbol in 0..2 {
            for index in 0..22 {
                assert_eq!(
                    e.descriptor(Symbol(symbol as u16 + 1), index).unwrap().2,
                    values[symbol * 22 + index],
                    "stage{stage} symbol{symbol} descriptor{index}"
                )
            }
        }
    }
}

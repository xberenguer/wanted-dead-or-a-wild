use wanted_round::{
    symbol_scene::{self as scene, uv::*},
    tile_animation::{Material, Tile},
};
fn number(s: &str) -> Option<f64> {
    match s {
        "-" => None,
        "Inf" => Some(f64::INFINITY),
        "-Inf" => Some(f64::NEG_INFINITY),
        "NaN" => Some(f64::NAN),
        s => Some(s.parse().unwrap()),
    }
}
fn same(a: f64, b: f64, context: &str) {
    if b.is_nan() {
        assert!(a.is_nan(), "{context}: expected NaN, got {a}");
    } else if !b.is_finite() || b == 0. {
        assert_eq!(a.to_bits(), b.to_bits(), "{context}");
    } else {
        assert!(
            (a - b).abs() <= 1e-14 * (1. + b.abs()),
            "{context}: {a:.17} != {b:.17}"
        );
    }
}
#[test]
fn all629_literal_atlas_loader_regions_match_native_texture_keys() {
    let mut count = 0;
    for line in include_str!("fixtures/symbol_uv/regions.tsv").lines() {
        let v: Vec<i32> = line.split('\t').map(|v| v.parse().unwrap()).collect();
        assert_eq!(v.len(), 11);
        let tile = Tile(v[0] as u32);
        let r = region(tile).unwrap();
        assert_eq!(
            [
                i32::from(r.atlas[0]),
                i32::from(r.atlas[1]),
                i32::from(r.xy[0]),
                i32::from(r.xy[1]),
                i32::from(r.size[0]),
                i32::from(r.size[1]),
                i32::from(r.offset[0]),
                i32::from(r.offset[1]),
                i32::from(r.original[0]),
                i32::from(r.original[1])
            ],
            v[1..]
        );
        assert!(scene::texture(tile).is_some());
        count += 1;
    }
    assert_eq!(count, 629);
    for line in include_str!("fixtures/symbol_uv/routes.tsv").lines() {
        let v: Vec<_> = line.split('\t').collect();
        let key: u32 = v[0].parse().unwrap();
        if v[1] == "symbols" {
            let name = wanted_round::symbol_animation::Name((key - 65536) as u16);
            assert_eq!(scene::static_tile(name), Some(Tile(key)));
        } else {
            assert_eq!(
                wanted_round::symbol_catalog::atlas(Tile(key)),
                Some((v[1], v[2].parse().unwrap()))
            );
        }
    }

    for key in [0, 609, 65535, 65557, u32::MAX] {
        assert!(region(Tile(key)).is_none());
    }
}
#[test]
fn all1013_literal_uv_property_and_shader_uniform_cases_match() {
    let mut count = 0;
    let mut mirror = 0;
    for line in include_str!("fixtures/symbol_uv/cases.tsv").lines() {
        let words: Vec<_> = line.split('\t').collect();
        let v: Vec<_> = words.iter().map(|s| number(s)).collect();
        let n = |i: usize| v[i].unwrap();
        let r = region(Tile(n(1) as u32)).unwrap();
        let mut p = Properties::CONSTRUCTOR;
        p.fixed_width = v[2];
        p.fixed_height = v[3];
        p.repeat = Vector([v[4], v[5], v[6], v[7]]);
        for (i, target) in [&mut p.position, &mut p.scale, &mut p.margin, &mut p.offset]
            .into_iter()
            .enumerate()
        {
            target.0[2] = v[11 + i * 2];
            target.0[3] = v[12 + i * 2];
        }
        p.calculate(r);
        for (i, a) in p
            .position
            .0
            .into_iter()
            .chain(p.scale.0)
            .chain(p.margin.0)
            .chain(p.offset.0)
            .chain(p.repeat.0)
            .enumerate()
        {
            match (a, v[19 + i]) {
                (Some(a), Some(b)) => same(a, b, &format!("properties case{} field{i}", n(0))),
                (None, None) => {}
                _ => panic!("nullable property case{} field{i}", n(0)),
            }
        }
        let settings = Settings {
            rotation: n(8),
            fit: n(9) != 0.,
            wrap: match n(10) as u8 {
                0 => Wrap::Clamp,
                1 => Wrap::Repeat,
                _ => Wrap::Mirror,
            },
        };
        let result = p.uniforms(r, settings);
        if n(39) == 1. {
            assert_eq!(result.unwrap_err(), Error::Mirror);
            mirror += 1;
        } else {
            let u = result.unwrap();
            let actual = std::iter::once(if u.repeat_enabled { 1. } else { 0. })
                .chain(u.repeat)
                .chain(u.domain_intervals)
                .chain(u.domain_offsets)
                .chain(u.tile_positions)
                .chain(u.tile_offsets)
                .chain(u.bounds)
                .chain(u.clamp_bounds)
                .chain(u.tile_rotation)
                .chain([u.rotation, u.fit]);
            assert_eq!(words.len(), 70);
            for (i, a) in actual.enumerate() {
                same(a, n(40 + i), &format!("uniform case{} field{i}", n(0)));
            }
        }
        count += 1;
    }
    assert_eq!(count, 1013);
    assert!(mirror > 0);
}
#[test]
fn actual_surface_slots_dimensions_nulls_and_actor_vector_tails_are_independent() {
    let mut s = scene::Surface::new(Some(Tile(1)), Some(350.), Some(193.5));
    s.set_diffuse(1, Some(Tile(608)));
    s.set_width(1, Some(517.25));
    let mut prior = Properties::CONSTRUCTOR;
    prior.position.0[2] = Some(0.3125);
    prior.offset.0[2] = Some(-0.5);
    prior.repeat = Vector([Some(2.), Some(1.), Some(3.), None]);
    let a = resolve(&s, 0, prior, Settings::CONSTRUCTOR)
        .unwrap()
        .unwrap();
    let b = resolve(&s, 1, prior, Settings::CONSTRUCTOR)
        .unwrap()
        .unwrap();
    assert_eq!(a.tile, Tile(1));
    assert_eq!(b.tile, Tile(608));
    assert_eq!(a.properties.fixed_width, Some(350.));
    assert_eq!(b.properties.fixed_width, Some(517.25));
    assert_eq!(b.properties.fixed_height, None);
    assert_eq!(a.properties.position.0[2], Some(0.3125));
    assert_eq!(a.uniforms.tile_positions[2], 0.8125);
    assert_eq!(a.uniforms.repeat, [2., 1., 3.]);
    assert!(a.uniforms.repeat_enabled);
    s.set_diffuse(0, None);
    assert!(
        resolve(&s, 0, prior, Settings::CONSTRUCTOR)
            .unwrap()
            .is_none()
    );
    assert_eq!(s.width(0), None);
    assert!(
        resolve(&s, 1, prior, Settings::CONSTRUCTOR)
            .unwrap()
            .is_some()
    );
    assert_eq!(
        resolve(&s, 2, prior, Settings::CONSTRUCTOR).unwrap_err(),
        Error::Target
    );
    s.set_diffuse(0, Some(Tile(9999)));
    assert_eq!(
        resolve(&s, 0, prior, Settings::CONSTRUCTOR).unwrap_err(),
        Error::Texture
    );
    // Source checks explicit repeat before consulting Mirror; do not reject this branch.
    let mut t = Settings::CONSTRUCTOR;
    t.wrap = Wrap::Mirror;
    assert!(a.properties.uniforms(a.region, t).unwrap().repeat_enabled);
}
#[test]
fn retained_animators_project_their_current_material_through_original_atlas_uniforms() {
    use wanted_round::{
        symbol_animation::{self as anim, Bank, Name, Scene, Symbol},
        symbol_catalog::Catalog,
        symbol_scene::{
            Construction, INITIAL_PASS,
            compact::Graph,
            sampler::{self, Camera, Extras, Holder},
        },
        text_presentation::resources::matrix::Affine,
        tile_animation::Future,
    };
    fn drain(
        a: &mut anim::Symbols<1, 8, 8, 8, 8>,
        scene: &mut Graph<1, 4, 16, 16>,
        bank: &mut Bank<'_, '_>,
    ) {
        let scope = a.current_call().unwrap();
        while a.next_event(scope, bank, scene).unwrap().is_some() {}
    }
    for name in 0..22 {
        let mut mem = Box::<Graph<1, 4, 16, 16>>::new_uninit();
        let scene = Graph::initialize(&mut mem).unwrap();
        scene
            .bind(Symbol(1), Construction::original(Name(0)).unwrap())
            .unwrap();
        let mut cat = Box::<Catalog>::new_uninit();
        let catalog = Catalog::initialize(&mut cat);
        let mut bank = catalog.bank();
        let mut mema = Box::<anim::Symbols<1, 8, 8, 8, 8>>::new_uninit();
        let a = anim::Symbols::initialize(&mut mema).unwrap();
        a.register(Symbol(1)).unwrap();
        a.begin_play(Symbol(1), Name(name), 0., Future::Observed(1))
            .unwrap();
        drain(a, scene, &mut bank);
        for _ in 0..64 {
            a.begin_update(Symbol(1), 1. / 60.).unwrap();
            drain(a, scene, &mut bank);
            let usage = scene.usage();
            for i in 0..scene.child_count(Symbol(1)) {
                let Some(packet) = sampler::sample(
                    scene,
                    Symbol(1),
                    i,
                    Holder {
                        world: Affine::IDENTITY,
                        visible: true,
                        attached: true,
                        emission: 37,
                    },
                    Extras::CONSTRUCTOR,
                    Camera {
                        rows: [
                            [1., 0., 0., 0.],
                            [0., 1., 0., 0.],
                            [0., 0., 1., 0.],
                            [0., 0., 0., 1.],
                        ],
                        reverse_depth: false,
                    },
                    [466., 466.],
                    INITIAL_PASS,
                    false,
                )
                .unwrap() else {
                    continue;
                };
                let m = resolve(
                    &packet.surface,
                    0,
                    Properties::CONSTRUCTOR,
                    Settings::CONSTRUCTOR,
                )
                .unwrap()
                .unwrap();
                assert_eq!(m.region.original, [350, 350]);
                assert!(m.uniforms.bounds.into_iter().all(f64::is_finite));
                assert_eq!(Some(m.tile), packet.surface.diffuse(0));
            }
            assert_eq!(scene.usage(), usage);
            scene.audit().unwrap();
        }
    }
}

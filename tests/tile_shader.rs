use wanted_round::{
    symbol_scene::{
        Surface,
        shader::*,
        uv::{self, Properties, Settings, Vector, Wrap},
    },
    tile_animation::{Material, Tile},
};
fn number(s: &str) -> Option<f64> {
    if s == "-" {
        None
    } else {
        Some(s.parse().unwrap())
    }
}
fn close(a: f64, b: f64, context: &str) {
    assert!(
        (a - b).abs() <= 2e-13 * (1. + b.abs()),
        "{context}: {a:.17} != {b:.17}"
    )
}
fn texture(i: usize, [u, v]: [f64; 2]) -> [f64; 4] {
    [
        u,
        v,
        u * 0.25 + v * 0.5 + i as f64 * 0.125,
        0.2 + i as f64 * 0.35 + u * 0.1 + v * 0.15,
    ]
}
#[test]
fn all1536_original_ast_vertex_fragment_cases_match_actual_material_uniforms() {
    let mut cases = 0;
    let mut outside = 0;
    let mut two_samples = 0;
    for line in include_str!("fixtures/tile_shader/cases.tsv").lines() {
        let words: Vec<_> = line.split('\t').collect();
        assert_eq!(words.len(), 41);
        let v: Vec<_> = words.iter().map(|s| number(s)).collect();
        let n = |i: usize| v[i].unwrap();
        let count = n(1) as usize;
        let mut uniforms = Vec::new();
        for i in 0..count {
            let surface = Surface::new(Some(Tile(n(2 + i) as u32)), v[4 + i * 2], v[5 + i * 2]);
            let mut p = Properties::CONSTRUCTOR;
            p.repeat = Vector([Some(n(8 + i * 2)), Some(n(9 + i * 2)), Some(0.), None]);
            let s = Settings {
                rotation: n(12),
                fit: n(13) != 0.,
                wrap: if n(14 + i) == 0. {
                    Wrap::Clamp
                } else {
                    Wrap::Repeat
                },
            };
            uniforms.push(uv::resolve(&surface, 0, p, s).unwrap().unwrap().uniforms);
        }
        let program = Program::new(&uniforms, Globals::from_uniforms(&uniforms[0])).unwrap();
        let varying = program.vertex([n(16), n(17)]);
        let borrowed = Program::bound(
            &uniforms[0],
            uniforms.get(1),
            Globals::from_uniforms(&uniforms[0]),
        );
        assert_eq!(varying, borrowed.vertex([n(16), n(17)]));
        for (i, a) in varying
            .quad
            .into_iter()
            .chain(varying.calculated)
            .chain(varying.domain)
            .enumerate()
        {
            close(a, n(22 + i), &format!("vertex{}:{i}", n(0)))
        }
        match varying.domain2 {
            Some(d) => {
                close(d[0], n(28), "domain2x");
                close(d[1], n(29), "domain2y")
            }
            None => {
                assert!(v[28].is_none() && v[29].is_none());
            }
        }
        let mut calls = Vec::new();
        let rgba = program
            .shade(varying, [n(18), n(19), n(20), n(21)], |i, uv| {
                calls.push((i, uv));
                Ok::<_, ()>(texture(i, uv))
            })
            .unwrap();
        let borrowed_rgba = borrowed
            .shade(varying, [n(18), n(19), n(20), n(21)], |i, uv| {
                Ok::<_, ()>(texture(i, uv))
            })
            .unwrap();
        assert_eq!(rgba, borrowed_rgba);
        assert_eq!(calls.len(), n(30) as usize);
        if count == 1 {
            let address = program.single_texture_uv(varying).unwrap();
            assert_eq!(address.is_some(), !calls.is_empty());
            if let Some(uv) = address {
                close(uv[0], n(32), "single original samplex");
                close(uv[1], n(33), "single original sampley");
            }
        } else {
            assert_eq!(program.single_texture_uv(varying), Err(Error::TextureCount));
        }
        outside += usize::from(calls.is_empty());
        two_samples += usize::from(calls.len() == 2);
        for (i, (index, uv)) in calls.iter().enumerate() {
            assert_eq!(*index, n(31 + i * 3) as usize);
            close(uv[0], n(32 + i * 3), "samplex");
            close(uv[1], n(33 + i * 3), "sampley")
        }
        for (i, a) in rgba.into_iter().enumerate() {
            close(a, n(37 + i), &format!("rgba{}:{i}", n(0)))
        }
        cases += 1;
    }
    assert_eq!(cases, 1536);
    assert!(outside > 0 && two_samples > 0);
}
fn plain() -> uv::Uniforms {
    let r = uv::Region {
        atlas: [4, 4],
        xy: [0, 0],
        size: [4, 4],
        offset: [0, 0],
        original: [4, 4],
    };
    let mut p = Properties::CONSTRUCTOR;
    p.calculate(r);
    p.uniforms(r, Settings::CONSTRUCTOR).unwrap()
}
#[test]
fn boundaries_are_inclusive_before_half_texel_clamp_and_negative_repeats_use_floor() {
    let mut u = plain();
    assert_eq!(texture_uv(&u, [0., 0.]), Some([0.125, 0.125]));
    assert_eq!(texture_uv(&u, [1., 1.]), Some([0.875, 0.875]));
    assert_eq!(texture_uv(&u, [-1e-15, 0.5]), None);
    assert_eq!(texture_uv(&u, [1. + 1e-15, 0.5]), None);
    u.repeat_enabled = true;
    assert_eq!(texture_uv(&u, [-0.25, -0.75]), Some([0.75, 0.25]));
    assert_eq!(texture_uv(&u, [-1., 1.]), Some([0.125, 0.125]));
    u.domain_intervals[0] = 0.;
    assert_eq!(texture_uv(&u, [0.5, 0.5]), None);
    assert_eq!(texture_uv(&u, [f64::NAN, 0.5]), None);
}
#[test]
fn two_texture_rgba_mix_and_pixel_modulation_follow_original_shader_not_source_over() {
    let tiles = [plain(), plain()];
    let p = Program::new(&tiles, Globals::from_uniforms(&tiles[0])).unwrap();
    let v = p.vertex([0.5, 0.5]);
    let mut calls = Vec::new();
    let color = p
        .shade(v, [1., 1., 1., 0.8], |i, _| {
            calls.push(i);
            Ok::<_, ()>(if i == 0 {
                [0.2, 0.4, 0.6, 0.25]
            } else {
                [0.8, 0.5, 0.1, 0.5]
            })
        })
        .unwrap();
    assert_eq!(calls, [0, 1]);
    for (a, b) in color.into_iter().zip([0.5, 0.45, 0.35, 0.3]) {
        close(a, b, "mix")
    }
    assert_ne!(color[3], 0.625 * 0.8);
}
#[test]
fn invalid_programs_mismatched_varyings_and_sampler_errors_do_not_fabricate_pixels() {
    let tiles = [plain(), plain(), plain()];
    assert!(matches!(
        Program::new(&[], Globals::from_uniforms(&tiles[0])),
        Err(Error::TextureCount)
    ));
    assert!(matches!(
        Program::new(&tiles, Globals::from_uniforms(&tiles[0])),
        Err(Error::TextureCount)
    ));
    let p = Program::new(&tiles[..2], Globals::from_uniforms(&tiles[0])).unwrap();
    let mut v = p.vertex([0.5, 0.5]);
    let mut calls = 0;
    assert_eq!(
        p.shade(v, [1.; 4], |_, _| {
            calls += 1;
            Err::<[f64; 4], _>("read")
        }),
        Err(DrawError::Sample("read"))
    );
    assert_eq!(calls, 1);
    v.domain2 = None;
    assert_eq!(
        p.shade(v, [1.; 4], |_, _| { panic!("mismatch sampled") }),
        Err::<[f64; 4], DrawError<()>>(DrawError::Program(Error::Varyings))
    );
}

#[test]
fn actual_retained_scene_camera_and_uv_states_feed_source_fragment_equations_without_mutation() {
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
                let m = uv::resolve(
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
                // A controlled texture leaf checks the actual shared-state
                // bridge, not source artwork/filtering or raster coverage.
                let uniforms = [m.uniforms];
                let program = wanted_round::symbol_scene::shader::Program::new(
                    &uniforms,
                    wanted_round::symbol_scene::shader::Globals::from_uniforms(&uniforms[0]),
                )
                .unwrap();
                for input in [[0., 0.], [0.5, 0.5], [1., 1.]] {
                    let color = program
                        .shade(program.vertex(input), [1.; 4], |_, _| Ok::<_, ()>([1.; 4]))
                        .unwrap();
                    assert!(color == [0.; 4] || color == [1.; 4]);
                }
            }
            assert_eq!(scene.usage(), usage);
            scene.audit().unwrap();
        }
    }
}

#[test]
fn single_texture_address_rejects_extra_varyings_and_preserves_transparency() {
    let surface = Surface::new(Some(Tile(0x10000)), Some(350.), Some(350.));
    let u = uv::resolve(&surface, 0, Properties::CONSTRUCTOR, Settings::CONSTRUCTOR)
        .unwrap()
        .unwrap()
        .uniforms;
    let uniforms = [u];
    let program = Program::new(&uniforms, Globals::from_uniforms(&u)).unwrap();
    let mut v = program.vertex([0.5, 0.5]);
    v.domain2 = Some([0.; 2]);
    assert_eq!(program.single_texture_uv(v), Err(Error::Varyings));
    v.domain2 = None;
    v.domain = [f64::NAN, 0.];
    assert_eq!(program.single_texture_uv(v), Ok(None));
    v.domain = [f64::INFINITY, 0.];
    assert_eq!(program.single_texture_uv(v), Ok(None));
}

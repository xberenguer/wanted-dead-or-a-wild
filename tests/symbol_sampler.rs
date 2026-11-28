use std::mem::MaybeUninit;
use wanted_round::{
    reel_objects::{Fresh, Provenance, Registration, Retained, depth},
    symbol_animation::{Name, Scene, Symbol},
    symbol_scene::{Construction, INITIAL_PASS, compact::Graph, sampler::*},
    text_presentation::resources::matrix::Affine,
    tile_animation::Material,
};
fn camera() -> Camera {
    Camera {
        rows: [
            [
                4.510708503659803,
                0.,
                -0.000004510708503659803,
                0.00004510708503659802,
            ],
            [0., 4.510708503662058, 0., 0.],
            [
                -0.000001010101010100505,
                0.,
                -1.010101010100505,
                9.09090909090404,
            ],
            [-9.999999999995e-7, 0., -0.9999999999995, 9.999999999995],
        ],
        reverse_depth: false,
    }
}
fn transform(v: &[f64]) -> Transform {
    Transform {
        position: v[..3].try_into().unwrap(),
        scale: v[3..6].try_into().unwrap(),
        rotation: v[6..10].try_into().unwrap(),
    }
}
fn optional(v: &[f64]) -> Option<Affine> {
    if v[0] == 0. {
        None
    } else {
        Some(transform(&v[1..]).affine().unwrap())
    }
}
fn close(a: f64, b: f64) {
    assert!(a.is_finite() && b.is_finite());
    let tolerance = 1e-12 * (1. + b.abs());
    assert!(
        (a - b).abs() <= tolerance,
        "{a:.17} != {b:.17} diff={}",
        (a - b).abs()
    );
}
#[test]
fn all320_original_world_and_camera_cases_match_the_draw_only_scene_bridge() {
    let mut max_error = 0f64;
    for line in include_str!("fixtures/symbol_sampler/cases.tsv").lines() {
        let v: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        assert_eq!(v.len(), 127);
        let index = v[0] as usize;
        let ancestor = transform(&v[1..11]).affine().unwrap();
        let holder_world = compose(transform(&v[11..21]), Some(ancestor), None, None, 0).unwrap();
        let element = transform(&v[21..31]);
        let mesh = transform(&v[31..41]);
        let extras = Extras {
            element_scale: element.scale,
            element_rotation: element.rotation,
            mesh_position: mesh.position,
            mesh_rotation: mesh.rotation,
            mesh_scale_z: mesh.scale[2],
            element_follow: optional(&v[43..54]),
            mesh_follow: optional(&v[54..65]),
            element_default: optional(&v[65..76]),
            mesh_default: optional(&v[76..87]),
        };
        let mut memory = Box::<Graph<1, 0, 4, 4>>::new_uninit();
        let scene = Graph::initialize(&mut memory).unwrap();
        let e = scene
            .bind(Symbol(1), Construction::original(Name(0)).unwrap())
            .unwrap();
        let n = scene.node_mut(e).unwrap();
        n.position = element.position;
        n.mesh_scale = [mesh.scale[0], mesh.scale[1]];
        n.flags = v[41] as u32 | 2;
        n.mesh_flags = v[42] as u32 | 2;
        let before = scene.usage();
        let packet = sample(
            scene,
            Symbol(1),
            0,
            Holder {
                world: holder_world,
                visible: true,
                attached: true,
                emission: 17,
            },
            extras,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(before, scene.usage(), "draw allocated state case{index}");
        scene.audit().unwrap();
        for (a, b) in packet.world.rows.iter().flatten().zip(&v[87..99]) {
            assert_eq!(a.to_bits(), b.to_bits(), "matrix bits case{index}");
            close(*a, *b);
            max_error = max_error.max((a - b).abs());
        }
        for (a, b) in packet.origin.into_iter().zip(&v[99..102]) {
            close(a, *b)
        }
        close(packet.key.depth, v[102]);
        for (i, p) in QUAD.into_iter().enumerate() {
            let w = packet.world.point(p);
            for (a, b) in w.into_iter().zip(&v[103 + i * 6..106 + i * 6]) {
                close(a, *b)
            }
            let out = packet.corners[i];
            for (a, b) in [out.x, out.y, out.depth]
                .into_iter()
                .zip(&v[106 + i * 6..109 + i * 6])
            {
                close(a, *b)
            }
        }
        assert_eq!(
            packet.surface.diffuse(0),
            scene.surface(e).unwrap().diffuse(0)
        );
    }
    eprintln!("320 literal world/camera cases max_matrix_abs_error={max_error}");
}
#[test]
fn camera_rounding_matches_original_js_negative_halves_and_negative_zero() {
    let identity = Camera {
        rows: [
            [1., 0., 0., 0.],
            [0., 1., 0., 0.],
            [0., 0., 1., 0.],
            [0., 0., 0., 1.],
        ],
        reverse_depth: false,
    };
    for line in include_str!("fixtures/symbol_sampler/round.tsv").lines() {
        let v: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        let p = identity.project([v[0], 0., 0.], [1., 1.], true).unwrap();
        for (a, b) in [p.x, p.y, p.depth].into_iter().zip(&v[1..]) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }
}
#[test]
fn source_alpha_depth_and_layer_order_matches_both_camera_directions() {
    for line in include_str!("fixtures/symbol_sampler/sort.tsv").lines() {
        let v: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        assert_eq!(v.len(), 193);
        let mut camera = camera();
        camera.reverse_depth = v[0] != 0.;
        let mut keys = vec![];
        for row in v[1..161].chunks_exact(5) {
            let id = row[0] as u32;
            keys.push(Key {
                element: wanted_round::symbol_animation::Element(id + 1),
                symbol: Symbol(id as u16 + 1),
                layer: row[1] as i32,
                depth: camera.depth(row[2..5].try_into().unwrap()).unwrap(),
                holder_emission: u64::from(id + 1),
                child_index: 0,
            });
        }
        sort(&mut keys, camera.reverse_depth).unwrap();
        assert_eq!(
            keys.iter().map(|k| k.element.0 - 1).collect::<Vec<_>>(),
            v[161..].iter().map(|&x| x as u32).collect::<Vec<_>>()
        );
    }
}
#[test]
fn actual_retained_pose_visibility_z_and_emission_feed_the_scene_without_cell_snapping() {
    let mut mm = Box::<Retained<4, 1>>::new_uninit();
    let model = Retained::initialize(
        &mut mm,
        &[Registration {
            kind: 0,
            preallocate: 1,
        }],
        Provenance::NativePolicy { sha256: [1; 32] },
    )
    .unwrap();
    let h = model
        .checkout(
            0,
            Fresh {
                x: 0.137,
                y: -0.913,
                z: 0.0027,
                resting_z: 0.,
                visible: true,
                layer: 0,
                flags: 0,
                stenciled: Some(false),
            },
        )
        .unwrap();
    model.parent_write(h, true).unwrap();
    let mut memory = Box::<Graph<4, 4, 8, 8>>::new_uninit();
    let scene = Graph::initialize(&mut memory).unwrap();
    let symbol = Symbol::pooled(h);
    scene
        .bind(symbol, Construction::original(Name(0)).unwrap())
        .unwrap();
    let ancestor = Affine::trs([0.01, -0.07, 0.], [1.; 3]);
    let state = model.state(h).unwrap();
    let holder = Holder::retained(state, ancestor, [1.; 3], [0., 0., 0., 1.]).unwrap();
    let p = sample(
        scene,
        symbol,
        0,
        holder,
        Extras::CONSTRUCTOR,
        camera(),
        [466., 466.],
        INITIAL_PASS,
        false,
    )
    .unwrap()
    .unwrap();
    close(p.origin[0], 0.147);
    close(p.origin[1], -0.983);
    close(p.origin[2], 0.0027);
    assert_eq!(p.key.holder_emission, state.pose.emission);
    let before = state.pose;
    let _ = sample(
        scene,
        symbol,
        0,
        holder,
        Extras::CONSTRUCTOR,
        camera(),
        [466., 466.],
        INITIAL_PASS,
        false,
    )
    .unwrap();
    assert_eq!(before, model.state(h).unwrap().pose);
    model
        .depth_event(depth::Event::Position {
            object: h,
            x: 0.219,
            y: -0.721,
        })
        .unwrap();
    model
        .depth_event(depth::Event::ZWrite {
            object: h,
            z: 0.041,
        })
        .unwrap();
    let changed =
        Holder::retained(model.state(h).unwrap(), ancestor, [1.; 3], [0., 0., 0., 1.]).unwrap();
    let q = sample(
        scene,
        symbol,
        0,
        changed,
        Extras::CONSTRUCTOR,
        camera(),
        [466., 466.],
        INITIAL_PASS,
        false,
    )
    .unwrap()
    .unwrap();
    close(q.origin[0], 0.229);
    close(q.origin[1], -0.791);
    close(q.origin[2], 0.041);
    assert_ne!(p.key.depth, q.key.depth);
    model
        .depth_event(depth::Event::Visibility {
            object: h,
            visible: false,
        })
        .unwrap();
    let invisible =
        Holder::retained(model.state(h).unwrap(), ancestor, [1.; 3], [0., 0., 0., 1.]).unwrap();
    assert!(
        sample(
            scene,
            symbol,
            0,
            invisible,
            Extras::CONSTRUCTOR,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            false
        )
        .unwrap()
        .is_none()
    );
}
#[test]
fn child_ties_reverse_real_emission_and_sampling_never_advances_animation_or_ownership() {
    let mut m = Box::<Graph<2, 4, 8, 8>>::new_uninit();
    let g = Graph::initialize(&mut m).unwrap();
    let mut cat = MaybeUninit::uninit();
    let cat = wanted_round::symbol_catalog::Catalog::initialize(&mut cat);
    let bank = cat.bank();
    g.bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    let a = g
        .create_overlay(Symbol(1), Name(99), None, 0, &bank)
        .unwrap();
    let b = g
        .create_overlay(Symbol(1), Name(98), None, 0, &bank)
        .unwrap();
    let holder = Holder {
        world: Affine::IDENTITY,
        visible: true,
        attached: true,
        emission: 9,
    };
    let usage = g.usage();
    let mut keys = vec![];
    for i in 0..3 {
        let p = sample(
            g,
            Symbol(1),
            i,
            holder,
            Extras::CONSTRUCTOR,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            false,
        )
        .unwrap()
        .unwrap();
        keys.push(p.key);
    }
    sort(&mut keys, false).unwrap();
    assert_eq!(
        keys.iter().map(|k| k.element).collect::<Vec<_>>(),
        vec![b, a, g.base(Symbol(1)).unwrap()]
    );
    assert_eq!(usage, g.usage());
    g.audit().unwrap();
}
#[test]
fn visibility_static_and_absolute_follow_guards_do_not_invent_a_default_pose() {
    let mut m = Box::<Graph<1, 0, 4, 4>>::new_uninit();
    let g = Graph::initialize(&mut m).unwrap();
    let e = g
        .bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    let holder = Holder {
        world: Affine::IDENTITY,
        visible: true,
        attached: true,
        emission: 1,
    };
    g.node_mut(e).unwrap().flags |= 4 | 128;
    assert!(
        sample(
            g,
            Symbol(1),
            0,
            holder,
            Extras::CONSTRUCTOR,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            false
        )
        .unwrap()
        .is_none()
    );
    assert!(
        sample(
            g,
            Symbol(1),
            0,
            holder,
            Extras::CONSTRUCTOR,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            true
        )
        .unwrap()
        .is_some()
    );
    assert_eq!(
        compose(Transform::IDENTITY, None, Some(Affine::IDENTITY), None, 8),
        Err(Error::MissingParent)
    );
    assert_eq!(
        camera().project([0.; 3], [0., 466.], false),
        Err(Error::Input)
    );
    let mut invalid = camera();
    invalid.rows[3] = [0.; 4];
    assert_eq!(
        invalid.project([0.; 3], [466.; 2], false),
        Err(Error::Projection)
    );
    assert_eq!(
        compose(
            Transform {
                position: [f64::NAN, 0., 0.],
                ..Transform::IDENTITY
            },
            None,
            None,
            None,
            0
        ),
        Err(Error::Input)
    );
    assert_eq!(source_name(16), None);
}

#[test]
fn original_plane_vertices_uvs_and_triangle_indices_match() {
    let v: Vec<f64> = include_str!("fixtures/symbol_sampler/primitive.tsv")
        .trim()
        .split('\t')
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(v.len(), 26);
    for i in 0..4 {
        assert_eq!(&QUAD[i], &v[i * 5..i * 5 + 3]);
        assert_eq!(&UV[i], &v[i * 5 + 3..i * 5 + 5]);
    }
    assert_eq!(
        TRIANGLES.into_iter().flatten().collect::<Vec<_>>(),
        v[20..].iter().map(|&x| x as usize).collect::<Vec<_>>()
    );
}
#[test]
fn all512_literal_emit_cases_distinguish_parent_traversal_from_mesh_emission() {
    let mut m = Box::<Graph<1, 0, 4, 4>>::new_uninit();
    let g = Graph::initialize(&mut m).unwrap();
    let e = g
        .bind(Symbol(1), Construction::original(Name(0)).unwrap())
        .unwrap();
    let holder = Holder {
        world: Affine::IDENTITY,
        visible: true,
        attached: true,
        emission: 1,
    };
    for line in include_str!("fixtures/symbol_sampler/visibility.tsv").lines() {
        let v: Vec<u32> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        {
            let n = g.node_mut(e).unwrap();
            n.flags = v[0];
            n.mesh_flags = 2;
        }
        let parent = sample(
            g,
            Symbol(1),
            0,
            holder,
            Extras::CONSTRUCTOR,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            v[1] != 0,
        )
        .unwrap();
        assert_eq!(
            parent.is_some(),
            v[2] != 0,
            "parent flags{} static{}",
            v[0],
            v[1]
        );
        {
            let n = g.node_mut(e).unwrap();
            n.flags = 2;
            n.mesh_flags = v[0];
        }
        let mesh = sample(
            g,
            Symbol(1),
            0,
            holder,
            Extras::CONSTRUCTOR,
            camera(),
            [466., 466.],
            INITIAL_PASS,
            v[1] != 0,
        )
        .unwrap();
        assert_eq!(
            mesh.is_some(),
            v[3] != 0,
            "mesh flags{} static{}",
            v[0],
            v[1]
        );
    }
}

#[test]
fn exact_sort_provenance_ties_preserve_source_pass_prepend_order() {
    let mut keys = (1..=4)
        .map(|i| Key {
            element: wanted_round::symbol_animation::Element(i),
            symbol: Symbol(1),
            layer: 0,
            depth: 1.,
            holder_emission: 1,
            child_index: 0,
        })
        .collect::<Vec<_>>();
    sort(&mut keys, false).unwrap();
    assert_eq!(
        keys.iter().map(|k| k.element.0).collect::<Vec<_>>(),
        vec![4, 3, 2, 1]
    );
}

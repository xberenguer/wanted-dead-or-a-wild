use wanted_round::{
    symbol_animation::{Element, Name, Symbol},
    symbol_scene::{
        self, Surface,
        art::{self, Image},
        paint::{self, Input},
        raster::{self, mapping::Plan},
        sampler::{Camera, Key, Packet, Point},
        shader, uv,
    },
    text_presentation::resources::matrix::Affine,
    tile_animation::{Material, Tile},
    win_assets::{Player, SliceReader},
};
const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
fn setup(tile: Tile, variant: usize) -> (Packet, Camera, raster::State, uv::Mapping) {
    let n = 128.;
    let mut world = Affine::trs(
        [0.0093, -0.0131, 0.5],
        [
            2. * 350. * art::SOURCE_SCALE[0] / n,
            2. * 350. * art::SOURCE_SCALE[1] / n,
            1.,
        ],
    );
    if variant == 1 {
        world.rows[0][0] *= 1.014;
        world.rows[1][1] *= 0.96;
    }
    if variant == 2 {
        world.rows[0][1] = 0.13;
        world.rows[1][0] = -0.17;
        world.rows[0][3] = 0.71;
    }
    let mut surface = Surface::new(Some(tile), Some(350.), Some(350.));
    let p = Packet {
        key: Key {
            element: Element(1),
            symbol: Symbol(1),
            layer: 0,
            depth: 0.5,
            holder_emission: 1,
            child_index: 0,
        },
        world,
        origin: [0., 0., 0.5],
        corners: [Point {
            x: 0.,
            y: 0.,
            depth: 0.,
            w: 1.,
        }; 4],
        surface,
        pass: symbol_scene::INITIAL_PASS,
    };
    let camera = Camera {
        rows: [
            [1., 0., 0., 0.],
            [0., 1., 0., 0.],
            [0., 0., 1., 0.],
            [if variant == 0 { 1e-7 } else { 0.13 }, -1e-7, 0., 1.],
        ],
        reverse_depth: false,
    };
    let state = raster::State {
        extent: [128, 128],
        scissor: raster::Rect {
            left: variant as i32,
            top: 2,
            right: 127,
            bottom: 126,
        },
        cull: raster::Cull::None,
        edge: if variant == 2 {
            raster::EdgeRule::BottomLeft
        } else {
            raster::EdgeRule::TopLeft
        },
    };
    let mut props = uv::Properties::CONSTRUCTOR;
    let mut settings = uv::Settings::CONSTRUCTOR;
    if variant == 2 {
        props.repeat.0[0] = Some(1.5);
        settings.rotation = 0.3;
        settings.fit = true;
    }
    // Retain the same exact source slot, fixed canvas and nullable property path.
    surface.set_diffuse(0, Some(tile));
    let mapping = uv::resolve(&surface, 0, props, settings).unwrap().unwrap();
    (p, camera, state, mapping)
}
fn compare(image: &Image<'_>, variant: usize) -> (usize, usize) {
    let (packet, camera, state, mapping) = setup(image.tile(), variant);
    let globals = shader::Globals::from_uniforms(&mapping.uniforms);
    let program = shader::Program::bound(&mapping.uniforms, None, globals);
    let mut reference = Vec::new();
    let stats = paint::packet(
        &packet,
        camera,
        &[Input {
            mapping: &mapping,
            image,
        }],
        globals,
        state,
        |_| Ok([1.; 4]),
        |f, c| {
            let paint::Color::Packed(p) = c else {
                panic!("Unexpected tint/mix");
            };
            reference.push((f.x, f.y, p));
            Ok::<_, ()>(())
        },
    )
    .unwrap();
    let mut index = 0;
    let result = paint::packet_white_regions(
        &packet,
        camera,
        Input {
            mapping: &mapping,
            image,
        },
        globals,
        state,
        |x, y, p| {
            assert_eq!(
                (x, y, p),
                reference[index],
                "tile {:?} variant {}",
                image.tile(),
                variant
            );
            index += 1;
            Ok::<_, ()>(())
        },
    )
    .unwrap();
    assert_eq!(stats, result.raster);
    assert_eq!(index, reference.len());
    assert_eq!(
        result.certified_fragments + result.fallback_fragments,
        index
    );
    let initial: Vec<u16> = (0..128 * 128)
        .map(|i| ((i as u16).wrapping_mul(977)) ^ 0x3d1a)
        .collect();
    let mut expected = initial.clone();
    let mut target = raster::Rgb565::new(&mut expected, [128, 128]).unwrap();
    for &(x, y, p) in &reference {
        target.blend_packed(x, y, p).unwrap();
    }
    let mut actual = initial;
    let mut target = raster::Rgb565::new(&mut actual, [128, 128]).unwrap();
    let bulk = paint::packet_blend_white_regions(
        &packet,
        camera,
        Input {
            mapping: &mapping,
            image,
        },
        globals,
        state,
        &mut target,
        || {},
    )
    .unwrap();
    assert_eq!(bulk, result);
    assert_eq!(
        actual,
        expected,
        "Bulk row pixels differ, tile {:?}, variant {}",
        image.tile(),
        variant
    );
    // Check actual admitted texel ADDRESSES, not only colors: transparent/key
    // pixels or equal neighboring artwork must not conceal a false certificate.
    let mut addresses = 0;
    raster::packet_triangles(&packet, camera, &program, state, |triangle| {
        let b = triangle.bounds();
        triangle.spans(|y, range| {
            for x in range {
                let region = raster::Rect {
                    left: x,
                    top: y,
                    right: (x + 11).min(b.right),
                    bottom: (y + 7).min(b.bottom),
                };
                if let Some(plan) = Plan::region(triangle, image, &mapping.uniforms, region) {
                    let f = triangle.fragment(x, y).unwrap();
                    let uv = program.single_texture_uv(f.varying).unwrap();
                    let mask = plan.visible();
                    match plan.offsets().filter(|_| {
                        x >= mask.left && x < mask.right && y >= mask.top && y < mask.bottom
                    }) {
                        Some(offset) => {
                            let coordinate = image
                                .coordinate(uv.expect("Admitted translation outside shader bounds"))
                                .unwrap();
                            assert_eq!(
                                [
                                    libm::floor(coordinate[0]) as i64,
                                    libm::floor(coordinate[1]) as i64
                                ],
                                [
                                    i64::from(x) + i64::from(offset[0]),
                                    i64::from(y) + i64::from(offset[1])
                                ]
                            );
                            addresses += 1;
                        }
                        None => assert!(uv.is_none(), "Transparent plan inside shader bounds"),
                    }
                }
            }
            Ok::<_, raster::DrawError<()>>(())
        })?;
        Ok(0)
    })
    .unwrap();
    if variant == 0 {
        assert!(addresses > 0);
    }
    (result.certified_fragments, result.fallback_fragments)
}
#[test]
fn source_static_regular_and_partial_alpha_art_keep_exact_samples_and_order() {
    let mut certified = 0;
    let mut fallback = 0;
    for name in 0..21 {
        let image = Image::static_image(Name(name), &DATA).unwrap();
        for v in 0..3 {
            let (a, b) = compare(&image, v);
            certified += a;
            fallback += b;
        }
    }
    let mut pixels = Box::new([0; art::PIXELS]);
    for tile in 1..=583 {
        let image = Image::regular(Tile(tile), &mut pixels).unwrap();
        let (a, b) = compare(&image, 0);
        certified += a;
        fallback += b;
        if [1, 37, 112, 208, 350, 500, 583].contains(&tile) {
            for v in 1..3 {
                let (a, b) = compare(&image, v);
                certified += a;
                fallback += b;
            }
        }
    }
    let bytes = include_bytes!("../assets/winfx/sticky.bin");
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(bytes), &mut dictionary).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut scratch = Box::new([0; art::PIXELS * 3]);
    for i in 0..25 {
        let f = player.decode(i, &mut compressed, &mut decoded).unwrap();
        let image = Image::sticky(Tile(584 + i as u32), &f, &mut scratch).unwrap();
        let (a, b) = compare(&image, 0);
        certified += a;
        fallback += b;
        if [0, 7, 24].contains(&i) {
            for v in 1..3 {
                let (a, b) = compare(&image, v);
                certified += a;
                fallback += b;
            }
        }
    }
    assert!(certified > 100_000);
    assert!(fallback > 100_000);
}
#[test]
fn wrong_bindings_depth_and_sink_errors_are_explicit() {
    let image = Image::static_image(Name(0), &DATA).unwrap();
    let wrong = Image::static_image(Name(1), &DATA).unwrap();
    let (mut p, camera, state, mapping) = setup(image.tile(), 0);
    let globals = shader::Globals::from_uniforms(&mapping.uniforms);
    assert_eq!(
        paint::packet_white_regions(
            &p,
            camera,
            Input {
                mapping: &mapping,
                image: &wrong
            },
            globals,
            state,
            |_, _, _| Ok::<_, ()>(())
        ),
        Err(paint::Error::Binding)
    );
    p.pass.depth_always = false;
    assert_eq!(
        paint::packet_white_regions(
            &p,
            camera,
            Input {
                mapping: &mapping,
                image: &image
            },
            globals,
            state,
            |_, _, _| Ok::<_, ()>(())
        ),
        Err(paint::Error::Binding)
    );
    p.pass.depth_always = true;
    let mut calls = 0;
    assert_eq!(
        paint::packet_white_regions(
            &p,
            camera,
            Input {
                mapping: &mapping,
                image: &image
            },
            globals,
            state,
            |_, _, _| {
                calls += 1;
                Err("stop")
            }
        ),
        Err(paint::Error::Sink("stop"))
    );
    assert_eq!(calls, 1);
}

#[test]
fn direct_compositor_rejects_unowned_pass_stencil_and_target_before_writing() {
    let image = Image::static_image(Name(0), &DATA).unwrap();
    let (mut p, camera, state, mapping) = setup(image.tile(), 0);
    let globals = shader::Globals::from_uniforms(&mapping.uniforms);
    let mut pixels = vec![0x3245; 128 * 128];
    for case in 0..4 {
        p.pass = symbol_scene::INITIAL_PASS;
        p.surface.stencil = None;
        match case {
            0 => p.pass.alpha = false,
            1 => p.pass.depth_always = false,
            2 => p.pass.layer = 9,
            _ => p.surface.stencil = Some(1),
        }
        let mut target = raster::Rgb565::new(&mut pixels, [128, 128]).unwrap();
        assert_eq!(
            paint::packet_blend_white_regions(
                &p,
                camera,
                Input {
                    mapping: &mapping,
                    image: &image
                },
                globals,
                state,
                &mut target,
                || panic!("Unexpected polling")
            ),
            Err(paint::Error::Binding)
        );
        assert!(pixels.iter().all(|p| *p == 0x3245));
    }
    p.pass = symbol_scene::INITIAL_PASS;
    p.surface.stencil = None;
    let mut target = raster::Rgb565::new(&mut pixels, [64, 128]).unwrap();
    assert_eq!(
        paint::packet_blend_white_regions(
            &p,
            camera,
            Input {
                mapping: &mapping,
                image: &image
            },
            globals,
            state,
            &mut target,
            || {}
        ),
        Err(paint::Error::Geometry(raster::Error::Input))
    );
    assert!(pixels.iter().all(|p| *p == 0x3245));
}

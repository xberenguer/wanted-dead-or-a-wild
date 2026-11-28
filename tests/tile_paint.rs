use wanted_round::{
    symbol_animation::{Element, Name, Symbol},
    symbol_scene::{
        self, Surface,
        art::{self, Image},
        paint::{self, Color, Input},
        raster,
        sampler::{Camera, Key, Packet, Point},
        shader, uv,
    },
    text_presentation::resources::matrix::Affine,
    tile_animation::Material,
    win_assets::{Player, SliceReader},
};
const BASE: &[u8] = include_bytes!("../assets/wanted-assets.bin");
fn setup(two: bool) -> (Packet, Camera, raster::State) {
    let mut surface = Surface::new(symbol_scene::static_tile(Name(0)), Some(350.), Some(350.));
    if two {
        surface.set_diffuse(1, Some(wanted_round::tile_animation::Tile(584)));
        surface.set_width(1, Some(350.));
        surface.set_height(1, Some(350.));
    }
    let p = Packet {
        key: Key {
            element: Element(1),
            symbol: Symbol(1),
            layer: 0,
            depth: 0.5,
            holder_emission: 1,
            child_index: 0,
        },
        world: Affine::trs([0., 0., 0.5], [2., 2., 1.]),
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
            [0., 0., 0., 1.],
        ],
        reverse_depth: false,
    };
    let state = raster::State {
        extent: [16, 16],
        scissor: raster::Rect {
            left: 0,
            top: 0,
            right: 16,
            bottom: 16,
        },
        cull: raster::Cull::None,
        edge: raster::EdgeRule::TopLeft,
    };
    (p, camera, state)
}
fn mapping(p: &Packet, i: u8) -> uv::Mapping {
    uv::resolve(
        &p.surface,
        i,
        uv::Properties::CONSTRUCTOR,
        uv::Settings::CONSTRUCTOR,
    )
    .unwrap()
    .unwrap()
}
fn pixel(mode: usize, f: &raster::Fragment) -> [f64; 4] {
    match mode {
        0 | 3 => [1.; 4],
        1 => [0.4, 0.8, 1.2, 0.3],
        _ => [1., 1., 1., if f.x % 2 == 0 { 0.999 } else { 1. }],
    }
}
#[test]
fn real_static_and_partial_alpha_art_keep_all_fragments_tints_and_two_texture_mix() {
    let data = include_bytes!("../assets/winfx/sticky.bin");
    let mut dict = vec![0; 13479];
    let mut player = Player::open(SliceReader(data), &mut dict).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut scratch = Box::new([0; art::PIXELS * 3]);
    let frame = player.decode(0, &mut compressed, &mut decoded).unwrap();
    let second = Image::sticky(
        wanted_round::tile_animation::Tile(584),
        &frame,
        &mut scratch,
    )
    .unwrap();
    for mode in 0..4 {
        let (p, camera, mut state) = setup(mode == 3);
        state.extent = [64, 64];
        state.scissor.right = 64;
        state.scissor.bottom = 64;
        let first = Image::static_image(Name(0), &BASE).unwrap();
        let a = mapping(&p, 0);
        let b = if mode == 3 { mapping(&p, 1) } else { a };
        let both = [
            Input {
                mapping: &a,
                image: &first,
            },
            Input {
                mapping: &b,
                image: &second,
            },
        ];
        let inputs = &both[..if mode == 3 { 2 } else { 1 }];
        let uniforms = [a.uniforms, b.uniforms];
        let program = shader::Program::new(
            &uniforms[..inputs.len()],
            shader::Globals::from_uniforms(&a.uniforms),
        )
        .unwrap();
        let mut old = [0x3d1a; 4096];
        let mut reference = Vec::new();
        let mut expected = raster::Rgb565::new(&mut old, [64, 64]).unwrap();
        let mut partial = 0;
        let stats = raster::packet(&p, camera, &program, state, |f| {
            let color = program
                .shade(f.varying, pixel(mode, &f), |i, uv| {
                    let result = inputs[i].image.sample(uv)?;
                    partial += usize::from(i == 1 && result[3] > 0. && result[3] < 1.);
                    Ok::<_, art::Error>(result)
                })
                .unwrap();
            expected.blend(f.x, f.y, color).unwrap();
            reference.push((f.x, f.y, f.depth, color));
            Ok::<_, ()>(())
        })
        .unwrap();
        for bounded in [false, true] {
            let mut new = [0x3d1a; 4096];
            let mut actual = raster::Rgb565::new(&mut new, [64, 64]).unwrap();
            let mut index = 0;
            let mut pixel_fn = |f: &raster::Fragment| Ok(pixel(mode, f));
            let mut sink_fn = |f: &raster::Fragment, color: Color| {
                let (x, y, z, rgba) = reference[index];
                assert_eq!((f.x, f.y, f.depth), (x, y, z));
                match color {
                    Color::Packed(p) => {
                        assert_eq!(pixel(mode, f), [1.; 4]);
                        assert_ne!(mode, 3);
                        assert_eq!(p.rgba(), rgba)
                    }
                    Color::Rgba(c) => {
                        assert!(mode == 1 || mode == 3 || pixel(mode, f) != [1.; 4]);
                        assert_eq!(c, rgba)
                    }
                };
                index += 1;
                color.blend(&mut actual, f.x, f.y)
            };
            let now = if bounded {
                paint::packet_bounded(
                    &p,
                    camera,
                    inputs,
                    shader::Globals::from_uniforms(&a.uniforms),
                    state,
                    &mut pixel_fn,
                    &mut sink_fn,
                )
            } else {
                paint::packet(
                    &p,
                    camera,
                    inputs,
                    shader::Globals::from_uniforms(&a.uniforms),
                    state,
                    &mut pixel_fn,
                    &mut sink_fn,
                )
            }
            .unwrap();
            assert_eq!(stats, now);
            assert_eq!(index, 4096);
            assert_eq!(old, new);
            assert!(new.iter().any(|p| *p != 0x3d1a));
        }
        if mode == 3 {
            assert!(partial > 0, "No partial-alpha second sample was exercised");
        }
    }
}
#[test]
fn missing_swapped_extra_and_holey_bindings_fail_before_any_fragment() {
    let (p, camera, state) = setup(false);
    let a = mapping(&p, 0);
    let first = Image::static_image(Name(0), &BASE).unwrap();
    let wrong = Image::static_image(Name(1), &BASE).unwrap();
    let good = Input {
        mapping: &a,
        image: &first,
    };
    let bad = Input {
        mapping: &a,
        image: &wrong,
    };
    let globals = shader::Globals::from_uniforms(&a.uniforms);
    for inputs in [&[][..], &[bad][..], &[good, good][..]] {
        let error = paint::packet(
            &p,
            camera,
            inputs,
            globals,
            state,
            |_| -> Result<[f64; 4], ()> { panic!("pixel called") },
            |_, _| -> Result<(), ()> { panic!("sink called") },
        );
        assert_eq!(error, Err(paint::Error::Binding));
    }
    let mut hole = p;
    hole.surface.set_diffuse(0, None);
    hole.surface.set_diffuse(1, Some(a.tile));
    assert_eq!(
        paint::packet(
            &hole,
            camera,
            &[good],
            globals,
            state,
            |_| Ok([1.; 4]),
            |_, _| Ok::<_, ()>(())
        ),
        Err(paint::Error::Binding)
    );
}
#[test]
fn geometry_pixel_and_sink_failures_propagate_without_silent_fallback() {
    let (p, mut camera, state) = setup(false);
    let a = mapping(&p, 0);
    let first = Image::static_image(Name(0), &BASE).unwrap();
    let inputs = [Input {
        mapping: &a,
        image: &first,
    }];
    let globals = shader::Globals::from_uniforms(&a.uniforms);
    assert_eq!(
        paint::packet(
            &p,
            camera,
            &inputs,
            globals,
            state,
            |_| Err("pixel"),
            |_, _| Ok(())
        ),
        Err(paint::Error::Pixel("pixel"))
    );
    let mut count = 0;
    assert_eq!(
        paint::packet(
            &p,
            camera,
            &inputs,
            globals,
            state,
            |_| Ok([1.; 4]),
            |_, _| {
                count += 1;
                Err("sink")
            }
        ),
        Err(paint::Error::Sink("sink"))
    );
    assert_eq!(count, 1);
    camera.rows[0][0] = f64::NAN;
    assert!(matches!(
        paint::packet(
            &p,
            camera,
            &inputs,
            globals,
            state,
            |_| Ok([1.; 4]),
            |_, _| Ok::<_, ()>(())
        ),
        Err(paint::Error::Geometry(_))
    ));
}

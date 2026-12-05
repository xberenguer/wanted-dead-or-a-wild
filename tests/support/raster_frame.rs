//! Host integration fixture: genuine local paid round, actual retained backing
//! poses, source tile state/art/shader/raster. Static snapshot, no win actors.
use wanted_round::{
    app::{App, Screen},
    game::{self, Phase},
    reel_objects::{Provenance, Registration, Retained},
    reel_producer::{self, native::NativeSession},
    render::{self, Canvas, PIXELS, ReelEffects},
    symbol_animation::{Name, Symbol},
    symbol_catalog,
    symbol_scene::{
        Construction, INITIAL_PASS, art, compact::Graph, paint, raster, sampler, shader, uv,
    },
    text_presentation::resources::matrix::Affine,
};
#[allow(dead_code)]
pub struct Capture {
    pub seed: u64,
    pub now: u32,
    pub app: App,
    pub pixels: Box<[u16; PIXELS]>,
    pub legacy: Box<[u16; PIXELS]>,
    pub fragments: usize,
    pub packet_count: usize,
    pub region_stats: paint::RegionStats,
    pub packets: Vec<(sampler::Packet, Name, bool)>,
    pub camera: sampler::Camera,
    pub keys: Vec<sampler::Key>,
    pub holder_states: Vec<(Symbol, wanted_round::reel_objects::ObjectState)>,
    pub ancestor: Affine,
}
#[allow(dead_code)]
pub fn capture() -> Capture {
    capture_where(false)
}
#[allow(dead_code)]
pub fn capture_winning() -> Capture {
    capture_where(true)
}
fn capture_where(require_win: bool) -> Capture {
    let data = include_bytes!("../../assets/wanted-assets.bin").as_slice();
    for seed in 1..=40 {
        let mut app = App::fresh_boot(seed, None);
        assert!(app.open_credits(0));
        for _ in 0..5 {
            app.large_button(false, 0)
        }
        for _ in 0..6 {
            app.small_button(false, 0)
        }
        app.large_button(false, 0);
        assert_eq!(app.screen, Screen::Game);
        assert_eq!(app.game.credits, 500000);
        let mut memory = Box::<Retained<768, 17>>::new_uninit();
        let regs = core::array::from_fn::<_, 17, _>(|i| Registration {
            kind: i as u8,
            preallocate: 5,
        });
        let policy = [
            0xc8, 0x34, 0x77, 0xb4, 0x65, 0x72, 0x05, 0x45, 0xa9, 0xa9, 0xae, 0xa1, 0xba, 0xf4,
            0xaa, 0x3f, 0xf2, 0x6b, 0x4a, 0x73, 0x2c, 0x6c, 0x6f, 0xf3, 0x89, 0x0c, 0x7e, 0x49,
            0x81, 0x58, 0x32, 0x85,
        ];
        let model = Retained::initialize(
            &mut memory,
            &regs,
            Provenance::NativePolicy { sha256: policy },
        )
        .unwrap();
        let mut session =
            NativeSession::seed(model, &app.game, 0, &mut reel_producer::NoHooks).unwrap();
        app.large_button(false, 100);
        if session
            .observe(model, &app.game, &mut reel_producer::NoHooks)
            .is_err()
        {
            continue;
        }
        let mut chosen = None;
        for n in 1..=240 {
            let now = 100 + n * 33;
            app.tick(now);
            if session
                .observe(model, &app.game, &mut reel_producer::NoHooks)
                .is_err()
                || session
                    .update(model, &app.game, now, n as u64, &mut reel_producer::NoHooks)
                    .is_err()
            {
                break;
            }
            if app.game.phase == Phase::Award && session.draw_coherent(&app.game) {
                chosen = Some(now);
                break;
            }
        }
        let Some(now) = chosen else { continue };
        if require_win && app.game.last_win == 0 {
            continue;
        }
        let before = (
            app.game.rng,
            app.game.credits,
            app.game.round_win,
            model.freeze_visible(),
        );
        let mut mem = Box::<Graph<768, 0, 128, 256>>::new_uninit();
        let scene = Graph::initialize(&mut mem).unwrap();
        // Captured original square camera followed by a declared round fit.
        // Preserve its W/depth/tilt; this does not reproduce the full live fitter.
        let source = sampler::Camera {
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
        };
        let origin = source.project([0.; 3], [466.; 2], false).unwrap();
        let px = source.project([0.55, 0., 0.], [466.; 2], false).unwrap();
        let py = source.project([0., 0.5, 0.], [466.; 2], false).unwrap();
        let sx = 61. / (px.x - origin.x);
        let sy = 55. / (origin.y - py.y);
        let tx = -(2. * origin.x / 466. - 1.) * sx;
        let ty = 1. - 2. * 240.5 / 466. - (1. - 2. * origin.y / 466.) * sy;
        let mut camera = source;
        for i in 0..4 {
            camera.rows[0][i] = source.rows[0][i] * sx + source.rows[3][i] * tx;
            camera.rows[1][i] = source.rows[1][i] * sy + source.rows[3][i] * ty;
        }
        let mut ancestor = Affine::IDENTITY;
        ancestor.rows[0][3] = 0.01;
        ancestor.rows[1][3] = -0.07;
        let mut packets = Vec::new();
        let mut holder_states = Vec::new();
        for handle in model.freeze_visible().cells.into_iter().flatten() {
            let s = model.state(handle).unwrap();
            let Some(name) = symbol_catalog::native(s.kind) else {
                continue;
            };
            let symbol = Symbol(handle.key());
            holder_states.push((symbol, s));
            scene
                .bind(symbol, Construction::original(name).unwrap())
                .unwrap();
            let holder = sampler::Holder::retained(s, ancestor, [1.; 3], [0., 0., 0., 1.]).unwrap();
            if let Some(packet) = sampler::sample(
                scene,
                symbol,
                0,
                holder,
                sampler::Extras::CONSTRUCTOR,
                camera,
                [466.; 2],
                INITIAL_PASS,
                false,
            )
            .unwrap()
            {
                packets.push((packet, name, s.stenciled == Some(true)));
            }
        }
        let mut keys: Vec<_> = packets.iter().map(|v| v.0.key).collect();
        sampler::sort(&mut keys, false).unwrap();
        struct Draw<'a> {
            data: &'a [u8],
            packets: &'a [(sampler::Packet, Name, bool)],
            keys: &'a [sampler::Key],
            camera: sampler::Camera,
            fragments: usize,
            packed: bool,
            batched: bool,
            bulk: bool,
            region_stats: paint::RegionStats,
        }
        impl ReelEffects for Draw<'_> {
            fn handles_wins(&self) -> bool {
                true
            }
            fn handles_sticky_foreground(&self) -> bool {
                true
            }
            fn draw_backings(
                &mut self,
                pixels: &mut [u16; PIXELS],
                _: &game::Game,
                _opacity: u8,
            ) -> bool {
                let mut target = raster::Rgb565::new(pixels, [466, 466]).unwrap();
                for key in self.keys {
                    let (packet, name, stenciled) = self
                        .packets
                        .iter()
                        .find(|v| v.0.key.element == key.element)
                        .unwrap();
                    let image = art::Image::static_image(*name, &self.data).unwrap();
                    let mapping = uv::resolve(
                        &packet.surface,
                        0,
                        uv::Properties::CONSTRUCTOR,
                        uv::Settings::CONSTRUCTOR,
                    )
                    .unwrap()
                    .unwrap();
                    assert_eq!(image.tile(), mapping.tile);
                    let uniforms = [mapping.uniforms];
                    let program = shader::Program::new(
                        &uniforms,
                        shader::Globals::from_uniforms(&uniforms[0]),
                    )
                    .unwrap();
                    let state = raster::State {
                        extent: [466, 466],
                        scissor: if *stenciled {
                            raster::Rect {
                                left: render::REEL_X,
                                top: render::REEL_Y,
                                right: render::REEL_X + render::REEL_WIDTH,
                                bottom: render::REEL_Y + render::REEL_HEIGHT,
                            }
                        } else {
                            raster::Rect {
                                left: 0,
                                top: 0,
                                right: 466,
                                bottom: 466,
                            }
                        },
                        cull: raster::Context {
                            right_handed: true,
                            target_present: false,
                        }
                        .cull(raster::Face::Back),
                        edge: raster::EdgeRule::TopLeft,
                    };
                    let stats = if self.bulk {
                        paint::packet_blend_white_regions(
                            packet,
                            self.camera,
                            paint::Input {
                                mapping: &mapping,
                                image: &image,
                            },
                            shader::Globals::from_uniforms(&uniforms[0]),
                            state,
                            &mut target,
                            || {},
                        )
                        .unwrap()
                        .raster
                    } else if self.batched {
                        let stats = paint::packet_white_regions(
                            packet,
                            self.camera,
                            paint::Input {
                                mapping: &mapping,
                                image: &image,
                            },
                            shader::Globals::from_uniforms(&uniforms[0]),
                            state,
                            |x, y, color| target.blend_packed(x, y, color),
                        )
                        .unwrap();
                        self.region_stats.region_tests += stats.region_tests;
                        self.region_stats.certified_fragments += stats.certified_fragments;
                        self.region_stats.fallback_fragments += stats.fallback_fragments;
                        stats.raster
                    } else if self.packed {
                        paint::packet(
                            packet,
                            self.camera,
                            &[paint::Input {
                                mapping: &mapping,
                                image: &image,
                            }],
                            shader::Globals::from_uniforms(&uniforms[0]),
                            state,
                            |_| Ok([1.; 4]),
                            |f, color| color.blend(&mut target, f.x, f.y),
                        )
                        .unwrap()
                    } else {
                        raster::packet(packet, self.camera, &program, state, |f| {
                            let color = program
                                .shade(f.varying, [1.; 4], |_, uv| image.sample(uv))
                                .unwrap();
                            target.blend(f.x, f.y, color)
                        })
                        .unwrap()
                    };
                    self.fragments += stats.fragments;
                }
                true
            }
        }
        let mut pixels = Box::new([0u16; PIXELS]);
        let mut legacy = Box::new([0u16; PIXELS]);
        let mut effect = Draw {
            data,
            packets: &packets,
            keys: &keys,
            camera,
            fragments: 0,
            packed: false,
            batched: false,
            bulk: false,
            region_stats: paint::RegionStats::default(),
        };
        Canvas {
            pixels: &mut pixels,
            data,
            sprites: None,
        }
        .draw_with_effects(&app, now, &mut effect);
        let count = effect.fragments;
        let first = pixels.clone();
        Canvas {
            pixels: &mut pixels,
            data,
            sprites: None,
        }
        .draw_with_effects(&app, now, &mut effect);
        assert_eq!(first, pixels);
        // Same actual geometry, source address equations and artwork. The
        // optimization changes only native color storage, not the snapshot.
        effect.packed = true;
        effect.fragments = 0;
        Canvas {
            pixels: &mut pixels,
            data,
            sprites: None,
        }
        .draw_with_effects(&app, now, &mut effect);
        assert_eq!(first, pixels);
        assert_eq!(effect.fragments, count);
        effect.batched = true;
        effect.fragments = 0;
        Canvas {
            pixels: &mut pixels,
            data,
            sprites: None,
        }
        .draw_with_effects(&app, now, &mut effect);
        assert_eq!(first, pixels);
        assert_eq!(effect.fragments, count);
        assert_eq!(
            effect.region_stats.certified_fragments + effect.region_stats.fallback_fragments,
            count
        );
        assert_eq!(
            effect.region_stats.certified_fragments, count,
            "Ordinary original-pose snapshot should admit every source fragment"
        );
        assert_eq!(effect.region_stats.fallback_fragments, 0);
        let region_stats = effect.region_stats;
        effect.bulk = true;
        effect.fragments = 0;
        Canvas {
            pixels: &mut pixels,
            data,
            sprites: None,
        }
        .draw_with_effects(&app, now, &mut effect);
        assert_eq!(first, pixels);
        assert_eq!(effect.fragments, count);
        assert_eq!(
            before,
            (
                app.game.rng,
                app.game.credits,
                app.game.round_win,
                model.freeze_visible()
            )
        );
        scene.audit().unwrap();
        Canvas {
            pixels: &mut legacy,
            data,
            sprites: None,
        }
        .draw(&app, now);
        return Capture {
            seed,
            now,
            app,
            pixels,
            legacy,
            fragments: count,
            packet_count: packets.len(),
            region_stats,
            packets,
            camera,
            keys,
            holder_states,
            ancestor,
        };
    }
    panic!("No supported genuine paid snapshot");
}
#[allow(dead_code)]
pub fn ppm(path: &std::path::Path, pixels: &[u16]) {
    use std::io::Write;
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6\n466 466\n255\n").unwrap();
    for &p in pixels {
        f.write_all(&[
            ((p >> 11) * 255 / 31) as u8,
            (((p >> 5) & 63) * 255 / 63) as u8,
            ((p & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
}

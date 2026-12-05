//! Host diagnostic: genuine settled paid-round state, selected local win mask,
//! literal symbol recipes against live retained transforms/materials.
//! Explicit diagnostic clock/recipe dispatch; NOT normal Game/source phase timing.
#[path = "raster_frame.rs"]
mod fixture;
use wanted_round::{
    game,
    render::{self, Canvas, PIXELS, ReelEffects},
    renderer_admission::Registration,
    symbol_animation::Scene as _,
    symbol_catalog,
    symbol_scene::{
        self as ss, Construction, INITIAL_PASS, art, paint, raster, sampler, shader,
        targets::{
            self,
            pool::{Pool, Ticket},
        },
        uv,
    },
    symbol_tween as st,
};
pub struct Frame {
    pub capture: fixture::Capture,
    pub scene: Box<ss::compact::Graph<768, 0, 128, 256>>,
    pub players: Box<Pool<768, 32>>,
    pub completions: Vec<Ticket>,
}
impl Frame {
    pub fn new() -> Self {
        let capture = fixture::capture_winning();
        let mut sm = Box::<ss::compact::Graph<768, 0, 128, 256>>::new_uninit();
        let scene = ss::compact::Graph::initialize(&mut sm).unwrap();
        let mut pm = Box::<Pool<768, 32>>::new_uninit();
        let players = Pool::initialize(&mut pm).unwrap();
        for &(symbol, state) in &capture.holder_states {
            scene
                .bind(
                    symbol,
                    Construction::original(symbol_catalog::native(state.kind).unwrap()).unwrap(),
                )
                .unwrap();
            players.register(symbol, scene).unwrap();
        }
        Self {
            capture,
            scene: unsafe { sm.assume_init() },
            players: unsafe { pm.assume_init() },
            completions: vec![],
        }
    }
    pub fn begin_highlight(&mut self) {
        let mask = self.capture.app.game.result.mask;
        assert!(mask != 0);
        for (cell, &(symbol, _)) in self.capture.holder_states.iter().enumerate() {
            let id = if mask & (1 << cell) != 0 { 4 } else { 123 };
            let r = st::registration(Registration::from_index(id).unwrap()).unwrap();
            self.players
                .begin(symbol, r.start, &mut *self.scene)
                .unwrap();
        }
    }
    pub fn restore_white(&mut self) {
        let r = st::registration(Registration::from_index(119).unwrap()).unwrap();
        for &(symbol, _) in &self.capture.holder_states {
            self.players
                .begin(symbol, r.start, &mut *self.scene)
                .unwrap();
        }
    }
    pub fn advance(&mut self, dt: f64) {
        for &(symbol, _) in &self.capture.holder_states {
            self.players.advance(symbol, dt, &mut *self.scene).unwrap();
            while let Some(d) = self.players.next_completion(symbol).unwrap() {
                self.completions.push(d.ticket)
            }
            self.players.park(symbol).unwrap();
        }
    }
    pub fn packets(&self) -> Vec<(sampler::Packet, wanted_round::symbol_animation::Name, bool)> {
        let mut out = vec![];
        for &(symbol, state) in &self.capture.holder_states {
            let holder = targets::holder(
                &*self.scene,
                symbol,
                state,
                self.capture.ancestor,
                [0., 0., 0., 1.],
            )
            .unwrap();
            for child in 0..self.scene.child_count(symbol) {
                if let Some(p) = sampler::sample(
                    &*self.scene,
                    symbol,
                    child,
                    holder,
                    sampler::Extras::CONSTRUCTOR,
                    self.capture.camera,
                    [466.; 2],
                    INITIAL_PASS,
                    false,
                )
                .unwrap()
                {
                    out.push((
                        p,
                        symbol_catalog::native(state.kind).unwrap(),
                        state.stenciled == Some(true),
                    ))
                }
            }
        }
        out
    }
    pub fn draw(&self) -> Box<[u16; PIXELS]> {
        let packets = self.packets();
        let mut keys: Vec<_> = packets.iter().map(|p| p.0.key).collect();
        sampler::sort(&mut keys, false).unwrap();
        struct Draw<'a> {
            packets: &'a [(sampler::Packet, wanted_round::symbol_animation::Name, bool)],
            keys: &'a [sampler::Key],
            camera: sampler::Camera,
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
                let data = include_bytes!("../../assets/wanted-assets.bin");
                for key in self.keys {
                    let (packet, name, stenciled) = self
                        .packets
                        .iter()
                        .find(|p| p.0.key.element == key.element)
                        .unwrap();
                    let image = art::Image::static_image(*name, &data).unwrap();
                    let mapping = uv::resolve(
                        &packet.surface,
                        0,
                        uv::Properties::CONSTRUCTOR,
                        uv::Settings::CONSTRUCTOR,
                    )
                    .unwrap()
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
                    paint::packet_material(
                        packet,
                        self.camera,
                        &[paint::Input {
                            mapping: &mapping,
                            image: &image,
                        }],
                        shader::Globals::from_uniforms(&mapping.uniforms),
                        state,
                        |f, c| c.blend(&mut target, f.x, f.y),
                    )
                    .unwrap();
                }
                true
            }
        }
        let mut pixels = Box::new([0; PIXELS]);
        Canvas {
            pixels: &mut pixels,
            data: include_bytes!("../../assets/wanted-assets.bin"),
            sprites: None,
        }
        .draw_with_effects(
            &self.capture.app,
            self.capture.now,
            &mut Draw {
                packets: &packets,
                keys: &keys,
                camera: self.capture.camera,
            },
        );
        pixels
    }
    #[allow(dead_code)]
    pub fn ppm(path: &std::path::Path, pixels: &[u16]) {
        fixture::ppm(path, pixels)
    }
}

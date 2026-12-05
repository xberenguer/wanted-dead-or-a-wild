#[path = "support/bound_frame.rs"]
mod fixture;
use wanted_round::symbol_animation::Scene as _;
use wanted_round::symbol_scene::{art, paint, raster, shader, targets::Scene, uv};
#[test]
fn live_tweens_change_real_packet_geometry_material_and_pixels_without_changing_money_or_rng() {
    let mut f = fixture::Frame::new();
    let baseline = f.draw();
    assert_eq!(baseline, f.capture.pixels);
    let before = (
        f.capture.app.game.rng,
        f.capture.app.game.visual_rng,
        f.capture.app.game.credits,
        f.capture.app.game.round_win,
        f.capture.app.game.grid,
    );
    let basepackets = f.packets();
    f.begin_highlight();
    for _ in 0..9 {
        f.advance(0.016)
    }
    let mut scaled = false;
    let mut dimmed = false;
    for &(symbol, _) in &f.capture.holder_states {
        scaled |= f.scene.scale(symbol).unwrap()[0] > 1.;
        let e = f.scene.child_at(symbol, 0).unwrap();
        dimmed |= f.scene.surface(e).unwrap().color()[0] == 0.3;
    }
    assert!(scaled && dimmed);
    let packets = f.packets();
    assert!(
        packets
            .iter()
            .zip(&basepackets)
            .any(|(a, b)| a.0.corners != b.0.corners)
    );
    let animated = f.draw();
    assert_ne!(baseline, animated);
    let states: Vec<_> = f
        .capture
        .holder_states
        .iter()
        .map(|&(s, _)| f.players.state(s).unwrap())
        .collect();
    assert_eq!(animated, f.draw());
    assert_eq!(
        states,
        f.capture
            .holder_states
            .iter()
            .map(|&(s, _)| f.players.state(s).unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        before,
        (
            f.capture.app.game.rng,
            f.capture.app.game.visual_rng,
            f.capture.app.game.credits,
            f.capture.app.game.round_win,
            f.capture.app.game.grid
        )
    );
    // A tinted material must never silently enter either white-only fast path.
    let (packet, name, _) = packets
        .iter()
        .find(|p| p.0.surface.color() != [1.; 4])
        .unwrap();
    let image =
        art::Image::static_image(*name, &include_bytes!("../assets/wanted-assets.bin")).unwrap();
    let m = uv::resolve(
        &packet.surface,
        0,
        uv::Properties::CONSTRUCTOR,
        uv::Settings::CONSTRUCTOR,
    )
    .unwrap()
    .unwrap();
    let state = raster::State {
        extent: [466, 466],
        scissor: raster::Rect {
            left: 0,
            top: 0,
            right: 466,
            bottom: 466,
        },
        cull: raster::Cull::None,
        edge: raster::EdgeRule::TopLeft,
    };
    let mut writes = 0;
    assert!(matches!(
        paint::packet_white_regions(
            packet,
            f.capture.camera,
            paint::Input {
                mapping: &m,
                image: &image
            },
            shader::Globals::from_uniforms(&m.uniforms),
            state,
            |_, _, _| {
                writes += 1;
                Ok::<_, ()>(())
            }
        ),
        Err(paint::Error::Binding)
    ));
    assert_eq!(writes, 0);
    let mut out = Box::new([0u16; 466 * 466]);
    let mut target = raster::Rgb565::new(&mut *out, [466, 466]).unwrap();
    assert!(matches!(
        paint::packet_blend_white_regions(
            packet,
            f.capture.camera,
            paint::Input {
                mapping: &m,
                image: &image
            },
            shader::Globals::from_uniforms(&m.uniforms),
            state,
            &mut target,
            || { writes += 1 }
        ),
        Err(paint::Error::Binding)
    ));
    assert_eq!(writes, 0);
    for _ in 0..70 {
        f.advance(0.016)
    }
    f.restore_white();
    for _ in 0..20 {
        f.advance(0.016)
    }
    assert_eq!(f.players.active_players(), 0);
    assert_eq!(baseline, f.draw());
    assert_eq!(f.completions.len(), 50);
    f.scene.audit().unwrap();
}

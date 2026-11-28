//! Export the actual checked paid symbol scene and a plain-background reference.
//! No panel/native timing or original GPU identity is implied.
#[path = "../tests/support/raster_frame.rs"]
mod fixture;
use std::fmt::Write;
use wanted_round::{
    render::{self, PIXELS},
    symbol_scene::{INITIAL_PASS, paint, raster, shader, uv},
    tile_animation::Material,
};
fn f(v: f64) -> String {
    format!("f64::from_bits(0x{:016x})", v.to_bits())
}
fn vector(v: &[f64]) -> String {
    format!(
        "[{}]",
        v.iter().map(|x| f(*x)).collect::<Vec<_>>().join(",")
    )
}
fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output"));
    assert!(out.is_dir());
    let c = fixture::capture();
    let data = include_bytes!("../assets/wanted-assets.bin").as_slice();
    let mut pixels = vec![0x3d1a; PIXELS];
    let mut framebuffer = raster::Rgb565::new(&mut pixels, [466, 466]).unwrap();
    let rows = c
        .camera
        .rows
        .iter()
        .map(|v| vector(v))
        .collect::<Vec<_>>()
        .join(",");
    let mut text = format!(
        "pub fn camera()->sampler::Camera{{sampler::Camera{{rows:[{rows}],reverse_depth:{}}}}}\npub fn case(index:usize)->Option<(sampler::Packet,Name,bool)> {{Some(match index{{\n",
        c.camera.reverse_depth
    );
    let mut fragments = 0;
    for (index, key) in c.keys.iter().enumerate() {
        let (p, name, stencil) = c
            .packets
            .iter()
            .find(|v| v.0.key.element == key.element)
            .unwrap();
        assert_eq!(p.pass, INITIAL_PASS);
        assert_eq!(p.surface.diffuse(1), None);
        assert_eq!(p.surface.width(0), Some(350.));
        assert_eq!(p.surface.height(0), Some(350.));
        assert_eq!(p.surface.stencil, None);
        let matrix = p
            .world
            .rows
            .iter()
            .map(|r| vector(r))
            .collect::<Vec<_>>()
            .join(",");
        let corners = p
            .corners
            .iter()
            .map(|v| {
                format!(
                    "sampler::Point{{x:{},y:{},depth:{},w:{}}}",
                    f(v.x),
                    f(v.y),
                    f(v.depth),
                    f(v.w)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        writeln!(text,"{index}=>(sampler::Packet{{key:sampler::Key{{element:Element({}),symbol:Symbol({}),layer:{},depth:{},holder_emission:{},child_index:{}}},world:Affine{{rows:[{matrix}]}},origin:{},corners:[{corners}],surface:Surface::new(Some(Tile({})),Some(350.),Some(350.)),pass:INITIAL_PASS}},Name({}),{stencil}),",key.element.0,key.symbol.0,key.layer,f(key.depth),key.holder_emission,key.child_index,vector(&p.origin),p.surface.diffuse(0).unwrap().0,name.0).unwrap();
        let image = wanted_round::symbol_scene::art::Image::static_image(*name, &data).unwrap();
        let mapping = uv::resolve(
            &p.surface,
            0,
            uv::Properties::CONSTRUCTOR,
            uv::Settings::CONSTRUCTOR,
        )
        .unwrap()
        .unwrap();
        let state = raster::State {
            extent: [466, 466],
            scissor: if *stencil {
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
            cull: raster::Cull::Back,
            edge: raster::EdgeRule::TopLeft,
        };
        let stats = paint::packet(
            p,
            c.camera,
            &[paint::Input {
                mapping: &mapping,
                image: &image,
            }],
            shader::Globals::from_uniforms(&mapping.uniforms),
            state,
            |_| Ok([1.; 4]),
            |f, color| color.blend(&mut framebuffer, f.x, f.y),
        )
        .unwrap();
        fragments += stats.fragments;
    }
    text.push_str("_=>return None,})}\n");
    std::fs::write(out.join("cases.rs"), text).unwrap();
    let raw: Vec<u8> = pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    std::fs::write(out.join("golden.bin"), raw).unwrap();
    let start = wanted_round::assets::IMAGES[5].offset;
    let sprites = &data[start..start + 17 * 8192];
    std::fs::write(out.join("sprites.bin"), sprites).unwrap();
    let fold = |v: &[u8]| {
        v.iter().fold(2166136261u32, |sum, b| {
            sum.wrapping_mul(16777619) ^ u32::from(*b)
        })
    };
    let report = format!(
        "{{\"seed\":{},\"now_ms\":{},\"packets\":{},\"fragments\":{fragments},\"golden_fnv\":{},\"sprites_fnv\":{},\"scope\":\"Original captured paid static geometry; plain0x3d1a color target, no HUD/panel; not gameplay FPS\"}}\n",
        c.seed,
        c.now,
        c.packet_count,
        fold(&std::fs::read(out.join("golden.bin")).unwrap()),
        fold(sprites)
    );
    std::fs::write(out.join("dataset.json"), report).unwrap();
    assert_eq!(fragments, 138140);
    assert_eq!(c.region_stats.certified_fragments, fragments);
}

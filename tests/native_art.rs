use wanted_round::{
    symbol_animation::Name,
    symbol_catalog,
    symbol_scene::{
        self,
        art::{self, Error, Image},
        shader::{Globals, Program},
        uv::{self, Properties, Settings},
    },
    tile_animation::{Material, Tile},
    win_assets::{Player, SliceReader},
};
const BASE: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const STICKY: &[u8] = include_bytes!("../assets/winfx/sticky.bin");
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10, "{a:.17}!={b:.17}")
}
fn check(image: &Image<'_>, cases: &[Vec<f64>]) {
    let bounded = art::bounded::Sampler::new(image).unwrap();
    for row in cases {
        assert_eq!(image.tile(), Tile(row[0] as u32));
        let uv = [row[1], row[2]];
        let coord = image.coordinate(uv).unwrap();
        close(coord[0], row[3]);
        close(coord[1], row[4]);
        let word = row[5] as u16;
        assert_eq!(
            image.sample_packed(uv).unwrap(),
            art::Packed {
                rgb565: word,
                alpha: row[6] as u8,
            }
        );
        assert_eq!(bounded.sample_packed(uv), image.sample_packed(uv));
        let rgba = image.sample(uv).unwrap();
        for (a, b) in rgba.into_iter().zip([
            f64::from(word >> 11) / 31.,
            f64::from((word >> 5) & 63) / 63.,
            f64::from(word & 31) / 31.,
            row[6] / 255.,
        ]) {
            close(a, b)
        }
    }
}
#[test]
fn all629_real_packed_images_match10064_independent_coordinate_and_pixel_samples() {
    let rows: Vec<Vec<f64>> = include_str!("fixtures/native_art/samples.tsv")
        .lines()
        .map(|l| l.split('\t').map(|v| v.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 629 * 16);
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut scratch = Box::new([0u16; art::PIXELS]);
    let mut sticky = Box::new([0u8; art::PIXELS * 3]);
    let mut count = 0;
    for cases in rows.chunks_exact(16) {
        let tile = Tile(cases[0][0] as u32);
        match symbol_scene::texture(tile).unwrap() {
            symbol_scene::Texture::Static(name) => {
                check(&Image::static_image(name, &BASE).unwrap(), cases)
            }
            symbol_scene::Texture::Animation(symbol_catalog::Texture::Regular { .. }) => {
                check(&Image::regular(tile, &mut scratch).unwrap(), cases)
            }
            symbol_scene::Texture::Animation(symbol_catalog::Texture::Sticky { index }) => {
                let f = player
                    .decode(usize::from(index), &mut compressed, &mut decoded)
                    .unwrap();
                assert_eq!(f.index(), usize::from(index));
                check(&Image::sticky(tile, &f, &mut sticky).unwrap(), cases)
            }
        }
        count += 1;
    }
    assert_eq!(count, 629);
}
#[test]
fn actual_material_shader_fetches_real_static_and_animation_art_without_time_selection() {
    let mut cat = Box::<symbol_catalog::Catalog>::new_uninit();
    let bank = symbol_catalog::Catalog::initialize(&mut cat).bank();
    let tile = bank.clips[0].frames[12].unwrap();
    let mut scratch = Box::new([0u16; art::PIXELS]);
    let image = Image::regular(tile, &mut scratch).unwrap();
    let surface = symbol_scene::Surface::new(Some(tile), Some(350.), Some(350.));
    let mapping = uv::resolve(&surface, 0, Properties::CONSTRUCTOR, Settings::CONSTRUCTOR)
        .unwrap()
        .unwrap();
    let uniforms = [mapping.uniforms];
    let program = Program::new(&uniforms, Globals::from_uniforms(&uniforms[0])).unwrap();
    let mut nonzero = 0;
    for y in 0..32 {
        for x in 0..32 {
            let color = program
                .shade(
                    program.vertex([(x as f64 + 0.5) / 32., (y as f64 + 0.5) / 32.]),
                    [1.; 4],
                    |index, uv| {
                        assert_eq!(index, 0);
                        image.sample(uv)
                    },
                )
                .unwrap();
            assert!(color.into_iter().all(|v| v >= 0. && v <= 1.));
            nonzero += usize::from(color[3] > 0.);
        }
    }
    assert!(nonzero > 0);
    assert_eq!(image.tile(), tile);
    let mut hashes = Vec::new();
    for n in 16..21 {
        let image = Image::static_image(Name(n), &BASE).unwrap();
        let r = uv::region(image.tile()).unwrap();
        let mut values = Vec::new();
        for y in 0..64 {
            for x in 0..64 {
                let original = [
                    175. + (x as f64 + 0.5 - 32.) / art::SOURCE_SCALE[0],
                    175. + (y as f64 + 0.5 - 32.) / art::SOURCE_SCALE[1],
                ];
                let uv = core::array::from_fn(|i| {
                    (original[i] - f64::from(r.offset[i]) + f64::from(r.xy[i]))
                        / f64::from(r.atlas[i])
                });
                values.extend(image.sample(uv).unwrap().map(f64::to_bits));
            }
        }
        hashes.push(values);
    }
    for i in 1..5 {
        assert_ne!(
            hashes[0], hashes[i],
            "Distinct original DEAD variant was aliased"
        );
    }
}
#[test]
fn checked_frame_ordinals_survive_cache_restore_and_reject_other_sticky_art() {
    let mut dictionary = vec![0; 13479];
    let mut p = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut compressed = vec![0; p.max_compressed];
    let mut decoded = vec![0; p.max_decoded];
    let mut scratch = Box::new([0; art::PIXELS * 3]);
    let mut cat = Box::<symbol_catalog::Catalog>::new_uninit();
    let bank = symbol_catalog::Catalog::initialize(&mut cat).bank();
    let frames = bank.clips[21].frames;
    let f = p.decode(7, &mut compressed, &mut decoded).unwrap();
    assert_eq!(f.index(), 7);
    assert!(Image::sticky(frames[7].unwrap(), &f, &mut scratch).is_ok());
    assert!(matches!(
        Image::sticky(frames[8].unwrap(), &f, &mut scratch),
        Err(Error::Frame)
    ));
    let n = p.decoded_len(7).unwrap();
    let f = p.decoded_frame(7, &decoded[..n]).unwrap();
    assert_eq!(f.index(), 7);
    assert!(Image::sticky(frames[7].unwrap(), &f, &mut scratch).is_ok());
}
#[test]
fn bad_routes_missing_bytes_and_nonfinite_coordinates_fail_without_substitute_art() {
    let empty: &[u8] = &[];
    assert!(matches!(
        Image::static_image(Name(0), &empty),
        Err(Error::Asset)
    ));
    assert!(matches!(
        Image::static_image(Name(21), &BASE),
        Err(Error::Texture)
    ));
    let mut scratch = Box::new([0; art::PIXELS]);
    assert!(matches!(
        Image::regular(Tile(0), &mut scratch),
        Err(Error::Texture)
    ));
    let image = Image::static_image(Name(0), &BASE).unwrap();
    assert_eq!(image.sample([f64::NAN, 0.]), Err(Error::Coordinates));
    assert_eq!(image.sample([f64::INFINITY, 0.]), Err(Error::Coordinates));
    assert_eq!(image.sample([-10., -10.]), Ok([0.; 4]));
}

#[test]
fn all25_sticky_frames_keep_exact_partial_alpha_through_real_atlas_sampling() {
    let rows: Vec<Vec<f64>> = include_str!("fixtures/native_art/partial.tsv")
        .lines()
        .map(|l| l.split('\t').map(|v| v.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 75);
    let mut dictionary = vec![0; 13479];
    let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
    let mut compressed = vec![0; player.max_compressed];
    let mut decoded = vec![0; player.max_decoded];
    let mut scratch = Box::new([0; art::PIXELS * 3]);
    for cases in rows.chunks_exact(3) {
        let tile = Tile(cases[0][0] as u32);
        let symbol_catalog::Texture::Sticky { index } = symbol_catalog::texture(tile).unwrap()
        else {
            panic!()
        };
        let frame = player
            .decode(usize::from(index), &mut compressed, &mut decoded)
            .unwrap();
        let image = Image::sticky(tile, &frame, &mut scratch).unwrap();
        check(&image, cases);
        assert!(cases.iter().all(|v| v[6] > 0. && v[6] < 255.));
    }
}

#[test]
fn actual_retained_animations_use_their_current_real_art_in_shader_fetches() {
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
                // Actual selected packed art; geometry coverage/GPU filtering remain separate.
                let uniforms = [m.uniforms];
                let selected = m.tile;
                let mut scratch = Box::new([0; art::PIXELS]);
                let mut alpha_scratch = Box::new([0; art::PIXELS * 3]);
                let mut dictionary = vec![0; 13479];
                let mut player = Player::open(SliceReader(STICKY), &mut dictionary).unwrap();
                let mut compressed = vec![0; player.max_compressed];
                let mut decoded = vec![0; player.max_decoded];
                let frame = if let Some(symbol_catalog::Texture::Sticky { index }) =
                    symbol_catalog::texture(selected)
                {
                    Some(
                        player
                            .decode(usize::from(index), &mut compressed, &mut decoded)
                            .unwrap(),
                    )
                } else {
                    None
                };
                let image = match symbol_scene::texture(selected).unwrap() {
                    symbol_scene::Texture::Static(name) => {
                        Image::static_image(name, &BASE).unwrap()
                    }
                    symbol_scene::Texture::Animation(symbol_catalog::Texture::Regular {
                        ..
                    }) => Image::regular(selected, &mut scratch).unwrap(),
                    symbol_scene::Texture::Animation(symbol_catalog::Texture::Sticky {
                        ..
                    }) => Image::sticky(selected, frame.as_ref().unwrap(), &mut alpha_scratch)
                        .unwrap(),
                };
                assert_eq!(image.tile(), selected);
                let program = wanted_round::symbol_scene::shader::Program::new(
                    &uniforms,
                    wanted_round::symbol_scene::shader::Globals::from_uniforms(&uniforms[0]),
                )
                .unwrap();
                for input in [[0., 0.], [0.5, 0.5], [1., 1.]] {
                    let color = program
                        .shade(program.vertex(input), [1.; 4], |_, uv| image.sample(uv))
                        .unwrap();
                    assert!(color.into_iter().all(|v| v >= 0. && v <= 1.));
                }
            }
            assert_eq!(scene.usage(), usage);
            scene.audit().unwrap();
        }
    }
}

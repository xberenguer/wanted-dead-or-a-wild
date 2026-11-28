use wanted_round::{
    symbol_animation::Name,
    symbol_scene::{
        art::{
            self, Image,
            bounded::{Address, Sampler},
        },
        uv,
    },
};
const BASE: &[u8] = include_bytes!("../assets/wanted-assets.bin");
fn address(image: &Image<'_>, uv: [f64; 2]) -> Result<Address, art::Error> {
    let p = image.coordinate(uv)?;
    if p.iter().any(|v| *v < 0. || *v >= image.side() as f64) {
        Ok(Address::Transparent)
    } else {
        Ok(Address::Pixel([p[0] as usize, p[1] as usize]))
    }
}
fn original_uv(image: &Image<'_>, p: [f64; 2]) -> [f64; 2] {
    let r = uv::region(image.tile()).unwrap();
    core::array::from_fn(|i| {
        (((p[i] - image.side() as f64 * 0.5) / art::SOURCE_SCALE[i]
            + f64::from(r.original[i]) * 0.5)
            - f64::from(r.offset[i])
            + f64::from(r.xy[i]))
            / f64::from(r.atlas[i])
    })
}
#[test]
fn certified_texels_and_transparency_match_reference_near_every_static_pixel_boundary() {
    let mut certified = 0;
    let mut uncertain = 0;
    let mut total = 0;
    let mut seed = 0x175c466_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    for name in 0..21 {
        let image = Image::static_image(Name(name), &BASE).unwrap();
        let sampler = Sampler::new(&image).unwrap();
        let mut check = |uv| {
            let expected = address(&image, uv).unwrap();
            match sampler.classify(uv) {
                Some(actual) => {
                    assert_eq!(actual, expected);
                    certified += 1
                }
                None => uncertain += 1,
            };
            assert_eq!(sampler.sample_packed(uv), image.sample_packed(uv));
            total += 1;
        };
        for axis in 0..2 {
            for edge in -1..=image.side() as i32 + 1 {
                for delta in [-0.1, -1e-7, -1e-14, 0., 1e-14, 1e-7, 0.1] {
                    let mut p = [31.25, 17.75];
                    p[axis] = f64::from(edge) + delta;
                    check(original_uv(&image, p));
                }
            }
        }
        for _ in 0..4096 {
            let p = core::array::from_fn(|_| (next() % 100000) as f64 / 1000. - 18.);
            check(original_uv(&image, p));
        }
    }
    assert!(certified > 80_000);
    assert!(uncertain > 10_000);
    assert_eq!(total, 105_714);
}
#[test]
fn nonfinite_huge_underflow_and_signed_zero_coordinates_keep_original_results() {
    let image = Image::static_image(Name(0), &BASE).unwrap();
    let sampler = Sampler::new(&image).unwrap();
    for value in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::from_bits(1),
        -f64::from_bits(1),
        0.,
        -0.,
        f64::from(f32::MAX),
        -f64::from(f32::MAX),
    ] {
        for uv in [[value, 0.], [0., value], [value, value]] {
            let expected = image.sample_packed(uv);
            if let Some(actual) = sampler.classify(uv) {
                assert_eq!(Ok(actual), address(&image, uv));
            };
            assert_eq!(sampler.sample_packed(uv), expected);
        }
    }
}

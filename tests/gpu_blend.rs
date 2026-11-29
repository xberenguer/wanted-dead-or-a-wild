// Frozen before the new conversion/alpha shortcuts; includes the original
// separately rounded division and libm rintf path, not the new implementation.
#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../docs/evidence/v0.2.16-artwork-speed/host/profile/src/lib.rs"]
mod reference;
use wanted_round::symbol_scene::gpu_profile::sampling::{self, Error};

fn next(state: &mut u64) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 16) as u32
}

#[test]
fn rounding_boundaries_and_all_destination_bytes_match_the_frozen_conversion() {
    for i in 0..=255 {
        let center = (i as f32 + 0.5) / 255.0;
        for delta in -128..=128 {
            let v = f32::from_bits(center.to_bits().wrapping_add_signed(delta));
            let destination = [47, 131, 255, 19];
            let source = [v, 1.0 - v, v, 1.0];
            assert_eq!(
                sampling::source_over_rgba8(destination, source).unwrap(),
                reference::symbol_scene::gpu_profile::sampling::source_over_rgba8(
                    destination,
                    source
                )
                .unwrap()
            );
        }
    }
    for d in 0..=255u8 {
        for a in [
            -1.0,
            -0.0,
            0.0,
            f32::from_bits(1),
            0.001,
            0.25,
            0.5,
            0.999,
            1.0,
            2.0,
        ] {
            for v in [-1.0, 0.0, 0.001, 0.25, 0.5, 0.999, 1.0, 2.0] {
                let destination = [d, d.wrapping_mul(17), 255 - d, d.wrapping_add(91)];
                let source = [v, 0.5, 1.0 - v, a];
                assert_eq!(
                    sampling::source_over_rgba8(destination, source).unwrap(),
                    reference::symbol_scene::gpu_profile::sampling::source_over_rgba8(
                        destination,
                        source
                    )
                    .unwrap()
                );
            }
        }
    }
}

#[test]
fn finite_source_ranges_match_and_nonfinite_rgb_is_rejected_at_alpha_endpoints() {
    let mut state = 0x8b7e21c049dafe31u64;
    for i in 0..100_000 {
        let destination = next(&mut state).to_le_bytes();
        let mut source = core::array::from_fn::<_, 4, _>(|_| f32::from_bits(next(&mut state)));
        if !source.into_iter().all(f32::is_finite) {
            continue;
        }
        source[3] = match i % 3 {
            0 => 0.0,
            1 => 1.0,
            _ => (next(&mut state) >> 8) as f32 / 16777215.0,
        };
        assert_eq!(
            sampling::source_over_rgba8(destination, source).unwrap(),
            reference::symbol_scene::gpu_profile::sampling::source_over_rgba8(destination, source)
                .unwrap(),
            "source {source:?} destination {destination:?}"
        );
    }
    // Invalid RGB must still be rejected when alpha would otherwise skip work.
    for a in [0.0, 1.0] {
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                sampling::source_over_rgba8([17; 4], [v, 0.0, 0.0, a]),
                Err(Error::NonFinite)
            );
        }
    }
}

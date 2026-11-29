// Copyright 2016 The SwiftShader Authors. All Rights Reserved.
// Measured LINEAR equations adapted under Apache-2.0; see
// third_party/swiftshader-profile/{LICENSE,README.md}.
//! Exact RGBA8 output certificate for opaque LINEAR samples.
//! The existing Float32 sampler is unchanged; near ties retain Float32 evaluation.
use super::{Error, NORMALIZE, SampleError, unorm8 as quantize};

#[inline(always)]
fn ready() -> bool {
    super::super::fma::environment_ready()
}
#[inline(always)]
fn channel<const I: usize>(t: &[[u8; 4]; 4], fraction: [f32; 2]) -> f32 {
    let a = f32::from(t[0][I]) + fraction[0] * (f32::from(t[1][I]) - f32::from(t[0][I]));
    let b = f32::from(t[2][I]) + fraction[0] * (f32::from(t[3][I]) - f32::from(t[2][I]));
    (a + fraction[1] * (b - a)) * f32::from_bits(0x3b808081)
}
/// Same four source callbacks in the same order, including transparent pixels.
/// Only the blended RGBA8 result is returned, not preblend float colours.
fn linear_over<const CERT: bool, E>(
    destination: [u8; 4],
    extent: [usize; 2],
    uv: [f32; 2],
    mut fetch: impl FnMut(usize, usize) -> Result<[u8; 4], E>,
) -> Result<([u8; 4], Route), SampleError<E>> {
    if !ready() {
        return Err(SampleError::Profile(Error::FloatingEnvironment));
    }
    if extent.into_iter().any(|v| v == 0 || v > 16384) {
        return Err(SampleError::Profile(Error::Extent));
    }
    if !uv.into_iter().all(f32::is_finite) {
        return Err(SampleError::Profile(Error::NonFinite));
    }
    if uv.into_iter().any(|v| !(0.0..=1.0).contains(&v)) {
        return Err(SampleError::Profile(Error::Coordinates));
    }
    let p = [
        uv[0] * extent[0] as f32 - 0.5,
        uv[1] * extent[1] as f32 - 0.5,
    ];
    let base = p.map(libm::floorf);
    let fraction = [p[0] - base[0], p[1] - base[1]];
    let mut taps = [[0; 4]; 4];
    for y in 0..2 {
        for x in 0..2 {
            let px = (base[0] as i32 + x).clamp(0, extent[0] as i32 - 1) as usize;
            let py = (base[1] as i32 + y).clamp(0, extent[1] as i32 - 1) as usize;
            taps[(y * 2 + x) as usize] = fetch(px, py).map_err(SampleError::Texel)?;
        }
    }
    // The separate source-over stage checks the control state after callbacks.
    // Retain that rejection even when filtering and blending share one function.
    if !ready() {
        return Err(SampleError::Profile(Error::FloatingEnvironment));
    }
    Ok(resolve::<CERT>(destination, taps, fraction))
}
/// Separately rounded Float32 evaluation outside the byte certificate.
fn fallback(destination: [u8; 4], taps: [[u8; 4]; 4], fraction: [f32; 2]) -> [u8; 4] {
    let alpha = channel::<3>(&taps, fraction).clamp(0., 1.);
    if alpha == 0. {
        return destination;
    }
    let rgb = [
        channel::<0>(&taps, fraction),
        channel::<1>(&taps, fraction),
        channel::<2>(&taps, fraction),
    ]
    .map(|v| v.clamp(0., 1.));
    if alpha == 1. {
        return [quantize(rgb[0]), quantize(rgb[1]), quantize(rgb[2]), 255];
    }
    let inverse = 1. - alpha;
    [
        quantize(rgb[0] * alpha + NORMALIZE[destination[0] as usize] * inverse),
        quantize(rgb[1] * alpha + NORMALIZE[destination[1] as usize] * inverse),
        quantize(rgb[2] * alpha + NORMALIZE[destination[2] as usize] * inverse),
        quantize(alpha + NORMALIZE[destination[3] as usize] * inverse),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Route {
    Float = 0,
    Transparent = 1,
    Opaque = 2,
}
/// Exact Q24 only. Never quantizes an unrepresentable fraction.
#[inline(always)]
fn q24(value: f32) -> Option<u32> {
    let bits = value.to_bits();
    if bits == 0 || bits == 0x80000000 {
        return Some(0);
    }
    if bits == 0x3f800000 {
        return Some(1 << 24);
    }
    if bits >> 31 != 0 {
        return None;
    }
    let e = (bits >> 23) & 255;
    if !(103..=126).contains(&e) {
        return None;
    }
    let m = (bits & 0x7fffff) | 0x800000;
    let shift = 126 - e;
    if m & ((1u32 << shift) - 1) != 0 {
        return None;
    }
    Some(m >> shift)
}
/// Q48 exact ideal, admitted only farther than 2^-12 from any half integer.
#[inline(always)]
fn certify_channel(t: [u8; 4], x: u32, y: u32) -> Option<u8> {
    let q = 1u32 << 24;
    // Both nonnegative weighted sums are <=255Q<2^32. The exact fractions
    // have already been certified <=Q; no intermediate arithmetic wraps.
    let a = u32::from(t[0]) * (q - x) + u32::from(t[1]) * x;
    let b = u32::from(t[2]) * (q - x) + u32::from(t[3]) * x;
    let ideal = u64::from(a) * u64::from(q - y) + u64::from(b) * u64::from(y);
    let high = (ideal >> 32) as u16;
    if (0x7ff0..=0x8010).contains(&high) {
        return None;
    }
    Some(((ideal + (1u64 << 47)) >> 48) as u8)
}
/// Preconditions are established by linear_over: finite fractions in [0,1],
/// u8 taps, unity tint and the admitted FCR.
fn resolve<const CERT: bool>(
    destination: [u8; 4],
    taps: [[u8; 4]; 4],
    fraction: [f32; 2],
) -> ([u8; 4], Route) {
    if CERT && taps.iter().all(|v| v[3] == 0) {
        return (destination, Route::Transparent);
    }
    if CERT && taps.iter().all(|v| v[3] == 255) {
        if let (Some(x), Some(y)) = (q24(fraction[0]), q24(fraction[1])) {
            if let (Some(r), Some(g), Some(b)) = (
                certify_channel(taps.map(|v| v[0]), x, y),
                certify_channel(taps.map(|v| v[1]), x, y),
                certify_channel(taps.map(|v| v[2]), x, y),
            ) {
                return ([r, g, b, 255], Route::Opaque);
            }
        }
    }
    (fallback(destination, taps, fraction), Route::Float)
}

/// LINEAR/CLAMP_TO_EDGE RGBA8 followed by straight-alpha source-over.
/// Returns the same bytes as the separate float sampler/blender in the admitted
/// RNE profile. Fully opaque taps may use an exact Q24/Q48 byte certificate;
/// near-half boundaries or inexact fractions retain the original Float32 path.
/// All four source callbacks, their order and texel errors are retained. No tint,
/// sRGB, mipmaps, premultiplication or other blend modes are applied here.
/// Retain the measured FCR (zero on Xtensa), including across source callbacks.
pub fn linear_over_rgba8<E>(
    destination: [u8; 4],
    extent: [usize; 2],
    uv: [f32; 2],
    fetch: impl FnMut(usize, usize) -> Result<[u8; 4], E>,
) -> Result<[u8; 4], SampleError<E>> {
    // Xtensa without the measured hardware profile retains only the Float32 path.
    const CERT: bool = !cfg!(target_arch = "xtensa")
        || cfg!(all(feature = "gpu-profile-s3-fma", target_feature = "fp"));
    linear_over::<CERT, _>(destination, extent, uv, fetch).map(|(pixel, _)| pixel)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use crate::symbol_scene::gpu_profile::sampling::{self, SampleError};
    use std::vec::Vec;
    fn next(s: &mut u64) -> u32 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s >> 16) as u32
    }
    fn reference(dest: [u8; 4], t: [[u8; 4]; 4], f: [f32; 2]) -> [u8; 4] {
        let color = core::array::from_fn(|i| {
            let a = f32::from(t[0][i]) + f[0] * (f32::from(t[1][i]) - f32::from(t[0][i]));
            let b = f32::from(t[2][i]) + f[0] * (f32::from(t[3][i]) - f32::from(t[2][i]));
            (a + f[1] * (b - a)) * f32::from_bits(0x3b808081)
        });
        sampling::source_over_rgba8(dest, color).unwrap()
    }
    #[test]
    fn certificate_properties_and_callback_errors() {
        let mut qchecks = 0;
        for q in 0..=1u32 << 24 {
            let f = q as f32 / 16777216.;
            assert_eq!(super::q24(f), Some(q));
            qchecks += 1;
        }
        for bits in [
            0, 0x80000000, 1, 0x007fffff, 0x00800000, 0x337fffff, 0x33800000, 0x3f800000,
            0x3f800001, 0xbf000000, 0x7fc00001, 0x7f800000,
        ] {
            let f = f32::from_bits(bits);
            let exact = f64::from(f) * 16777216.;
            let expected =
                if f.is_finite() && (0.0..=1.).contains(&f) && exact == libm::trunc(exact) {
                    Some(exact as u32)
                } else {
                    None
                };
            assert_eq!(super::q24(f), expected);
            qchecks += 1;
        }
        let mut seed = 0x693a0edb5c11a04fu64;
        let mut compared = 0;
        let mut routes = [0u64; 3];
        let mut check = |dest, taps, f| {
            let expected = reference(dest, taps, f);
            let (actual, route) = super::resolve::<true>(dest, taps, f);
            assert_eq!(
                actual, expected,
                "taps={taps:?} fraction={f:?} route={route:?}"
            );
            routes[route as usize] += 1;
            compared += 1;
        };
        for i in 0..4_000_000 {
            let mut taps = core::array::from_fn(|_| next(&mut seed).to_le_bytes());
            match i % 8 {
                0 => {
                    for t in &mut taps {
                        t[3] = 0;
                    }
                }
                1..=6 => {
                    for t in &mut taps {
                        t[3] = 255;
                    }
                }
                _ => {}
            }
            let fraction = if i % 4 == 0 {
                [
                    f32::from_bits(next(&mut seed) % 0x3f800001),
                    f32::from_bits(next(&mut seed) % 0x3f800001),
                ]
            } else {
                [
                    (next(&mut seed) & 0xffffff) as f32 / 16777216.,
                    (next(&mut seed) & 0xffffff) as f32 / 16777216.,
                ]
            };
            check(next(&mut seed).to_le_bytes(), taps, fraction);
        }
        // Genuine near-tie Float32 neighborhoods; no nearest-integer shortcut is
        // permitted when the exact Q48 ideal lies inside the conservative guard.
        for value in 0..255 {
            let center = (value as f32 + 0.5) / 255.;
            for delta in -512..=512 {
                let f = f32::from_bits(center.to_bits().wrapping_add_signed(delta));
                check(
                    [83, 129, 255, 19],
                    [
                        [0, 255, 0, 255],
                        [255, 0, 255, 255],
                        [0, 255, 0, 255],
                        [255, 0, 255, 255],
                    ],
                    [f, 0.5],
                );
            }
        }
        for delta in -5000..=5000 {
            let x = ((1u32 << 23) as i32 + delta) as u32;
            let got = super::certify_channel([0, 1, 0, 1], x, 0);
            if delta.abs() <= 4096 {
                assert_eq!(got, None);
            }
            if let Some(v) = got {
                assert_eq!(v, u8::from(delta > 0));
            }
        }
        // Compare the actual public sampler+blend, coordinates/callback ordering and
        // errors, rather than only the separately supplied-fraction reference above.
        let mut entry_checks = 0;
        for extent in [[1, 1], [17, 19], [2048, 2048], [16384, 1]] {
            for i in 0..50_000 {
                let uv = [
                    (next(&mut seed) >> 8) as f32 / 16777215.,
                    (next(&mut seed) >> 8) as f32 / 16777215.,
                ];
                let dest = next(&mut seed).to_le_bytes();
                let mut a = Vec::new();
                let mut b = Vec::new();
                let color = |x: usize, y: usize| {
                    let mut v = ((x as u32).wrapping_mul(0x9e3779b9)
                        ^ (y as u32).wrapping_mul(0x7f4a7c15))
                    .to_le_bytes();
                    if i % 3 == 0 {
                        v[3] = 255;
                    } else if i % 3 == 1 {
                        v[3] = 0;
                    }
                    v
                };
                let expected = sampling::linear_rgba8(extent, uv, |x, y| {
                    a.push((x, y));
                    Ok::<_, u8>(color(x, y))
                })
                .and_then(|c| sampling::source_over_rgba8(dest, c).map_err(SampleError::Profile));
                let actual = super::linear_over::<true, _>(dest, extent, uv, |x, y| {
                    b.push((x, y));
                    Ok::<_, u8>(color(x, y))
                })
                .map(|v| v.0);
                assert_eq!(actual, expected);
                assert_eq!(a, b);
                entry_checks += 1;
            }
        }
        for (extent, uv) in [
            ([0, 1], [0., 0.]),
            ([16385, 1], [0., 0.]),
            ([1, 1], [f32::NAN, 0.]),
            ([1, 1], [0., f32::INFINITY]),
            ([1, 1], [-0.01, 0.]),
            ([1, 1], [0., 1.01]),
        ] {
            let mut callbacks = 0;
            let actual = super::linear_over::<true, _>([0; 4], extent, uv, |_, _| {
                callbacks += 1;
                Ok::<_, u8>([0; 4])
            });
            assert!(actual.is_err());
            assert_eq!(callbacks, 0);
            entry_checks += 1;
        }
        for fail in 1..=4 {
            let (mut a, mut b) = (0, 0);
            let expected = sampling::linear_rgba8([1, 1], [0., 1.], |_, _| {
                a += 1;
                if a == fail { Err(7) } else { Ok([255; 4]) }
            })
            .and_then(|c| sampling::source_over_rgba8([0; 4], c).map_err(SampleError::Profile));
            let actual = super::linear_over::<true, _>([0; 4], [1, 1], [0., 1.], |_, _| {
                b += 1;
                if b == fail { Err(7) } else { Ok([255; 4]) }
            })
            .map(|v| v.0);
            assert_eq!(actual, expected);
            assert_eq!(a, b);
            entry_checks += 1;
        }
        assert!(routes[0] > 100_000 && routes[1] > 100_000 && routes[2] > 1_000_000);
        std::println!(
            "{{\"passed\":true,\"q24_checks\":{qchecks},\"pixel_comparisons\":{compared},\"entry_checks\":{entry_checks},\"routes_float_transparent_opaque\":{routes:?}}}"
        );
    }
}

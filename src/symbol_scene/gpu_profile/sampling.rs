// Copyright 2016 The SwiftShader Authors. All Rights Reserved.
// Measured Float32 bilinear evaluation follows SwiftShader SamplerCore.cpp.
// Apache-2.0; see third_party/swiftshader-profile/{LICENSE,README.md}.
//! Experimental RGBA8, one mip level, LINEAR/CLAMP_TO_EDGE sampling and
//! straight-alpha source-over into RGBA8. No sRGB, compressed-format decode,
//! mip selection or other blend modes. The recorded software profile is the oracle.

mod composed;
pub mod paged;
pub use composed::linear_over_rgba8;

// Keep the separately rounded division, rather than multiplying by a rounded
// reciprocal. All 256 words were checked against runtime division on the S3.
const NORMALIZE: [f32; 256] = {
    let mut result = [0.0; 256];
    let mut i = 0;
    while i < 256 {
        result[i] = i as f32 / 255.0;
        i += 1;
    }
    result
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    FloatingEnvironment,
    Extent,
    NonFinite,
    Coordinates,
}
#[derive(Debug, PartialEq, Eq)]
pub enum SampleError<E> {
    Profile(Error),
    Texel(E),
}

/// Normalized coordinates in [0,1]; duplicate edge taps implement clamp-to-edge.
/// The callback returns the exact four stored UNORM8 components, without
/// premultiplication, gamma conversion or quantization to the device format.
pub fn linear_rgba8<E>(
    extent: [usize; 2],
    uv: [f32; 2],
    mut fetch: impl FnMut(usize, usize) -> Result<[u8; 4], E>,
) -> Result<[f32; 4], SampleError<E>> {
    if !super::fma::environment_ready() {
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
    let p = core::array::from_fn::<_, 2, _>(|i| uv[i] * extent[i] as f32 - 0.5);
    let base = p.map(libm::floorf);
    let fraction = [p[0] - base[0], p[1] - base[1]];
    let mut taps = [[0.0; 4]; 4];
    for y in 0..2 {
        for x in 0..2 {
            let px = (base[0] as i32 + x).clamp(0, extent[0] as i32 - 1) as usize;
            let py = (base[1] as i32 + y).clamp(0, extent[1] as i32 - 1) as usize;
            taps[(y * 2 + x) as usize] = fetch(px, py).map_err(SampleError::Texel)?.map(f32::from);
        }
    }
    Ok(core::array::from_fn(|i| {
        // These operations round separately; an FMA changes captured float words.
        let a = taps[0][i] + fraction[0] * (taps[1][i] - taps[0][i]);
        let b = taps[2][i] + fraction[0] * (taps[3][i] - taps[2][i]);
        (a + fraction[1] * (b - a)) * f32::from_bits(0x3b808081)
    }))
}

/// SRC_ALPHA/ONE_MINUS_SRC_ALPHA RGB; ONE/ONE_MINUS_SRC_ALPHA alpha.
/// Fixed-point attachment inputs/factors are clamped before blending. Each draw
/// converts back to UNORM8 with round-to-nearest-even, preserving draw order.
pub fn source_over_rgba8(destination: [u8; 4], source: [f32; 4]) -> Result<[u8; 4], Error> {
    if !super::fma::environment_ready() {
        return Err(Error::FloatingEnvironment);
    }
    if !source.into_iter().all(f32::is_finite) {
        return Err(Error::NonFinite);
    }
    let source = source.map(|v| v.clamp(0.0, 1.0));
    // Validate every component before taking either alpha endpoint shortcut.
    // Destination byte / 255, blended at alpha=0, round-trips to that byte.
    if source[3] == 0.0 {
        return Ok(destination);
    }
    if source[3] == 1.0 {
        return Ok([unorm8(source[0]), unorm8(source[1]), unorm8(source[2]), 255]);
    }
    let inverse = 1.0 - source[3];
    Ok(core::array::from_fn(|i| {
        let input = if i == 3 {
            source[i]
        } else {
            source[i] * source[3]
        };
        let output = input + NORMALIZE[usize::from(destination[i])] * inverse;
        unorm8(output)
    }))
}

/// Finite input under the admitted RNE profile. After the separately rounded
/// multiply by 255, adding 2^23 rounds [0,255] to an integer with ties to even.
/// The resulting mantissa increment is that integer. No reciprocal or FMA is
/// substituted for either separately rounded operation.
#[inline(always)]
fn unorm8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 8_388_608.0)
        .to_bits()
        .wrapping_sub(0x4b000000) as u8
}

#[cfg(test)]
mod tests {
    #[test]
    fn normalization_words_equal_separately_rounded_runtime_division() {
        for (i, expected) in super::NORMALIZE.into_iter().enumerate() {
            let actual = core::hint::black_box(i as f32) / core::hint::black_box(255.0);
            assert_eq!(actual.to_bits(), expected.to_bits(), "destination byte {i}");
        }
    }
}

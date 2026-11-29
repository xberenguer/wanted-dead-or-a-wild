# Opaque byte-output certificate

This argument is bounded to the measured binary32 round-to-nearest-even
LINEAR/CLAMP_TO_EDGE sampler followed by straight-alpha source-over into RGBA8.
It does not replace the public Float32 sampler or claim preblend-float identity
for an integer computation. It establishes the same final bytes for a subset
of samples; all others retain the existing separately rounded Float32 path.

The entry point checks the extent and coordinates as before, computes the same
Float32 texel positions/fractions, then fetches the same four stored RGBA8 taps
in the same row-major order. Missing texels short-circuit at the same callback.
The measured FCR must remain zero on the S3, including across callbacks. The
post-callback check retains the separate blender's environment rejection.

Both interpolation fractions must be exactly representable with denominator
2^24. Bit inspection accepts that representation without rounding it. Zero,
negative zero and one are handled explicitly; other inexact values use Float32.
No UV, time, coordinate or fraction is quantized to force a certificate.

## Bounded Float32 error

Let `u = 2^-17`, a conservative absolute RNE error bound for a Float32 operation
whose exact result has magnitude below 256. The four tap bytes are integers
in [0,255], so each first tap subtraction is exact. Each first-row lerp has
one rounded product and one rounded sum: at most `2u` absolute error.

The rounded rows lie inside [-2u,255+2u]. Their difference and its product by
the fraction remain below 256 in magnitude. Interpolating those rounded row
values propagates their input errors convexly, at most `2u`; the outer
subtraction/product/sum add another `3u`. Thus the final raw-byte lerp is at
most `5u` away from exact bilinear interpolation. All intermediates stay finite.

The exact value of the Float32 normalization constant is
`C = 8421505 / 2^31`, with `C - 1/255 = 127 / (255 × 2^31)`.
The normalized product remains below 2 in magnitude, so its RNE error is at
most `2^-24`. Clamp is nonexpansive relative to the ideal normalized result
inside [0,1]. The following separately rounded multiplication by 255 has at
most `u` absolute error. Therefore the final pre-integer value differs from
the ideal raw-byte result by no more than

```
E = (5u × C + 255 × (C - 1/255) + 2^-24) × 255 + u
  = 21407859323 / 281474976710656
  ≈ 0.0000760559946507
  < 2^-13 < 2^-12.
```

The existing final conversion adds 2^23 to the clamped, separately rounded
`value × 255`. In the admitted RNE profile its unit spacing rounds that value
to the nearest integer with ties to even. Its own native rounding-boundary
checks are preserved in the preceding blend evidence.

For fully opaque taps, the alpha lerps are exactly 255. The exact `255 × C`
is above one by `127/2^31`, strictly less than the half-ULP above one,
`128/2^31`. Its Float32 product is therefore exactly one. Source-over then
ignores the destination RGB and emits alpha 255. For four zero-alpha taps,
alpha is exactly zero and the destination bytes are retained. Skipped RGB
calculations remain finite by the same input/intermediate bounds.

## Exact integer comparison

Set `Q = 2^24`, with the exact fractions `x/Q` and `y/Q`. Compute

```
a = t0 × (Q - x) + t1 × x
b = t2 × (Q - x) + t3 × x
ideal = a × (Q - y) + b × y
```

`a,b ≤ 255Q < 2^32`, and `ideal ≤ 255Q² < 2^56`. The additions, products and
rounding bias fit u64 without overflow. The ideal raw-byte value is the exact
rational `ideal / Q²`.

The helper inspects its high 16 fractional bits and rejects every value in
`0x7ff0..=0x8010`. This includes all values within `2^-12` of any half integer.
Every accepted value is strictly farther from a rounding boundary than `E`,
so the original Float32 result cannot cross that boundary. The integer result
`(ideal + 2^47) >> 48` must then match the existing final RNE byte. Exact ties
and nearby values always use Float32; ties are never guessed.

All RGB channels must pass. Any partial alpha, inexact fraction or guarded
channel takes the Float32 path. A non-unity shader tint must be processed by
the caller's appropriate original path; this texture-over API does not apply
tint, sRGB, mipmaps or a different blend operation.

`proof.py` checks these rational constants, inequalities, alpha rounding and
integer bounds exactly. It is an executable check of this stated IEEE/RNE
argument, not an exhaustive compiler or arbitrary GPU proof. Independent
float-pipeline comparisons, actual original-shader output frames and native
arithmetic/environment checks provide separate implementation evidence.

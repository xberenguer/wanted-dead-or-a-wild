# Exact narrowed-weight RGBA8 composition

The narrowed-weight candidate uses **4.93% less CPU time** than the
separate sampler/blender in this native image: **444.64 ms → 422.74 ms**,
including RGB565 output. Every tested original-shader pixel matches. Its
optional `sampling::linear_over_rgba8` API is adopted in the experimental source
renderer; **live Game is unchanged**. The pass remains well above the 33.3 ms
budget for 30 FPS. [Measurements](measurements.json) · [Native checks](native-checks.json) · [Serial log](native-serial.log).

| Path | Native render times, ms | Mean, ms |
|---|---|---|
| Separate Float32 sampler/blend | 444.668 / 444.610 | 444.64 |
| Combined Float32 sampler/blend | 430.055 / 430.071 | 430.06 |
| Wide integer certificate | 452.883 / 452.894 | 452.89 |
| Narrow integer weights | 422.900 / 422.571 | 422.74 |

Order is 0/1/2/3/3/2/1/0, two observations per path. Narrow weights use
1.70% less time than combined float, and about 6.66% less than the wide
integer variant in the same image. This isolates arithmetic width without
substituting a baseline from another image. The earlier
[wide-only experiment](../v0.2.16-certified-filter/README.md) was slower and
remains diagnostic. Absolute timings across images are not combined into a
cumulative speed claim or a general scene-performance guarantee.

All paths process the same 25 objects/50 triangles, 138,140 fragment callbacks,
50,733 shaded samples, 202,932 logical texture taps and 1,030 audio polls. They
preserve primitive order at each pixel and write completed rows as RGB565.
Outer cycle/time counters agree with 240 MHz. There is no pixel-loop timer
instrumentation; output comparison and SHA run afterward. The panel is idle
and no Game/outcome calls occur.

All eight 217,156-pixel RGB565 outputs match, SHA256
`a5cb1a1e9daebea1ed102b132e94bd5649f029d13fb2b8f59a8ff89effa5404c`.
The separate untimed check also matches all four complete RGBA8 frames before
device-format conversion: **868,624 pixels, zero differences**. Conversion
cannot hide a channel difference.

## Bounded arithmetic and adoption

The API returns the same RGBA8 bytes as LINEAR/CLAMP_TO_EDGE followed by
straight-alpha source-over in the admitted RNE profile. It keeps the actual
Float32 coordinates/fractions, all four source callbacks, their order and early
texel errors. It applies no tint, sRGB, mipmaps or alternate blend mode.

Four opaque taps may use exact Q24 fractions and a Q48 bilinear value. Only
values safely away from byte-rounding boundaries are accepted. Near ties,
inexact fractions and partial alpha retain separately rounded Float32 math.
Four transparent taps retain the destination. There is no fraction quantization
or fitted pixel correction. The public preblend Float32 sampler stays unchanged.

The two first-row integer weighted sums are each bounded by `255 × 2^24`,
strictly below 2^32. Narrowing those intermediates to u32 is exact, with no
overflow or truncation. The final weighted sum remains u64. The wide and narrow
paths emit identical certificate decisions and bytes in host/native checks.
The conservative raw-byte Float32 error bound is less than 0.000076056; a larger
1/4096 neighborhood of every half integer is excluded.
[Argument](PROOF.md) · [Executable rational bounds](proof.py) · [Result](proof.json).

The measured frame selects 40,034 opaque certificates, 7,962 transparent
destination returns and 2,737 Float32 fallbacks. The first wide implementation
showed that certificate coverage alone does not predict speed.

Adoption reuses the parent's normalization table and quantizer instead of
duplicating them. Xtensa builds without the measured FPU profile use the
Float32-only path. The measured S3 profile checks FCR before and after source
callbacks. Callers retain the admitted floating environment; status flags are
outside the byte-output contract. No existing sampler API is replaced.

## Validation scope

Host properties compare **4,261,375 pixel cases** against the float pipeline
and both integer variants, **200,010 entry/order/error cases**, and **16,777,229
Q24 cases**, including every Q24 tick. They include near-tie neighborhoods,
partial alpha, unrepresentable fractions and callback failures.
[Properties](recorded-properties.log) · [Portable reproduction](public-reproduction.log).

The Waveshare independently passes **30,455 arithmetic cases** and four FP
admission checks, including callbacks that change FCR. Native mismatches and
environment errors are zero. FCR remains zero and saved FSR is restored.
[Native self-test](native-checks.json).

The adopted root passes **39 focused checks in each of default and S3-FMA
configurations**. The original 359 encoded frames and 25 preblend Float32
captures remain exact. The artwork test additionally compares the new API
against the separate pipeline at every mapped callback, then against the
complete original RGBA8 oracle. The adopted API's row output separately matches
all 217,156 RGBA8 pixels and all 217,156 RGB565 pixels in both configurations;
the unused buffer half is unchanged. [Adopted checks](adopted-tests.log) · [Adopted rows](adopted-scene.log).

The actual adopted API is also monomorphized in a no_std S3 compile check with
the measured `fp` feature. That object was compiled, not its standalone entry
point executed on-device; the native results above belong to the frozen
diagnostic candidates. [S3 compile check](s3-api-check.json) · [Compiler log](s3-api-check.log).

This does not repeat the complete 654-test foundation suite. The existing
115M-round mathematics gate passes unchanged source fingerprints. No new audit
simulation, outcome, probability or entropy change is claimed. [Math gate](math-unchanged.json).

## Restoration and remaining work

The runner restores the exact **4,259,840-byte** before envelope, including its
real tail, with literal full-byte readback. Each phase verifies twelve protected
spans using calibrated native MD5 against retained snapshots. Zero selectors,
assets or journals are written. Fresh mapped-ELF nonce proofs and normal runtime
checks pass. Handback is exact normal v0.2.16 at zero-credit reels, autoplay off,
saved 10% volume, sound on and music off. [Restoration](flash-restoration.json) · [Normal checks](restored-checks.json).

No normal-version bump or publication occurs; the next GitHub checkpoint is
v0.2.20. This prototype still uses the 868,624-byte shared comparison buffer,
with 1,864-byte RGBA8 row scratch and 434,312-byte packed output. Complete stack
high-water and runtime asset/scene ownership remain unproven. Raster/mapping
cost, full Game/panel integration, moving source animation, other texture
formats, UV rotation, eye-plane crossings and sustained 30+ FPS remain open.

## Reproduce candidate output checks

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-certified-filter32/host/Cargo.toml --bin properties --target-dir /tmp/wanted-certified32
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-certified-filter32/host/Cargo.toml --bin scene --target-dir /tmp/wanted-certified32
```

The frozen native core/candidates and exact original input/oracle bytes are
retained. Portable include/dependency paths change only. Exact native main and
scripts are recorded separately. Host timing is not device timing.
[Provenance](provenance.json) · [Build receipt](diagnostic-receipt.json).

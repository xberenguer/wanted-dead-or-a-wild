# Measured original-RGBA8 artwork profile

The corrected symbol-art pass matches **all 25 unmodified-shader RGBA32F
readbacks bit for bit: 21,715,600 Float32 words**, including cleared regions.
The complete 466² RGBA8 alpha-blended result also matches every pixel, closing
the 20 one-channel errors recorded by the preceding stage.
[Comparison](comparison.json) · [Independent fixtures](../../../tests/fixtures/gpu_artwork/README.md).
This is one declared local 25-object symbol scene with genuine source RGBA8
texels, rather than full game-screen or original-outcome identity.

## What changed

The measured triangle-list assembly places the last vertex first, in order
`[2,0,1]`, before sorting by minimum shader clip Y and maximum W. The old profile
sorted negated Y and omitted that assembly step. Equal-Y/equal-W cases can then
choose a different origin and coefficients even though their geometry and
coverage agree. Viewport projection still flips Y; its sign does not belong in
the separate clip-Y sort.

The implementation follows SwiftShader's[triangle-list assembly](https://github.com/google/swiftshader/blob/master/src/Device/Renderer.cpp)
and[gradient setup](https://github.com/google/swiftshader/blob/master/src/Pipeline/SetupRoutine.cpp).
The[ANGLE convention](https://chromium.googlesource.com/angle/angle/+/refs/heads/main/extensions/ANGLE_provoking_vertex.txt)
also documents last-vertex selection. Inspected upstream sources support the
implementation; they are not asserted to be the exact revisions bundled in Chrome.
The actual captured readbacks determine this measured profile.

Across all 6 vertex permutations and both Y signs, the adopted policy matches
all 128,313 raw diagnostic values—42,771 nonzero-alpha fragments, each with U,
V and reciprocal W—across 50 triangles. The selected policy has **zero** bit
differences.[Complete policy table](assembly-policies.json) · [Raw trace](sort-policy.log).
The diagnostic fragment explicitly changes its output and discards zero texture
alpha. It explains the setup correction; unmodified original-shader colour
captures remain the fidelity oracle.

The new `gpu_profile::sampling` module reads exact RGBA8 texels through a
callback and implements one-level LINEAR/CLAMP_TO_EDGE sampling plus straight
alpha source-over into RGBA8. Bilinear row lerps round their multiplies/adds
separately. The previous FMA sampler changes 4,566 captured component words;
the separate operations match every word. No coefficient fitting, coordinate
offset, pixel-specific patch, timing reselection or changed oracle is used.
[FMA result](fused-filter.log) · [Separate-operation result](unfused-filter.log).

## Isolation and validation

The fresh WebGL2 RGBA8 control exactly reproduces the earlier WebGL1 artwork
SHA256. Individual unmodified-shader draws were then read from RGBA32F with
blending disabled. Feeding those actual float colours to the CPU blend
reproduces every final RGBA8 pixel; feeding the diagnostic GPU UVs through the
CPU sampler/blend also reproduces the final frame. This separated interpolation,
texture filtering and blending without altering the reference image.
[Byte control](byte-control.json) · [Float captures](float-captures.json) · [Stage isolation](stage-isolation.log).
An unblended whole-scene float readback can overwrite earlier nonzero pixels
with later transparent fragments; it is not substituted for per-draw blending.

All 359 existing encoded-atlas frames remain pixel-exact, including the declared
six-plane controls. The 15 focused checks pass under each of default and opt-in
FMA builds. They cover vertex uploads, complete encoded and genuine-art frames,
row callback/error behaviour, bounds, sampler rejection, edge taps and blend
rounding.[Default core](default-core-tests.log) · [Default artwork](default-artwork-tests.log) · [Opt-in](feature-tests.log).
The current 115M-round mathematics audit is[unchanged](math-unchanged.json);
this was fingerprint/statistics verification, not a new simulation or retuning.

## Native symbol-pass verification

The finite MAC-matched Waveshare diagnostic ran the old/corrected/corrected/old
paths in one private image. Every one of the 217,156 final RGBA8 pixels matches
the original shader in both corrected passes; both old passes reproduce the
same 20 differing pixels and the frozen old full-frame SHA256. No sparse output
comparison or pixel correction is used. The sparse table supplies authentic
source texture texels; the full output framebuffer is compared byte for byte.
[Native checks](native-checks.json) · [Complete serial log](native-serial.log) · [Measurements](native-measure.log).

The corrected render took 1,242,661 and1,242,644µs; baseline took 1,222,836 and
1,223,063µs. Pixel comparison and SHA hashing were outside those times. This is
an allocation-constrained correctness probe using binary searches over sparse
flash texels, not the normal packed texture backend or complete Game workload.
It is far over the 33.3 ms frame budget and is not suitable for gameplay yet.
Both floating control/status registers, saved settings and healthy runtime
owner/audio/storage state were preserved. The panel worker stayed idle.

The diagnostic was followed by byte-exact restoration of the prior 3,735,552-byte
application envelope, including its actual tail. Both installation phases
verified all 12 protected spans and made zero selector, asset or journal writes.
Protected spans use calibrated device MD5 against retained verified snapshots;
the application envelope has a full byte readback. Fresh normal boot proofs and
healthy zero-credit Game were then verified at the saved 10% volume with
normal RNG self-tests and diagnostics off. The installed build remains v0.2.16.
[Restoration evidence](flash-restoration.json) · [Fresh normal check](restored-checks.json).

## Reproduce

```sh
cargo +stable test --locked --offline --test gpu_profile --test gpu_profile_rows --test gpu_clipping --test gpu_artwork --target-dir /tmp/wanted-art-tests
cargo +stable test --locked --offline --features gpu-profile-s3-fma --test gpu_profile --test gpu_profile_rows --test gpu_clipping --test gpu_artwork --target-dir /tmp/wanted-art-tests
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-profile/host/Cargo.toml --target-dir /tmp/wanted-art-tests --bin preflight
```

The last command runs the exact native diagnostic kernel on the host, including
the frozen prior 20-error frame and corrected zero-error frame. It needs only the
exact sparse original texels, not a substituted artwork image.

For fresh captures, install `playwright-core`, provide the original RGBA8 atlas
matching SHA256 `c4cd138999a52ea6b1ca2b4f23cb16183a5d2d7f75d7d59359f0a79d19ad26a9`,
and set `WANTED_RGBA8_ATLAS` and an existing `WANTED_CAPTURE_ROOT` directory.
`capture.cjs` produces the normal byte control; `capture_cases.cjs` produces
individual float captures; `capture_domain_w.cjs` is the explicitly modified
diagnostic. Optional `WANTED_PLAYWRIGHT_CORE` and `WANTED_CHROME` select installed
paths. Outputs reject collisions and stay under the chosen work root. These
scripts use an isolated local canvas and never contact the original game server.
The exact scripts originally run are preserved with a `recorded-` prefix.

## Limits

This is a measured software-ANGLE/SwiftShader profile, Chrome 158.0.8127.88,
four subpixel bits. It uses a declared decoded-RGBA8 input; the original runtime
can select other compressed GPU formats. The sparse fixture is a correctness
oracle, not the normal packed-asset storage or a performance implementation.
The native kernel submits no panel frame and owns no Game clock or outcomes.
Eye-plane crossings, UV rotation, other filtering/blend/pass states, full scene
ownership, moving-animation integration and sustained 30+FPS remain open.

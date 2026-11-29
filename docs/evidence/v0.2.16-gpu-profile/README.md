# Measured tile-shader precision — experimental source, normal v0.2.16 unchanged

The source renderer now has an explicit Float32 upload/vertex and four-bit
subpixel raster profile in `src/symbol_scene/gpu_profile.rs`. It is **not called
by live Game**. No SDK image, flash, panel timing or GitHub publication was made
for this change. The playable v0.2.16 image remains the previous installed build.
No probability, payout, entropy, preferences or controls changed.

## What the reference actually contains

The frozen original client created the material, compiled/linked its real
single-texture shader and filled/uploaded Float32Array buffers. Program signature
`b909e20a2bbb9901ae393f68252dc49a` and its GLES100/300 source are in
[the fixture](../../../tests/fixtures/gpu_profile/program.json). The client hash
is recorded in [provenance](provenance.json). We did not run its online game or
obtain original server outcomes. The 25-object scene comes from a **local paid
simulator snapshot with a declared round-screen camera fit**. Another 320 cases
use captured source world transforms and explicit repeat variants.

The original linked shader and exact uploaded words were replayed in isolated
Chrome/ANGLE software graphics sessions with an address-coded diagnostic atlas,
NEAREST filtering, no mipmaps, depth/stencil/culling/dithering/antialiasing off,
and source-over blending. Both WebGL1 and WebGL2 report four subpixel bits.
Their 223 individual accepted-case readbacks agree byte-for-byte. This describes
that measured graphics profile, not every GPU that can run the original game.

## Results and unresolved differences

- **345 cases / 12,420 vertex-output words** match actual transform feedback,
  including the uploaded Float32 rounding. The rotation branch is not covered.
- The **complete 217,156-pixel, 25-object encoded-atlas frame** matches the linked
  shader exactly: 138,140 covered fragments and 50,733 final opaque pixels.
- The wider comparison checks **48,425,788 pixels across 223 complete frames**.
  Coverage matches. **One texel address still differs**: case 202, pixel 290,292,
  one texel on X. The [fidelity gate remains false](controlled-final.json).
  Its regression characterization only detects changes to this known result;
  it is not an admission gate for live rendering.
- **122 clipping cases are explicitly excluded**, not cropped or discarded by
  the renderer. They require a separate measured clipping path before adoption.
- The wider test initially found 100 address differences, including 99 in a narrow
  perspective transform. Correcting viewport multiply/add rounding reduced that
  total to 1. The [before capture](controlled-before.json) and
  [arithmetic-policy experiment](controlled-policies.json) remain historical.
- A separate original-art probe uses the genuine one-level symbols atlas decoded
  to RGBA8 and LINEAR sampling. It still differs at **19 pixels, at most one
  channel level**, with matching nonzero-alpha coverage. This is not pixel-perfect
  artwork parity. The original runtime can select compressed GPU texture formats,
  so this RGBA8 transcode is an explicit input choice. [Raw results](art-comparison.log),
  [capture metadata](gpu-art1-checks.json), [probe source](art-probe) and
  [software-art image](original-art-software.png) preserve that scope.

The Rust subset rejects unsupported UV rotation, nonfinite values, invalid
intervals, clipping, quantized degeneracy and oversized viewports explicitly.
Scissors clamp safely; shared edges draw once for both windings and tested
non-square and 1024-square viewports. Sink failures propagate. It does not own
material/pass tests, filtering, tint, blending, animation timing or presentation.
Those responsibilities must remain present in the eventual complete renderer.

## Performance is not yet native performance

The [host ABBA benchmark](host-performance.log) compares only the 25-object
raster/address loop, shared uploaded vertices and Float32 UV fragment program.
It excludes artwork filtering, Game updates, audio and display transfer. It is
about 13% faster on this arm64 Mac. The F64 raster baseline differs from the
measured GPU profile at 7,630 diagnostic pixels: this is a precision-model change,
not an equivalent-output optimization of the existing renderer.

[Target code generation](target-codegen.log) succeeds for
`xtensa-esp32s3-none-elf`, using the same installed Rust toolchain. The
[probe](target-probe.rs) and [assembly](xtensa-codegen.s.gz) are retained.
Compilation proves neither native precision nor frame rate or stack peak.
A guarded device benchmark, complete clipping/pass/texture integration and
sustained full-game 30+ FPS remain required. The installed game is unchanged.

## Reproduce the captured comparisons

From the repository root, with the normal Cargo dependencies already available:

```sh
cargo +stable test --locked --offline --test gpu_profile --target-dir /tmp/wanted-profile-tests
cargo +stable run --locked --offline --release --manifest-path docs/evidence/v0.2.16-gpu-profile/host/Cargo.toml --target-dir /tmp/wanted-profile-host --bin profile-frames -- /tmp/wanted-profile-frames
python3 docs/evidence/v0.2.16-gpu-profile/verify.py --frames /tmp/wanted-profile-frames --out /tmp/wanted-profile-comparison.json
cargo +stable run --locked --offline --release --manifest-path docs/evidence/v0.2.16-gpu-profile/host/Cargo.toml --target-dir /tmp/wanted-profile-host --bin raster-bench
```

The first command runs six checks against actual captured shader output. The
second exports every admitted case; the third compares all pixels against the
lossless captured original readbacks in `controlled-oracle.tar.gz`. It reports
the remaining failed fidelity gate even when the regression characterization
matches. These commands do not contact the original server or reproduce native
performance. The separate artwork probe requires the pinned original RGBA8 atlas;
it is preserved as a work-only research kernel, not a standalone packaged build.

The [math fingerprint gate](math-unchanged.json) still accepts the existing 115M
complete-paid-round audit; this was a fingerprint/statistics verification, not a
new 115M simulation. [Source/test/capture hashes](provenance.json) preserve inputs.
The SwiftShader-derived plane setup is Apache-2.0; see
[attribution and modifications](../../../third_party/swiftshader-profile/README.md).

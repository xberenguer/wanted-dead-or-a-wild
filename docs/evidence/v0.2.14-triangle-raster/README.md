# Software raster checkpoint

Current source draws original tile geometry, actual packed art and source shader
output to RGB565. All 625 host tests across 104 executables pass; eight new tests
cover geometry, color storage and a genuine local paid-round static snapshot.
This is not a new firmware version or a complete original-game renderer.

[Implementation and limits](../../TRIANGLE_RASTER.md) · [Checks](checks.json) ·
[Independent source/reference](../../../tests/fixtures/triangle_raster/README.md) ·
[Host log](all-targets.log) · [Focused log](focused.log) · [Target log](xtensa.log) ·
[Target sizes](target-layout.json) · [Fingerprints](source-fingerprints.json) ·
[Unchanged math audit check](math-check.json).

![Host static paid snapshot through source tile raster](source-raster.png)

This is seed1 at2410ms in an actual local paid round, selected for supported
ordinary static symbols. 25 packets generate138140 covered fragments. The
existing Canvas supplies background/cabinet/HUD/round mask. The source Camera
gets a declared native round fit; this is not the full original live fitter.
Win actors are suppressed. Repeated draws are identical and leave money, RNG,
round win and visible bindings unchanged. [Capture report](capture.json).
It is not original GPU pixel evidence, an unbiased gameplay recording or native
motion/FPS validation.

The original GL driver disables depth testing for Always, so the raw enabled
write mask does not cause depth writes. The literal256-case driver replay now
records that distinction. No stencil/other-pass behavior is inferred from it.
Exact-rational72-case software reference checks389 fragments;125 outer-edge ties
are separate from floating coverage comparisons. Shared-edge tests explicitly
check single ownership for both winding/tie policies. RGB565 is a declared native
quantization policy.

ESP32-S3 no_std codegen passes with warnings denied. Vertex/Fragment each104B;
State28B, Stats12B. The two nine-vertex clip arrays total1872B. Target wrapper
entry frames are3200/3680B; these are not full stack peaks or runtime memory
admission. The f64 scalar reference path still needs device performance work.
No new SDK build, flash, physical test or GitHub push occurred. Last verified
installed normal build remains v0.2.14; public preview remains v0.2.10.

Run target reproduction from target-probe/:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-raster-target --lib -- --emit=asm
```

Stopped build caches were removed after preserving and hash-verifying focused
executables/target assembly, current14/rollback13 firmware pairs and the latest
complete host archive. Original sources, assets and reports remain.
[Cleanup report](cleanup.json).

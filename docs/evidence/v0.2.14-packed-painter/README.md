# Bound tile painter checkpoint

The production tile painter connects current source Packet geometry, actual
material mappings, matching packed art, shader equations and RGB565 storage.
Unmodified single-texture color uses an exact integer packed path. Tint,
modified alpha and two textures retain full source tile-shader RGBA behavior.
No animation clock, source-frame selection or Game mutation occurs in painting.
[Implementation](../../TILE_PAINTER.md).

Five new tests and expanded independent checks bring the host suite to630 tests
across105 executables, all passing. Checks include1,572,864 exhaustive color
comparisons, all629 images/10,064 independent native samples,75 partial-alpha
samples, original1536-case AST addresses/equations, real-art tint/two-texture
mixing and binding/error behavior. Four controlled64×64 draws retain all16,384
covered fragments, including transparent ones and actual partial-alpha samples.

[Checks](checks.json) · [Focused log](focused.log) · [Full host log](all-targets.log) ·
[Target compiler](xtensa.log) · [Target layouts/symbol references](target-layout.json) ·
[Fingerprints](source-fingerprints.json) · [Unchanged math check](math-check.json) ·
[Historical release check](release-check.json).

![Current host static paid snapshot](source-raster.png)

The source-based paid snapshot's25 packets/138,140 covered fragments match the
previous floating color path across every466×466 RGB565 word. It also matches
the prior software-raster snapshot PPM byte for byte. Repeat drawing leaves money,
RNG, round win and visible retained bindings unchanged. This is a static selected
local paid round with Canvas background/cabinet/HUD and declared round Camera fit,
not complete animated original Game execution. [Capture report](capture.json).

ESP32-S3 no_std codegen passes with warnings denied. Packed is4B, borrowed Input8B,
Color40B and Error<()>2B. Generated packed color-wrapper literals contain no
floating helper calls; normalized conversion references float conversion/division
helpers. These are generated-code observations, not measured runtime speed.
The packed-blend wrapper entry is64B; the normalized wrapper96B. The complete
painter wrapper entry is4176B. Borrowing actual material uniforms removed480B
from that wrapper entry (4656B before); no persistent arena was added. Entry
frames are not full stack peaks, memory admission or native FPS acceptance.
[Reproduction](target-probe/).

The caller still owns actual depth/stencil/discard state, draw order and other
linked shader stages. Every fragment reaches its sink; zero alpha is not silently
discarded. Full scene/material/Game coordination, Spine/linked stages, scalar
geometry performance and physical30+FPS remain open. No SDK build, flash, USB
serial access or GitHub push occurred. Source version remains14, last verified
normal installed image14 and public preview10. The release checker checks those
historical records, not current source/device behavior.

From repository root:

```sh
cargo +stable test --locked --offline --features rng-self-test --all-targets
```

From target-probe/:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-packed-painter-target --lib -- --emit=asm
```

After all builds were confirmed terminal, focused executables and target
assembly were preserved/hash-verified together with current14/rollback13 firmware
and the latest existing full host archive. Reviewed cache cleanup reclaimed
3,112,960,000B; free space afterwards8,970,240,000B. Sources, original assets,
firmware and reports remain. [Cleanup](cleanup.json).

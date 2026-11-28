# Decoded tile shader checkpoint

Original active tile vertex/fragment equations now connect actual material UV
uniforms to sample addresses and RGBA composition. This is source-only work;
no new SDK build, flash, public push or physical pixel/FPS acceptance.

[Behavior and remaining scope](../../TILE_SHADER.md) · [Checks](checks.json) ·
[Full host log](all-targets.log) · [Focused excerpt](focused-extract.log) ·
[Target compiler log](xtensa.log) · [Target layout](target-layout.json) ·
[Source fingerprints](source-fingerprints.json) · [Unchanged math check](math-check.json).

611 host tests / 101 executables pass. Five new tests cover 1,536 full original
AST cases, inclusive bounds/floor Mod, RGBA Mix, read/mismatch errors and actual
retained-scene integration. The latter exercises 22 animation definitions and
1,408 controlled updates with a controlled texture leaf, without draw-time
clock/membership changes. This does not sample original texture pixels.

The independent decoder and original JS parser agree on all 2,290 bytes, 70
variables and 12 functions. Original GLSL name generation/emission confirms the
actual matrix expression. [Fixture and exact boundary](../../../tests/fixtures/tile_shader/README.md).

All five portable comparison commands are listed there and added to host CI.
The local workflow edit does not establish a remote CI run. To reproduce the
no_std target wrapper, enter target-probe/:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-tile-shader-target --lib -- --emit=asm
```

Globals48B, Varyings72B, Program56B; wrapper entry frames160B/192B. These are not
full-stack peaks, SDK allocation, native FPS or original GPU precision evidence.
Texture filtering/LOD, packed art conversion, raster/material/scene/Game wiring
remain required. The installed/published images were not touched.

Reviewed cleanup reclaimed 2,170,880,000 bytes of stopped host/target Cargo caches
after hash-verifying the focused executable, target assembly, current/rollback
firmware pairs and latest existing complete host archive. Original references,
source and evidence remain. [Cleanup](cleanup.json).

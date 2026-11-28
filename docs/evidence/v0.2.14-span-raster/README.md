# Exact span coverage checkpoint

The bound tile painter now uses certified row intervals, retaining the reference
clipping, edge ties, fragment order and interpolation equations. Pixel indices
use32-bit integers without changing pixel centers; interpolation is exposed to
the optimizer so unused fields can be eliminated. The rectangular reference path
remains available. [Algorithm, numeric proof and limits](../../SPAN_RASTER.md).

All634 host tests across107 executables pass. Four new tests compare every
fragment field bit across72 rational fixtures and9,000 seeded perspective cases,
plus shared edges at small/maximum i32 viewports, numeric admission, bounded
search and error/sink ordering. These cases compare over100,000 fragments.
They establish software-reference equivalence, not original GPU identity.

[Checks](checks.json) · [Focused log](focused.log) · [Full host log](all-targets.log) ·
[Target compiler](xtensa.log) · [Target layout](target-layout.json) ·
[Source fingerprints](source-fingerprints.json) · [Unchanged math check](math-check.json).

![Current host static paid snapshot](source-raster.png)

The production span painter and floating rectangular reference agree across all
217,156 RGB565 words and138,140 covered fragments in the actual paid snapshot.
Its PPM and PNG also match the prior checkpoint exactly. Repeated drawing retains
money, RNG, round win and visible bindings. The frame still uses selected ordinary
static symbols, Canvas background/cabinet/HUD and the declared round Camera fit;
complete original Game/animation/fitter execution is not established.
[Capture and hash](capture.json).

The controlled host benchmark measures synthetic projective geometry and checksum
callbacks, without shader/artwork/display-transfer costs. Each row is the median
of seven interleaved pairs of200 iterations. Span/reference time ratios:

| Case | Domain-only callback | Complete metadata callback |
| --- | ---: | ---: |
| 4×4 | 0.879 | 0.883 |
| 3×76 | 0.684 | 0.820 |
| 76×76 | 0.594 | 0.800 |

Ratios below1 mean less host elapsed time in this experiment. They are not native
FPS or a prediction of complete game frame time. Checksums match in all cases.
[Measured rows](benchmark.json) · [Build and raw output](benchmark.log) ·
[Reproducible benchmark](../../../examples/raster_span_bench.rs).

ESP32-S3 no_std codegen passes with warnings denied. Target wrapper literal
references no longer contain out-of-line interpolation or i64 pixel-coordinate
conversion helpers. Entry frames: reference packet3552B, span packet3648B,
full painter3888B, down from4176B at the prior checkpoint. These are not full
stack peaks, total runtime memory, linked app size or measured device speed.
No persistent arena is added. [Reproduction](target-probe/).

Full scalar interpolation and texture addressing still need native performance
work. Complete scene/material/Game ownership, Spine/linked stages, stack/memory
admission and sustained physical30+FPS remain open. No SDK build, device access,
flash or GitHub push occurred. Source version stays14; the last verified normal
installed image remains14 and public preview10 by their historical records.

From repository root:

```sh
cargo +stable test --locked --offline --all-targets --features rng-self-test
```

From target-probe/:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-span-target --lib -- --emit=asm
```

All build handles were confirmed terminal. Focused executables, the benchmark,
frame capture binary and target assembly were preserved/hash-verified alongside
current14/rollback13 firmware pairs and the latest complete host archive. Reviewed
cleanup reclaimed2,416,640,000B of stopped caches, leaving8,929,280,000B free.
Sources, original assets, firmware and reports remain. [Cleanup](cleanup.json).

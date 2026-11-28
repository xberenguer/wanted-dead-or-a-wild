# Original atlas and material-UV checkpoint

The source renderer bridge now resolves actual current material slots through
629 atlas regions and nullable UV properties into original shader uniforms.
It remains source-only; normal v0.2.14 is still installed. No flash or push.

[Behavior and remaining integration](../../SYMBOL_UV.md) ·
[Checks](checks.json) · [Full host log](all-targets.log) ·
[Focused log](focused.log) · [Target compiler log](xtensa.log) ·
[Target layout](target-layout.json) · [Source fingerprints](source-fingerprints.json).

606 host tests across 100 executables pass. Four new tests cover 629 literal
atlas-loader records, 1,013 UV cases, independent real Surface slots/nulls and
22 real retained animation definitions over 1,408 controlled updates. The latter
feeds actual compact Scene/material state through the camera Packet sampler
and UV adapter. No animation clock or membership advances during drawing.

Eight original functions and exact downloaded bytes for 16 atlases are frozen
in the [portable fixture](../../../tests/fixtures/symbol_uv/README.md). Default
replays compare; the generation tool can additionally check the original full
client and download directories. These compare-only steps were added to the
host workflow locally; no remote CI outcome is claimed.

No_std ESP32-S3 compilation with warnings denied passes. Layout exports:
Region20B, Properties352B, Uniforms240B, Mapping616B; resolve/Packet wrapper
entry frames656B. This is not whole-call-stack or native memory admission.
Generated region records total12,580B, not a measured linked image delta.

Reproduce from repository root:

```sh
node tests/fixtures/symbol_uv/probe.cjs
python3 tools/generate_symbol_uv.py
cargo +stable test --locked --offline --test symbol_uv
```

For target codegen, enter target-probe/:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-symbol-uv-target --lib -- --emit=asm
```

Original GPU shader execution, filtering, rotation-fit sampling, raster pixels,
packed 64/96 conversion, scene/Game composition and physical FPS remain open.
The local math/RNG and installed/published images were not changed.

Reviewed cleanup reclaimed 2,908,160,000 bytes of stopped host/target caches after
hash-verifying the focused executable, target assembly, current/rollback app
and ELF pairs and the latest existing complete host archive. Original assets,
source, fixtures and evidence are retained. [Cleanup](cleanup.json).

# Bounded artwork sampler checkpoint

Subsequent [native profiling](../v0.2.14-native-sampler/README.md) found mixed
performance; bounded sampling is now experimental opt-in rather than the default.
The results below describe the original source checkpoint.

The painter now uses outward-rounded single-precision coordinate bounds, fetching
a stored native pixel only when its identity is certain. Uncertain boundaries,
nonfinite/overflow cases and unsupported decisions retain the original lookup.
Shader addressing, stored colors/alpha and fragment/pass ownership are unchanged.
[Algorithm, proof and source references](../../BOUNDED_SAMPLING.md).

All637 host tests across108 executables pass. Three new tests cover105,714 static
boundary/random coordinates,39 extreme/underflow/signed-zero pairs and200,000
seeded interval arithmetic inputs with over300,000 enclosed operation checks.
More than80,000 static decisions are certified, while over10,000 intentionally
require fallback. Expanded independent fixtures retain all629 images/10,064
samples and75 partial-alpha samples. Tint, two-texture RGBA Mix and transparent
fragment behavior continue through the existing real-art painter checks.

[Checks](checks.json) · [Focused log](focused.log) · [Full host log](all-targets.log) ·
[Target compiler](xtensa.log) · [Library assembly build](library-asm.log) ·
[Target layout/codegen](target-layout.json) · [Fingerprints](source-fingerprints.json) ·
[Unchanged math audit check](math-check.json).

![Current host static paid snapshot](source-raster.png)

The paid snapshot remains identical across all217,156 RGB565 words and138,140
covered fragments. Its PPM/PNG also match the previous checkpoint exactly.
Repeated drawing retains money, RNG, round win and visible bindings. This is a
selected ordinary static local round with existing Canvas/cabinet/HUD and declared
round fit; original GPU/full Game/animation identity is not established.
[Capture and hash](capture.json).

ESP32-S3 no_std codegen passes with warnings denied. The emitted coordinate leaf
contains4 add.s,4 sub.s and5 mul.s instruction sites, plus the UV narrowing helper
`__truncdfsf2`. It contains no double add/subtract/multiply/divide helpers. The
classifier wrapper also has separate control/coordinate calls; checking its
literals alone would not establish the coordinate arithmetic. Both wrapper and
owning-library assembly were inspected and preserved. Counts are static code
sites, not executed instruction counts or native timing.

Target sampler and optional sampler each56B; no persistent arena/decode scratch
is added. Two borrowed material samplers increase the full painter wrapper entry
from3888B to4016B. The coordinate leaf entry is32B, classifier wrapper64B. These
are not full stack peaks, linked-image size or runtime memory admission.
[Reproduction](target-probe/). To emit the actual owning library as well:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline \
  -p wanted-round --lib --release --target-dir /tmp/wanted-bounded-target -- --emit=asm
```

Run that command from target-probe/. Host reproduction from repository root:

```sh
cargo +stable test --locked --offline --all-targets --features rng-self-test
```

No SDK app build, device access, flash or GitHub push occurred. Original GPU
precision/filtering, actual hardware floating-environment checks, native speed,
complete scene/material/Game/linked stages and physical30+FPS remain open. Source
version stays14; normal installed14/public preview10 remain historical records.
The next practical gate is a checksum/timing diagnostic on the actual S3, using
the reference sampler and new path over the same real image/input cases.

All build handles ended successfully before reviewed cache removal. Focused
executables and wrapper/owning-library assembly were preserved/hash-verified
alongside current14/rollback13 firmware pairs and the latest complete host
archive. The cleanup report records2,498,560,000B reclaimed and7,086,080,000B
free afterwards. Free space fluctuated sharply during concurrent system activity;
this is a measured snapshot, not a reserved-space guarantee. Sources, original
assets, firmware and reports remain. [Cleanup](cleanup.json).

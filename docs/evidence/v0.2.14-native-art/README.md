# Real native artwork checkpoint

The source tile renderer now fetches actual packed static, regular and sticky
art through original atlas coordinates and source fragment equations. It is
source integration; framebuffer raster/native Game wiring remain unfinished.
No new SDK build, flash, GitHub push or live-device/FPS check occurred.

[Implementation and limits](../../NATIVE_ART.md) · [Checks](checks.json) ·
[Full host log](all-targets.log) · [Focused tests](focused.log) ·
[Target compiler log](xtensa.log) · [Target layout](target-layout.json) ·
[Source fingerprints](source-fingerprints.json) · [Math check](math-check.json).

All 617 host tests / 102 executables pass. Six new tests compare all 629 packed
images using 10,064 independent coordinate/pixel samples and 75 partial-alpha
samples. Actual retained animation tests cover 22 definitions / 1,408 controlled
updates through Scene, Camera Packet, material UV and real-art shader fetches.
These are not geometry-coverage, original GPU pixel or native FPS evidence.

Four distinct original DEAD2–5 static variants now have a 32,768-byte readonly
payload. Original-atlas projection matched all four existing source PNGs; the
portable stdlib packer compares the exact bytes. This does not infer server
symbol IDs or add unverified outcome behavior. The original static64 crop also
retains all alpha>=90 pixels for all 21 original symbols under the existing
projector. [Crop audit](static-crop-audit.json). It is not full alpha preservation.

The target borrowed Image is 40B, checked Frame 24B. Sample wrapper entry frames
are 112B each. Caller scratch: regular 18,432B; sticky 27,648B. These are not full
stack peaks, total runtime memory or linked-image size deltas. No persistent
scene arena is allocated by this API. Source asset projection, RGB565/palette,
binary-alpha and nearest pre-filtered lookup policies remain explicit conversions.

From repository root:

```sh
python3 tools/pack_static_extra.py
python3 tests/fixtures/native_art/reference.py
cargo +stable test --locked --offline --test native_art
```

[Independent decoder and reference scope](../../../tests/fixtures/native_art/README.md).
For target reproduction, enter target-probe/:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-native-art-target --lib -- --emit=asm
```

Reviewed cleanup reclaimed 2,211,840,000 bytes of stopped host/target Cargo caches
after preserving and hash-verifying the focused executable, target assembly,
current/rollback firmware pairs and latest existing complete host archive.
Original assets, source and reports remain. [Cleanup](cleanup.json).

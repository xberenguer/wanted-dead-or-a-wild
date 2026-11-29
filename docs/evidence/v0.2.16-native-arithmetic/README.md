# Native arithmetic measurement — exact normal v0.2.16 restored

The matching Waveshare executed a private diagnostic, then its complete original
normal v0.2.16 flash envelope was restored byte-for-byte. Fresh mapped boot proofs,
healthy retained reel ownership and the normal RNG primitive self-test passed.
Handback is **Game / Base / Ready, zero credits, autoplay off, saved volume 10%,
sound on, music off, diagnostics off**. No settings, asset bank or partition
selector was rewritten. This was an arithmetic experiment, not a gameplay update.

## What matched on the device

- Hardware `madd.s` matches `libm::fmaf` on **10,020 finite input triples**: 20
  explicit edge cases and 10,000 deterministic fixture triples. These include
  signed zeros, subnormal inputs/results, overflow, cancellation and halfway
  rounding. The tiny cancellation distinguisher returns `a8800000` in both
  implementations; a separately rounded multiply/add would give zero.
- Both vertex implementations match **all 12,420 expected words** of the original
  compiled shader's captured 345 cases: 2,070 vertices, four clip and two domain
  components each. Every word is checked; the checksum is additional evidence.
- Each of four ABBA passes reports zero mismatches/errors and checksum 368074852.
  FCR was 0 before/after; FSR was restored to its original 0. The diagnostic leaves
  the control register unchanged.
- The normal AES-256 CTR-DRBG self-test and healthy renderer ownership remained
  active; this deterministic arithmetic fixture is not gameplay randomness.

These are the original shader captures and declared round-screen transforms
from [the earlier GPU-profile work](../v0.2.16-gpu-profile/README.md), not original
server outcomes. The 122 clipped cases still participate in vertex checks; their
full raster clipping remains unimplemented in the experimental profile.

## Native timing

| Pass | Vertex path | µs for all 345 cases |
|---|---|---:|
|0|Software FMA|77,529|
|1|Hardware FMA|15,425|
|2|Hardware FMA|15,047|
|3|Software FMA|77,450|

Mean **77,489.5→15,236.0µs**, a 5.086× ratio, or 80.34% less time for this batch.
The timed scope includes uniform decoding, program construction, vertex
operations, 49,680 bytes of disjoint PSRAM output and audio polling. Word
verification is outside timing. Two samples per path are not a timing guarantee. The diagnostic runs in the
primary-core USB command handler with the render exchange idle; it does not
measure rendering while core1 transfers frames. The current app renders and
services audio on core0; core1 owns panel SPI/DMA transfers.

This measures vertex arithmetic, **not complete rasterization, original artwork
filtering, Game updates, panel transfers, optical output or full gameplay FPS**.
It does not establish 30 FPS. [Raw serial](native-serial.log),
[parsed checks/timings](native-checks.json) and [measurement log](native-measure.log)
preserve the actual observations. The private image's unused PSRAM after its
scratch allocation was 842,032 bytes; this is not a whole-game stack/peak proof.

## Source adoption and remaining work

`gpu-profile-s3-fma` is a new **opt-in core feature**, default off. The experimental
GPU-profile component uses the tested instruction on Xtensa with the`fp` target
feature; other builds retain libm. It is validated on this ESP32-S3, not every
configurable Xtensa processor. Program/triangle admission rejects a floating
control state other than the observed FCR 0; callers must retain it through a draw.
This code does not write FCR or change outcome generation.

The ordinary firmware does not enable this feature, and live Game still does not
use the complete experimental GPU profile. Default and feature-enabled host
builds each pass the six captured-output/admission checks. Target compilation
confirms 21 `madd.s` instructions in the vertex function and explicit FCR admission.
[Default tests](source-default-tests.log), [feature-on host fallback tests](source-feature-tests.log),
[target checks](target-backend-checks.json), [assembly](target-backend.s.gz).

The wider captured raster comparison still has one texel-address mismatch,
122 clipping exclusions and 19 one-channel-level original-art pixel differences.
None is hidden or resolved by this arithmetic result. Native complete-frame
precision/performance and full scene/pass/texture/lifecycle integration remain
required before adopting the renderer in gameplay. Train carriage/rails/fog and
full original win/bonus choreography remain open.

## Flash scope and restoration

Private app `0.2.16-arithmetic.1`, 2,168,912 bytes:
SHA256 `d1a983f8c2f05f866bc181faa8a3430dbf0e08789266acf7e53d13e8a6aff007`;
ELF `740d5ab1f790becfaf6e3032576280b9feb8fea6e1e000b75c4cb01db170570f`.
The unchanged same-MAC/security/app-only writer admitted the whole current span,
including actual tail bytes, and backed up the full 2,228,224-byte envelope.
Restoration matched every original byte, SHA256
`b0d1aa15829f300aba7431973fef4f57b2f5218f09faed3ccf854a0c4882f303`.

Both operations checked all 12 protected regions before/after, including the
16 MiB upper bank, full readback and two independent fresh mapped proofs. Zero
selector, asset or host-journal writes. [Restoration summary](flash-restoration.json),
[normal checks](restored-checks.json), [normal serial](restored-serial.log),
[finite driver result](run-result.json). Private full backups remain retained.
The diagnostic build had 15 warnings; compilation was not warning-free.

## Reproduce the host preflight

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-native-arithmetic/host/Cargo.toml --target-dir /tmp/wanted-arithmetic-preflight
cargo +stable test --locked --offline --features gpu-profile-s3-fma --test gpu_profile --target-dir /tmp/wanted-arithmetic-tests
```

The host substitutes software for the device instruction; it validates fixture
parsing, complete oracle comparison and accounting, not device timing or hardware
FMA semantics. [Kernel](kernel.rs), [frozen hardware-profile copy](profile.rs),
[input bytes](cases.bin), [host result](public-repro.log), [source hashes](provenance.json).
[Primary architecture/compiler references](source-evidence.json) informed the
probe; actual configured-device execution supplied the evidence above.

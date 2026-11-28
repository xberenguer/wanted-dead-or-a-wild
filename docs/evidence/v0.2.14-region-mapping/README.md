# Whole-region mapping evidence

This is source/host/Xtensa-codegen evidence, not a firmware release or device
frame-rate measurement. Normal v0.2.14 was not flashed or replaced by this work.

- [Implementation, certificate and limitations](../../REGION_MAPPING.md).
- [Final full host run](all-targets.log): 643 passing tests, 109 executables.
- [Source fingerprints](source-fingerprints.json): production/fixture inputs and
  the pre-change commit; current source contains the new implementation.
- [Host capture facts](capture.json) and [frame](source-raster.png): genuine local
  paid round, seed1/time2410ms, source camera plus declared round fit; 25 symbols,
  50 region tests, 138,140 certified fragments, zero reference fallbacks for this
  **single static snapshot**. No money/RNG/binding mutation. PPM hash remains
  `a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`.
- [Target build](target-final.log), [owning library build](target-library.log),
  [codegen report](codegen.json) and [probe](target-probe/lib.rs). Compressed
  assembly in this directory preserves both complete emitted files. The integer
  pixel claim inspects the actual Plan::sample body and its used literal refs,
  not only the exported forwarding wrapper. Its entry is32 bytes; the whole
  draw wrapper's entry is3,984. Neither is a complete linked stack-peak proof.
- [Unchanged-math check](math-check.json) verifies the previous115M-round audit's
  source fingerprints. Rendering changes did not rerun or retune game odds.

Host toolchain: cargo1.93.0. Target rustc1.97.0-nightly, commit
`8ea53bcd7257011cbf96f6398551bdc650b04334`, LLVM21.1.3, local toolchain name
`roulette-esp`. Original server math, original GPU filtering/precision, live
scene/Game/linked-stage integration, all moving animation cases, native memory/
stack admission and sustained physical30+FPS remain open. No universal native
performance claim follows from the one snapshot's admission count.

From the repository root, reproduce host checks and the static capture:

```sh
CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_TEST_DEBUG=0 \
cargo +stable test --locked --offline --all-targets --features rng-self-test \
  --target-dir /tmp/wanted-region-host
CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 \
cargo +stable run --locked --offline --example source_raster_frame \
  --target-dir /tmp/wanted-region-host -- /tmp/wanted-region-frame
```

With the recorded ESP Rust toolchain installed, reproduce codegen:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline \
  --manifest-path docs/evidence/v0.2.14-region-mapping/target-probe/Cargo.toml \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core --release \
  --target-dir /tmp/wanted-region-target --lib -- --emit=asm
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline \
  --manifest-path docs/evidence/v0.2.14-region-mapping/target-probe/Cargo.toml \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core --release \
  --target-dir /tmp/wanted-region-target -p wanted-round --lib -- --emit=asm
python3 tools/check_region_codegen.py \
  /tmp/wanted-region-target/xtensa-esp32s3-none-elf/release/deps/wanted_region_paint_check-*.s \
  /tmp/wanted-region-target/xtensa-esp32s3-none-elf/release/deps/wanted_round-*.s \
  --output /tmp/wanted-region-codegen.json
```

Use a fresh target directory so each wildcard resolves to one assembly file.
Path/toolchain changes can alter symbol names and assembly hashes. The checker
reports the current files and rejects floating helpers/opcodes or unknown callees
in the actual pixel body; it does not validate GPU parity or measure native FPS.

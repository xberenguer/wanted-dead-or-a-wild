# Actual v0.2.7 integration review

**PASS within the read-only source/artifact scope; no blocker found.** Reviewed `development/v0.2.7` over base `cabafd721f8c5496237d00500ea8f369492ff255`. All **57** runtime/config source hashes in `work/compact-build/build.json` match the current files. `REPORT.json` pins every hash and the build record hash.

## Size and identity

Independently hashed `work/compact-development-v0.2.7.bin`: **1,110,944 bytes**, leaving **3,168 bytes** in the unchanged 1,114,112-byte slot. SHA-256: `400c3ac84e602a09d6f504ff37b047d5ec56abfa964530ada1a73a1b3b0dc47c`. This is the actual root build, distinct from the child's version-0.2.6 trial. Native profile, linker, 128 KiB main-stack floor, and partition layout are unchanged by these integration edits.

## Attributes and resident implementation

Both crate roots have the Xtensa-only `optimize_attribute` feature gate. The target-only size/cold/noinline attributes are limited to `save::decode`, `App::new`, `App::fresh_boot`, `Game::new`, and the native `original_frame_crc`, `try_open_resident`, `open_resident`. Only `save::crc` and `asset_bank::crc_update` gain plain noinline. No tick/RNG/draw/blend/audio hot loop is size-optimized by this change.

The actual native `firmware/src/win_assets.rs` is byte-identical to the frozen fitting resident source: `85c96e10de97176b3dec87e2a61800e492ec378205928d1492078b4338373e53`. Slot 0 and the other 24 typed slots have unique ownership; the scratch decode key is cleared before warmup; no partially ready bank escapes an error. Resident failure returns `None`, preserving the existing native static-face fallback.

## Arena ownership

The actual main expands the FX allocation and computes the following background offset from that expanded size. Extent assertions remain. The arithmetic matches the checked stage-1 budget:

| Region | Start | End, exclusive |
| --- | ---: | ---: |
| Compact base + buy UI + Duel plate | 0 | 3,952,174 |
| Two FramePool slots | 3,952,192 | 4,820,816 |
| VS arena | 4,820,864 | 6,494,704 |
| Resident FX arena | 6,494,720 | 6,985,020 |
| Active original RGB565 background | 6,985,024 | 7,419,336 |

There is no framebuffer/VS/base/UI/background overlap. The FX arena is **490,300 bytes**; PSRAM spare is **969,272 bytes** in 8 MiB. Target `DeviceEffects` value metadata grows by **388 bytes**, separately from that PSRAM payload.

## Startup audio and clocks

`App::fresh_boot` reads validated preferences; the volume cap is applied before explicit `AudioSettings` initializes `Speaker::with_assets`. The resident warmup follows that initialization and polls only `sound.pump()`. It does not mutate game/source clocks. Game `since`, Duel `clock_ms`, and the effect wall-time origin are initialized after resident/background/font loading, so startup I/O is excluded from authored playback time.

The warmup's 2,477 poll opportunities do not prove a bound on native pauses inside existing unpolled open/decode/populate operations. Quiet gain and callback placement are source-verified; actual startup audio/underruns remain device acceptance work.

## Periodic diagnostics and tests

The new periodic fields are correctly wired: `fx_resident` reads `resident_ready()` (false for absent FX), and `fx_resident_lookups` reads the saturating cache preparation counter (zero for absent FX). Existing fields remain in order, including cumulative `fx_decodes`, which should remain 25 after a successful resident warmup. A lookup is not a unique frame or an FPS sample. Green line rows still stream.

Read-only inspection of the added cross-route test confirms 12 complete-frame comparisons between compact+resident and legacy+streaming paths, model serialization unchanged by drawing, one effect-clock advance between draws, and unchanged resident sticky read/decode counts. Its constructed mixed/pending state is explicitly labeled diagnostic. Root reports the eight portable resident cases passed and owns the running complete host/standalone checks; this reviewer did not duplicate any build or test command.

This review establishes no flash/boot acceptance, native performance gain, 30 FPS result, or optical/fidelity equivalence.

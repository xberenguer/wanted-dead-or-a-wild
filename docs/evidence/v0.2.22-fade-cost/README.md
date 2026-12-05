# v0.2.22 — exact scene fades with less CPU work

Local development, not published or installed. Production source `bf707dddb3d5820e4ffc3fdf99f1570992129fc3`. No device was opened or flashed. The current public release remains v0.2.20; the next regular upload is v0.2.30.

Normal ESP32-S3 app5,087,600bytes, SHA256 `c467ff3a28ddc73da2f681314975716e709ef85e6b846fbd211f6923b3808003`; matching ELF `e6ba6c46902a63cd86247948bbb8ed6778dd0cef452143aef87911ee36882cdd`. OTA0 capacity5,701,632bytes leaves614,032bytes. [Compiler receipt](../../../release/wanted-waveshare-v0.2.22.build.json). `.data` and `.bss` remain9,588 and189,644bytes respectively; the lookup table is transient stack data. Compiled section accounting is separate from actual stack acceptance.

## Change

The live RGB565 dim pass now builds128 channel lookup entries, preserving the prior integer truncation exactly. Scene dim and the final round-panel mask share one traversal. HUD and free-spin rectangles keep their previous protection, and poll callbacks keep their exact cadence. Partial result redraws use the same channel table. There is no allocation, new framebuffer, persistent cache, outcome/RNG change, audio setting change or source-clock change.

This optimizes the existing port color conversion. It does not establish original browser/GPU filtering, color-space or engine-clock identity.

## Pixel and behavior verification

The full bounded offline/locked Rust suite passes708 tests across124 executables. Three new tests compare every RGB565 color at every reachable transition coefficient, span fast paths and complete pseudo-random frames across all four modes, transition boundaries and clock wrap. They also compare the preserved HUD/mask, exact poll counts, menu bypass and unchanged save ledger against literal v0.2.21 arithmetic.

A separate executable links the complete current and frozen v0.2.21 production implementations. All48 complete comparison frames match pixel for pixel. It excludes the version label, which is intentionally updated. Existing independent original/Pillow result fixtures pass as part of the current suite. The prior21 standalone, source-tool and release-verifier runs remain historical; they are not represented as new22 runs.

## Host measurements

[Raw log](host-timing.log) · [Totals and toolchain](host-timing.json) · [Harness](benchmark.rs) · [Manifest template](benchmark.Cargo.toml).

| Timed work | v21 mean | v22 mean | CPU reduction |
| --- | ---: | ---: | ---: |
| Scene dim and circle mask |388.07us |124.58us |67.90% |
| Complete result-exit frame |616.97us |359.57us |41.72% |
| Complete pre-result actor-fade frame |1,816.99us |1,562.23us |14.02% |
| Complete Base-restoration frame |654.36us |399.35us |38.97% |

Number updates show no material improvement: their aggregate was3.31% slower, with a large outlier in the last current batch. All samples are retained. Do not call that path faster.

These measurements are CPU time on this Mac, not device FPS. The benchmark alternates execution order over eight batches, black-boxes inputs/output, resets colorful kernel input outside timing and redraws actual artwork for complete frames. It uses actual App/Canvas code; external native VS/sticky ownership, panel transfers and speaker throughput are outside the measurement. Instant overhead is included in both sides. The separate continuous gameplay recording covers those host actor adapters, not physical hardware.

To reproduce: extract src/, Cargo.toml, Cargo.lock and build.rs from frozen commit a51152e47cb2ea92b57d193a58043ed95d17fba2 into a separate baseline directory. Link its unchanged assets/, native/ and third_party/ read-only to this checkout. Copy the harness as main.rs and its manifest template to a private benchmark directory; change the two dependency paths to the actual current and baseline directories. Use cargo +stable run --release --offline with its own target directory. Do not export through fixture symlinks. Raw measurements, not rounded table values, are authoritative.

## Continuous gameplay comparison

A new continuous4.2second silent host capture starts from actual credit entry/full-cost buy and hold-start infinite auto, renders every warmup frame and records the final natural two-VS Duel result and return to a paid Base spin. All126 encoded frames/GIF bytes match the previous21 recording exactly, SHA256 `6aa3f9cc0c8236be6b4c7b9e22717b4ff91c7bf69e77ac8aa67ab03feab64819`. This is not reused21 footage: source/version/native-reference bindings and current capture command are saved in [recording provenance](host-recording.json). No forced result/grid or stitched outcome is used.30FPS is the host capture clock, not panel performance.

The complete124-executable archive is verified, SHA256 `f670a772726f1131618d2f977fdf05e8a8f97949c65d056cb1edc0249a734bfe`. Current22, prior21, public20, installed18 and rollback17 app/ELF/receipts were hash-checked before clearing the four stopped Cargo caches and replacing the superseded21 host-only archive. Original assets, source, fixtures, reports, firmware pairs, backups and journals remain preserved.

## Remaining acceptance

Native stack/PSRAM/ROM accounting, complete motion/audio and sustained30FPS require the identified Waveshare. Original ordinary-win lines/countups, full feature cinematics/scenery/audio, native source clock and complete live source scene integration remain unfinished. Keep the broad goal active.

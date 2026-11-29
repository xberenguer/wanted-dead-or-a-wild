# Renderer performance

## Current v0.2.17 checkpoint

[Native three-feature continuation](evidence/v0.2.17-checkpoint/bonus-checks.json) records current same-mode partial-transfer counters and zero reported ownership/audio faults. Full-frame transitions, sustained minimum FPS and optical tearing are outside those counters. The original-source GPU profile remains outside live Game and above the 30 FPS budget in scoped fixed-scene tests. [Current record](../release/current.json) · [Resume work](HANDOFF.md).

## Historical v0.2.9 measurements

The historically installed v0.2.9 extended paid-spin run measured 35.56 FPS for steady partial
panel transfers and 27.582 FPS for its 126-interval VS subset. The worst partial
interval was 77.649 ms. Full-frame transfers, scene entry and optical tearing are
outside these counters. [Native evidence](evidence/v0.2.9-native/playback-vs-checks.json)

Fifteen queried Duel states reported a median numeric pass of 6,168 µs
(maximum 21,195 µs), body pass 6,047 µs and complete producer render 33,896 µs.
These are sampled per-frame durations, not a complete trace or independent
additive CPU profile.

## Rejected sampler experiments

Two local experiments retained the existing float UV progression and original
glyphs. The first interpolated alpha before RGB to reject transparent samples
earlier. The second also factored integer bilinear interpolation without
intermediate rounding. Both passed the pixel checks; neither was adopted.

| Host sampler | Median warm pass | Relative time |
| --- | ---: | ---: |
| Existing |159,602.5µs|1.0000|
| Alpha first |161,866µs|1.0142|
| Factored interpolation and alpha first |210,318µs|1.3178|

Each pass drew all 10 original clips at 164 samples with two multiplier pairs:
3,280 numeric draws and9,406,394 blended pixels. Six interleaved process trials
per variant provided 18 warm samples each; the first pass of each process was
excluded from medians. All output checksums and blended-pixel counts matched.
Both candidates also passed 100,000 sampler comparisons, the 1,390-case frozen
compositor, 360 coverage cases, alignment and translated-placement checks.

This is an arm64 Mac CPU benchmark, not an ESP32 speed measurement. The
production sampler was restored byte-for-byte; this experiment built or
flashed no firmware. The native VS performance gap remains open.
[Raw timings, candidate patches and test logs](evidence/v0.2.10-performance/comparison.json)

## Legacy trajectory work

The next development change moves legacy trajectory sampling into the fallback
rolling-column loop. Previously every canvas draw calculated all five samples,
even when retained backings owned the reels, outside Spin, or for stopped
columns. Moving visible fallback columns still receive exactly the same
elapsed time and column inputs. This changes no gameplay or animation clock.
Native performance benefit is not measured; that historical v0.2.9 image was left installed at that stage.

All 18 targeted motion/render/firmware-owner/compositor tests pass. Sixty full
host diagnostic frames, spanning six modes/cases and ten timestamps each,
match the retained pre-change library byte-for-byte. These are forced host
comparisons, not device recordings or proof of original GPU equivalence.
[Checks](evidence/v0.2.10-performance/legacy-travel-checks.json) ·
[Before/after frame hashes](evidence/v0.2.10-performance/legacy-travel-equivalence.json)

## Reproduce the current host workload

From the repository root, using an inactive build directory:

```sh
cargo +stable build --release --lib --locked --offline
rustc +stable --edition=2024 -C opt-level=3 -C lto tools/numeric_bench.rs --extern wanted_round=target/release/libwanted_round.rlib -L dependency=target/release/deps -o /tmp/wanted-numeric-bench
/tmp/wanted-numeric-bench "$PWD"
```

The tool prints four passes with elapsed time, blended count and framebuffer
checksum. Keep host measurements separate from device panel cadence. Candidate
patches in the evidence directory describe discarded experiments, not pending
production changes.

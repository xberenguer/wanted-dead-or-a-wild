# Source-page gather experiment

Grouping the four bilinear taps by source page did not produce a useful native
speed improvement in this workload. The candidate APIs remain diagnostic; the
production sampler is unchanged. All six complete 466² RGBA8 frames match the
original shader, and a separate native check matches **21,715,600 preblend
Float32 words** with zero differences. This remains an experimental symbol pass
outside live Game, with no panel or gameplay FPS claim.
[Measurements](measurements.json) · [Native checks](native-checks.json) · [Serial log](native-serial.log).

| Path | Native render times, ms | Mean, ms |
|---|---|---|
| Original four-callback sampler | 448.530 / 448.797 | 448.66 |
| Grouped source pages | 470.457 / 470.438 | 470.45 |
| Grouped pages with last-page cache | 446.146 / 446.091 | 446.12 |

The order is 0/1/2/2/1/0. Grouping alone is about 4.86% slower; adding a last-page
cache uses about 0.57% less time than the original sampler. Two observations per
path do not establish a reliable benefit across scenes. The extra API and state
are not adopted. The preceding [blend optimization](../v0.2.16-artwork-composition/README.md)
remains the latest adopted change. Each experiment keeps its own same-image
baseline; absolute timings from different images are not combined.

All paths execute 138,140 fragments, shade 50,733 of them and process 50 triangles.
They have 202,932 **logical taps**, not necessarily that many page-directory
lookups, and 671 audio polls. The original normalized Float32 math is retained.
Same-page taps share a checked borrowed source slice; boundaries use the original
four-fetch order. Missing pages and invalid inputs still fail explicitly.
Host properties cover 2,012,664 comparisons, source lifetimes, page boundaries,
cache revisits and invalid inputs. [Properties](recorded-properties.log).

A host trace counts 202,932 scalar page-directory lookups, 67,926 grouped lookups
and 38,005 cached lookups. Those reductions did not translate into a useful
measured CPU gain. They must not be presented as a speedup.
[Trace](recorded-cache-trace.log).

Rendering is timed by outer microsecond and cycle counters; their relationship
matches 240 MHz. Pixel comparison and hashing run afterward. No pixel-loop timer
instrumentation is included in the six measured passes. The panel is idle and
no Game/outcome calls occur. Every full frame has SHA256
`3699edb849d5333dd38968f7d752c32c226f8bcf93c6b9806d4646628d86795c`.

## Separate native float check

The device also decodes the unchanged lossless original Float32 captures,
comparing all 25 complete per-object frames, including cleared pixels. All
21,715,600 words match the grouped path, with no cached-path differences or
renderer errors. This diagnostic uses a 7,456-byte Float32 row and reconstructs
row-scissored primitives repeatedly. Its elapsed time is **not a performance
result or the proposed row-output renderer**. Host independently decoded-capture
checks also pass. [Host floats](recorded-float-scene.log) · [Native floats](native-checks.json).

The original float and RGBA8 oracles are unchanged. Lossless streaming replaces
the raw final-byte fixture in the diagnostic image to accommodate the float
oracle. Malformed/truncated streams are checked on the host. FCR remains zero;
the saved FSR is restored. This is bounded profile evidence, not proof of every
original texture format, shader, animation or complete scene.

## Device handback

The finite runner restored the complete **4,980,736-byte** before envelope,
including its real tail, with literal full-byte readback. Each install/restore
phase verifies twelve protected spans using calibrated native MD5 against
retained snapshots; zero selectors, assets or journals were written. Fresh
mapped-ELF nonce proofs pass. Normal v0.2.16 is restored at zero-credit reels,
autoplay off, saved 10% volume, sound on and music off, with healthy owner/RNG,
audio and storage checks. These are runtime/readback checks, not physical optical
or frame-rate acceptance. No normal version bump or publication occurs.
[Restoration](flash-restoration.json) · [Normal checks](restored-checks.json).

Next work targets row-owned RGBA8 composition and final RGB565 output while
preserving original per-pixel ordering. Full Game integration, source animation
timing, runtime asset ownership, UV rotation, eye-plane crossings, other texture
formats and sustained 30+ FPS remain unfinished.

## Reproduce the host output checks

From the repository root, run each named binary:

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-gather/host/Cargo.toml --bin properties --target-dir /tmp/wanted-gather
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-gather/host/Cargo.toml --bin float-scene --target-dir /tmp/wanted-gather
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-gather/host/Cargo.toml --bin scene --target-dir /tmp/wanted-gather
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-gather/host/Cargo.toml --bin cache-trace --target-dir /tmp/wanted-gather
```

The frozen native core and candidates are retained with portable include paths.
Host timings are not device timings. Exact native sources/scripts are preserved
separately under recorded names. [Provenance](provenance.json) · [Build receipt](diagnostic-receipt.json).

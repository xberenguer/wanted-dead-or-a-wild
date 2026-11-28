# Native rendering stage profile

The profile confirms substantial cost in multiple stages of the experimental
source renderer. The normal playable v0.2.14 image was restored exactly and
freshly verified after this diagnostic, with saved volume 10% and no native errors.

| Staged-loop component | Mean µs | Fraction of staged total |
| --- | ---: | ---: |
| Mapping certificates | 111,712.5 | 27.24% |
| Coverage rows | 89,056.0 | 21.72% |
| Pixel lookup/blending and its audio servicing | 147,646.0 | 36.01% |
| Other: clear, bindings, geometry, extra polls/clocks | 61,630.5 | 15.03% |
| Total staged loop | 410,045.0 | 100% |

The same binary's direct batch mean was 362,078 µs. The staged loop was **13.25%
slower**, so its 128-row cache is diagnostic only. Its fractions describe that
instrumented loop, not an exact decomposition of the direct production API.
The earlier direct trial's 346.1 ms result remains historical; code layout and the
additional diagnostic can change timings. No path here meets the 33.3 ms budget,
and none of these numbers is complete gameplay FPS.

ABBA actual times: direct 362095, staged 410100, staged 409990, direct 362061 µs.
Both staged passes separately checked time accounting. 64 back-to-back clock
samples observed 0..6 µs; no clock-cost correction was applied. The staged loop
adds timestamp reads, extra audio polls and a 1,536-byte stack row cache. Its
selected-case capacity 128 rejects overflow rather than truncating; actual max 75.
That diagnostic capacity is not a production renderer limit or stack-peak proof.

[Native checks](native-checks.json), [serial](native-serial.log),
[measure log](native-measure.log), [kernel](kernel.rs), [source provenance](provenance.json),
[build receipt](diagnostic-receipt.json) and [build log](firmware-build.log) preserve
the measurement. Private version 0.2.14-stage-profile, app 2,143,280 bytes:
SHA-256 `3122568f01a8647f4005a2b9db40a0eb450db16dfc29eb012ecf4a4e87b0fb13`,
ELF `cf5570ede98429d1d6f56e0c306664cc2d3694c33d70f880d3c5a8283ed05cf5`.

Every pass matched **all 217,156 expected pixels**, with 138,140 fragments,
50 triangles/plans, all fragments certified and no fallback/errors. Same selected
local paid-round static snapshot, real native SRAM artwork, isolated PSRAM
framebuffer and declared camera/round fit as the [previous trial](../v0.2.14-native-regions/README.md).
HUD, full-game updates, all-animation coverage, panel transfer, original GPU
sampling/precision identity and optical acceptance are excluded. The reference
bank and simulator odds/RNG were not modified by the diagnostic.

[Restoration](flash-restoration.json) records all 12 protected-region checks
before/after both operations, with zero selector, asset or host-journal writes.
The exact 2,162,688-byte before-envelope was restored, including its original
tail, SHA-256 `8b212d9b770d35aed13f14b28ef4f19961643034a1f52044934384d1a682b43a`.
[Fresh normal checks](restored-checks.json), [serial](restored-serial.log) and
[finite driver result](run-result.json) prove normal 14, healthy owner/RNG KAT,
diagnostics off, startup money 0/autoplay 0 and unchanged 10%/sound-on/music-off.
Raw backups/journals remain private.

Reproduce the kernel's **host correctness checks**, with a simulated clock:

```sh
cargo +stable run --locked --offline \
  --manifest-path docs/evidence/v0.2.14-native-stages/host/Cargo.toml \
  --target-dir /tmp/wanted-stage-host
```

The host verifies both direct and staged pixel output, complete counts, row
capacity and accounting. It does not reproduce native timings. Runtime source
for this device experiment is the pre-optimization source frozen at ad24cd4.
The [comparison optimization](../../FLOAT_PREDICATES.md) was implemented after
this profile; it is absent from both this diagnostic and the restored image.

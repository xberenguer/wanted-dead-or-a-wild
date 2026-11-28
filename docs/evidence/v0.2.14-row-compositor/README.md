# Native bulk-row color compositor

The actual device drew the same selected symbol scene in **260.6 ms** with bulk
rows, versus **339.2 ms** for the generic per-pixel callback path in the same
binary. Bulk rows took **23.18% less time** (1.302× the speed). Every pixel matched
on all four ABBA passes. This still exceeds the 33.3 ms budget; the source renderer
has not been adopted into the playable Game loop.

| Pass | Path | Elapsed µs | Pixel mismatches |
| --- | --- | ---: | ---: |
| 0 | Generic per-pixel | 339,097 | 0 |
| 1 | Bulk row | 260,605 | 0 |
| 2 | Bulk row | 260,601 | 0 |
| 3 | Generic per-pixel | 339,396 | 0 |

[Native measurements](native-checks.json), [serial](native-serial.log),
[summary](timing-summary.json), [kernel](kernel.rs) and [implementation/eligibility](../../ROW_COMPOSITOR.md)
record the test. The new exact comparison predicates are compiled into BOTH
paths. Earlier 346/362 ms measurements used other binaries and do not isolate the
predicates' effect. The row improvement above compares the two paths in this
one image. No per-stage breakdown of the new bulk path was measured.

The case uses the same frozen local paid-round 25-Packet/Camera/material/scissor
inputs, 17-image native SRAM sprite span and separate 434,312-byte PSRAM target
as [the earlier trial](../v0.2.14-native-regions/README.md). Each pass verifies
all 217,156 expected pixels after timing, not only a checksum. Both paths report
138,140 covered fragments, 50 triangles/plans, 138,140 certified fragments and no
fallback/errors. Source artwork identity, money/autoplay and preferences are
checked; the kernel has no Game/RNG action or actor clock. Audio servicing and
clear/bindings/geometry/color drawing are timed. Audio servicing follows each
API's own cadence (row-boundary versus per-pixel checkpoints); HUD/full-game updates/panel
transfer, all moving animations, optical quality and original GPU precision are
excluded. This is a static CPU comparison, not a gameplay FPS result.

Private diagnostic 0.2.14-row-profile, 2,135,376 bytes, source/binary bound by
[receipt](diagnostic-receipt.json), [source hashes](diagnostic-source-hashes.json),
[build log](diagnostic-build.log) and [source/test fingerprints](source-fingerprints.json).
App SHA-256 `58ffd5a890007271307ad3e18c0bbefe87830cc0868b738616284dc81ad3ad78`;
ELF `1d2ca513c93b9a533dcfea883c0aee5c566668871030d864a2c7c544ed9a00a3`.
The build includes the ordinary RNG self-test and explicit diagnostics.

[All 647 host tests](all-targets.log) pass, including all 629 native images,
partial-alpha/key semantics, transformed/repeated/scissored fallback cases,
invalid ranges, pass ownership, rational/seeded coverage and the exhaustive
alpha-channel blend checks. The historical full paid snapshot is unchanged:
PPM SHA-256 `a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`.
[Linked Image::blend_row disassembly](native-row-disassembly.txt) and
[resolved call inspection](native-row-codegen.json) show integer pixel work;
the three indirect error calls resolve to slice_index_fail. Its 48-byte entry
is not a complete stack-peak measurement.

Host-kernel checks reproduce from repository root (simulated clock, not timings):

```sh
cargo +stable run --locked --offline \
  --manifest-path docs/evidence/v0.2.14-row-compositor/host/Cargo.toml \
  --target-dir /tmp/wanted-row-host
```

The dataset binaries are referenced from the previous evidence directory to
avoid duplication. The frozen inputs, renderer source and declared round fit
remain explicit. Probability/math/entropy parameters are unchanged. Sustained
30+FPS, full scene/linked-stage/Game integration and moving/optical acceptance
remain open.

[Exact restoration](flash-restoration.json), [fresh normal checks](restored-checks.json),
[serial](restored-serial.log) and [driver result](run-result.json) confirm normal
v0.2.14, healthy RNG/owner, diagnostics off and unchanged 10%/sound-on/music-off.
The exact 2,162,688-byte old envelope, including actual tail bytes, was restored;
SHA-256 `8b212d9b770d35aed13f14b28ef4f19961643034a1f52044934384d1a682b43a`.
All 12 protected spans passed before/after both operations. No selector, asset or
host-journal writes occurred. Raw backups/journals remain private.

[Summary checks](checks.json) retain the unmet frame-budget/integration/stack gates.
[Cleanup](cleanup.json) removed only stopped trial Cargo caches after required
firmware/rollback and focused test/native artifacts were hash-verified.

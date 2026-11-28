# Native neighbor-verified edge search

The device drew the selected static symbol scene in **235.4 ms**
with verified proposals versus **266.0 ms** with the original
binary search in the same diagnostic image: **11.52% less time**
(1.130× speed). Every output pixel matched on all four ABBA
passes. This still exceeds the 33.3 ms drawing budget and is not gameplay FPS.

| Pass | Row search | Elapsed µs | Pixel mismatches |
| --- | --- | ---: | ---: |
| 0 | Original search | 266,027 | 0 |
| 1 | Verified proposal | 235,260 | 0 |
| 2 | Verified proposal | 235,484 | 0 |
| 3 | Original search | 265,992 | 0 |

[Measurements](native-checks.json), [serial](native-serial.log),
[summary](timing-summary.json), [kernel](kernel.rs), and
[algorithm/proof/fallback](../../VERIFIED_EDGE_SEARCH.md) record the result.
F32 estimates never decide coverage: adjacent original predicates must prove a
cut; uncertain estimates retain the original search. Shader interpolation,
source positions, edge ties, draw order and artwork remain unchanged.

Both paths use the identical bulk compositor, clear, bindings, audio servicing,
prepared geometry and f32 hint setup. The private baseline ignores the hints
and retains the original endpoint/binary-search row algorithm. Only the hinted
path uses proposals and their original-predicate verification. The private
[QA adapter](qa-adapter.patch) adds a separately callable original-search path;
it is not a production or public gameplay API. The previous 260.6 ms row result
came from another binary and must not replace this same-image 266.0 ms baseline.

The frozen [inputs](../v0.2.14-native-regions/cases.rs) are a local paid-round
seed 1 snapshot at 2410 ms, with 25 actual source Packets/Camera/material/scissor
bindings plus a declared round fit. The 17-image sprite span is 139,264 bytes in
native INTERNAL SRAM, not PSRAM. Drawing uses a separate 434,312-byte PSRAM
frame allocated after all normal arenas; the panel queue is drained. Each pass
checks all 217,156 golden pixels after timing, with checksum 1612992183,
138,140 fragments, 50 triangles/plans, all fragments certified, no fallback and
no native errors/underruns. Both paths have identical polling checkpoints.
The kernel performs no Game/RNG action or actor-clock update. Timings include
clear/bindings/geometry/composition/audio servicing; full Game/HUD updates,
panel transfer, moving-animation acceptance and optical checks are excluded.
This explicit native RGB565/coverage policy is not original GPU precision parity.

Diagnostic version **0.2.14-edge-profile**, 2,136,592 bytes.
App SHA-256 `7dc29efad571eb3c9b5a568da6baa02a78dcf2c93b317bc46b0d75ab796f8c34`;
ELF SHA-256 `f1157fd96c8a4910d4a7b91f975b0e9e067531ae6ab44233479714ad9c744ed8`.
[Receipt](diagnostic-receipt.json), [build log](diagnostic-build.log),
[frozen source hashes](diagnostic-source-hashes.json) and
[source/test binding](source-checks.json) retain provenance. The image contains
normal RNG self-tests and explicit diagnostics; it is not a published release.

All **649 tests across 110 executables** passed, with no ignored/failing tests:
[full log](all-targets.log), [focused](focused.log), [edge units](units.log).
They include 30,000 extreme/cancellation edge cases, arbitrary bad proposals,
i32-limit neighbors, 9,000 perspective/clip cases, all 629 real images, and
independent geometry/shader/art goldens. The full historical paid snapshot
remains SHA-256 `a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`.
The 115-million-round [math fingerprint gate](math-check.json) remains passed.

Reproduce BOTH paths on the host from the captured source revision:

```sh
python3 docs/evidence/v0.2.14-verified-edges/prepare-host.py \
  --output ../../work/edge-repro
cargo +stable run --locked --offline \
  --manifest-path ../../work/edge-repro/host/Cargo.toml \
  --target-dir ../../work/edge-repro/host-build
```

The preparer requires a fresh destination within this workspace's work/, checks
source/adapter hashes, copies sources and applies only the frozen QA overlay.
Shared assets are read-only. It neither builds firmware nor accesses a device.
[Executed reproduction](public-repro.log) uses a simulated clock, not native
performance. Frozen binaries are referenced from the earlier evidence rather
than duplicated. Later source revisions must use the captured revision to pass
its source hashes.

Normal **v0.2.14 is exactly restored** with saved volume 10%, diagnostics off,
healthy owner/RNG and fresh unfunded startup. [Driver](run-result.json),
[restoration](flash-restoration.json), [fresh checks](restored-checks.json), and
[serial](restored-serial.log) prove the result. The actual 2,162,688-byte prior
app envelope, including its saved tail, is byte-identical after restoration:
SHA-256 `8b212d9b770d35aed13f14b28ef4f19961643034a1f52044934384d1a682b43a`.
All 12 protected spans passed before/after both operations; no selector, asset or
host-journal writes occurred. Raw recovery data remains private. Quiet test
amplifier control did not modify saved preferences.

[Checks](checks.json) explicitly leave complete live source scene/Game/linked-stage
integration, all moving animations, stack/memory admission, physical optical
acceptance and sustained 30+ FPS open. This source change is not adopted into the
normal playable Game loop. Safe cache cleanup follows preserved current/rollback
firmware and focused native/test artifacts; see [cleanup](cleanup.json).

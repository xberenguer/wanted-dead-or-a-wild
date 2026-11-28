# Rejected certificate-identity experiment

**Not adopted.** The proposed exact-identity shortcuts drew the selected static
scene in **233.1 ms versus 229.2 ms**, **1.74% slower** than the previous
certificate arithmetic in the same native image. Every pixel matched, but this
workload showed no speed benefit. Production mapping source is restored
unchanged to `bc2ddb7`. Other animation workloads were not timed, so this does
not establish a universal performance result. The proposal remains available
for inspection rather than being shipped as an optimization.

| Pass | Certificate arithmetic | Elapsed µs | Pixel mismatches |
| --- | --- | ---: | ---: |
| 0 | Previous certificate | 229,187 | 0 |
| 1 | Proposed identities | 232,991 | 0 |
| 2 | Proposed identities | 233,298 | 0 |
| 3 | Previous certificate | 229,115 | 0 |

[Native measurements](native-checks.json), [serial](native-serial.log),
[timing summary](timing-summary.json), [kernel](kernel.rs),
[proposed implementation](proposed-mapping.rs), and
[identity/enclosure reasoning](../../INTERVAL_IDENTITIES.md) retain the finding.
Both paths use identical bulk color composition, verified edge search, geometry,
bindings, clear and audio servicing. The private baseline module is byte-identical
to `src/symbol_scene/raster/mapping.rs` at `bc2ddb7`; the proposed module contains
the new identity shortcuts. The [QA adapter](qa-adapter.patch) adds that baseline
module and a second painter only in the test image. They are not production APIs.
Do not compare other binaries' historical 235.4/260.6 ms timings as if they were
this experiment's same-image baseline.

The source/dataset scope is the same frozen [25-Packet local paid snapshot](../v0.2.14-native-regions/cases.rs),
seed 1 at 2410 ms, with actual source Camera/material/scissor bindings plus a
declared round fit. The 17-image 139,264-byte native sprite span is INTERNAL SRAM;
a separate 434,312-byte target is PSRAM after normal arenas, with the panel queue
drained. Every pass checks all 217,156 golden pixels after timing. All passes
report 138,140 fragments, 50 triangles/plans, all fragments certified, 0 fallback,
0 errors/mismatches and checksum 1612992183. Poll checkpoints are identical and
native errors/underruns remain zero. No Game/RNG action or actor clock executes.
Timings include clear/bindings/geometry/color/audio servicing, excluding HUD,
full Game updates, panel transfer, moving-animation and physical optical checks.
This native coverage/RGB565 policy is not original GPU precision/filter identity.

Private diagnostic **0.2.14-identity-profile.2**, 2,137,152 bytes.
App SHA-256 `40a1728d642b23bf8c970746e61f90fc89d786ea7a3620fe30e852c399f062c2`;
ELF SHA-256 `aee886ca6158f9e253e9e8d9f43a84fe505c3835337967fead31dc603e591d6e`. [Receipt](diagnostic-receipt.json),
[build log](diagnostic-build.log), [frozen source](diagnostic-source-hashes.json),
and [source/test binding](source-checks.json) distinguish the proposal from the
unchanged production source. The first compiled comparison exceeded the current
guarded envelope and was never flashed. The installed smaller image omits only
unused forced-outcome USB commands F/T/Y/J/K; P, ordinary controls, crypto service
and primitive self-tests remain. This private omission affects both timed paths
and changes neither normal firmware nor flash layout.

The **proposed source passed 651 host tests across 110 executables**, including
25,600 new affine identity/value cases, interval invalid/extreme inputs,
all 629 real images, 9,000 perspective/clip cases and independent shader/art/
geometry goldens. [Full log](all-targets.log) has no ignored/failing tests.
The paid-frame PPM stayed SHA-256
`a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`.
The current production Rust source is unchanged from the previous 649-test
checkpoint. The 115-million-round [math fingerprint gate](math-check.json) passes;
RNG, payout parameters, source assets and animation timing are unchanged.

Reproduce the rejected proposal against the old code on the host:

```sh
python3 docs/evidence/v0.2.14-interval-identities/prepare-host.py \
  --output ../../work/identity-repro
cargo +stable run --locked --offline \
  --manifest-path ../../work/identity-repro/host/Cargo.toml \
  --target-dir ../../work/identity-repro/host-build
```

The preparer requires fresh workspace work/ output, verifies current baseline
source plus proposal/adapter hashes, copies sources, installs the rejected
mapping ONLY in that copy, then applies the private baseline adapter. Shared
assets are read-only. It neither builds firmware nor accesses a serial device.
[Executed reproduction](public-repro.log) uses a simulated clock, not native
performance. Frozen dataset binaries are referenced from the earlier evidence.
[Adapter check](adapter-check.json) confirms the zero-context patch reconstructs
the exact four comparison source files used by the compiled tests. Later revisions
require the captured source revision for their fingerprints.

A separate [literal original uniform trace](../../../tests/fixtures/gpu_uniforms/README.md)
verifies buffer construction/growth and the actual uploadBuffer arguments using
synthetic sentinels. [Result](uniform-trace.json) confirms Float32Array storage
and uploads, with checked halfway/subnormal words and size/reuse behavior.
No full client code is redistributed. This executes no shader or GPU and does
not trace actual tile bindings. It identifies the next fidelity investigation:
actual tile values/linked shaders and a graphics reference, before choosing a
native precision policy. The existing f64 reference must not be relabeled
original GPU parity or weakened merely to pass timing tests.

Normal **v0.2.14 is exactly restored**, saved volume 10%, diagnostics off,
fresh unfunded startup, healthy RNG and renderer owner. [Driver](run-result.json),
[restoration](flash-restoration.json), [fresh checks](restored-checks.json), and
[serial](restored-serial.log) prove it. The actual 2,162,688-byte prior envelope
including its saved tail is byte-identical after restoration, SHA-256
`8b212d9b770d35aed13f14b28ef4f19961643034a1f52044934384d1a682b43a`.
All 12 protected spans passed before/after both operations; 0 selector, asset or
host-journal writes occurred. Raw recovery data remains private, and temporary
amplifier control changes no saved preference.

[Checks](checks.json) retain the regression/rejection and unmet sustained 30+ FPS,
complete live source scene/Game/linked-stage integration, all-animation/optical
acceptance and stack/memory gates. [Cleanup](cleanup.json) removes only stopped
build caches after retained normal/rollback and focused candidate artifacts are
verified. This experiment did not produce a new playable release.

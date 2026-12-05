# v0.2.25 — original symbol property recipes

Local source integration. **The complete tween presentation body is not yet
bound to normal Game.** The existing award timeout/highlight cycle remains.
No25 device access, flash, native animation/FPS/audio acceptance, new gameplay
recording or publication occurred. Public20 and installed18 retain separate
historical records; next regular publication30.

Source `bb360b4aa04fa0a676f5be37d51d0cff1340aad9` adds ten actual scale/color
recipes shared by58 registrations, including the short PulseInOutQuad.
Templates retain per-cell delay cloning, original arithmetic order, raw omitted
versus null durations and null versus empty end arrays. JavaScript maximum
propagates NaN and respects signed zero. Live nonunit/nonwhite state and external
property writes preserve existing cached tween start values.

Normal firmware compiles to 5,087,600 bytes; OTA0 retains
614,032 bytes. App SHA256
`1706966d87f4a8d696fc494b8ab676e122269b015af6dab548e20cfa0cc982aa`; ELF SHA256
`f85ce4d0d1a556124b25d211e2d8b1ab512f60c6d7927551bbe528e982060f9c`.
[Build receipt](../../../release/wanted-waveshare-v0.2.25.build.json) ·
[ELF sections](elf-sections.json). Normal data/BSS/text/rodata sizes are unchanged
from24 because this path is not activated. This is compiled accounting.

## Verification

All721 Rust tests/127 executables pass. The first full build was deliberately
stopped before final source freeze; only the final complete run counts.
Historical text-vector goldens remain unchanged. New literal-source replay
compares120 cases/21,720 states/180 completion results: three delta schedules
and cell delays, nonunit/nonwhite targets, external writes, overlapping fade
cancellation and empty end batches. All scale/color components, clone durations
and completion order agree. The fixtures and generator are compare-only in CI.
No remote CI result is claimed.

[Fixture and reproduction scope](../../../tests/fixtures/symbol_tween/README.md)
· [Checks](checks.json) · [Pinned source verification](source-checks.json).

Three retained xd methods match their exact UTF-8 offsets and hashes in the
official1.75.1 client. The vector replay executes original Nt methods and
calculateTweenData with actual captured recipe objects/curves. Declared target,
signal/future and object-update adapters are controlled; complete target lookup,
instance/phase ownership, renderer and GPU behavior are not executed here.

## ESP32-S3 code generation and memory boundary

The standalone no_std target probe compiles initialization, synchronization,
recipe cloning, begin/update, state and callback methods with warnings denied.
Saved probe and dependency RLIBs and assembly are retained privately with hashes.
The reference Object is3,472bytes/alignment8; Batch is624bytes.25 reference
Objects would require86,800bytes, beyond the old4,888-byte planning remainder.
Compact/shared target storage and current live-memory admission remain required.
Normal firmware allocates none of these new objects.

[Target layout and limitations](target-layout.json)
· [Reproduction crate](target-probe/Cargo.toml).

To reproduce, enter target-probe and run:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core \
  --target-dir /tmp/wanted-symbol-tween-target --lib -- --emit=asm
```

Individual exported entry frames are not full call-stack peaks or on-device
execution. The old free-memory figure is historical, not a fresh heap measure.

## Remaining integration

Next bind complete xd.presentSymbol/end, actual future subscriptions, instance
metrics and publication timers, then traverse the live phase-selected grid
after Show. Preserve missing-target activation/deactivation, aliases and
reentrant completion. A null end skips traversal; an empty end still visits
masked live cells and waits for their object updates, without deduplication.

The private continuation draft remains uncompiled/unadopted and has no complete
live-grid End coordinator or source comparison. Do not describe it as delivered.
Shared targets, scene/clock ownership and normal Game continuation remain open,
alongside feature cinematics/audio, original GPU/browser behavior and sustained
30FPS. Financial and entropy source did not change in25; no new probability
audit or original-server odds claim is made.

The complete test archive is377,106,310bytes, SHA256
`c8d8cef5d3fcdd3cf2560ade4d1767e307af037309f94bd52fb3be9a30bb4e36`.
Stopped host/codegen caches were removed after preserving that verified archive,
source/codegen evidence and matched current/prior firmware. All sources,
reference material, fixtures, reports, firmware, backups and journals remain.

The stopped SDK cache was also removed after preserving its matched25 app/ELF.
The superseded24 host-only archive was removed by its exact manifest hash after
verifying the complete replacement and current/prior/rollback firmware pairs.
Its manifest, raw logs and all firmware remain. Final measured free space was
4.85 GiB, below the10 GiB target; unrelated caches were left untouched.

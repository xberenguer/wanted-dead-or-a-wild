# v0.2.29 — shared named-animation and tween bodies

Local development source `3c782a5`. Normal firmware now allocates and calls the
actual named animator's update/cancel path against the retained scene, before
All-target updates. **Normal win starts, parent/phase consumers, attachment/Spine
materials, renderer takeover and sequence continuation remain unfinished.**
Legacy award timeout/highlight playback remains. No29 USB access, flash, physical
FPS/audio/optical acceptance, new ordinary-gameplay capture or publication.
The next regular GitHub checkpoint is30; the broad goal remains active.

## Mixed bodies and actual registration rules

`cell_presentation::Bodies` dispatches real named-animation and property-tween
bodies through a shared typed start/instance interface. It retains their distinct
duration, end, raw future and callback rules. Animation registrations preserve
the original constructor's `hasEndDuration=false`; native blank requests an
explicit missing name rather than borrowing another symbol's animation.

The compare-only fixture executes the original setup and literal constructor
with declared Kc storage and17 native inputs, matching all68 registrations.
Another original replay captures seven independent descriptor-speed snapshots.
WILD/MULTIPLIER share immutable frames but retain distinct mutable descriptors;
`setSpeed` changes only each object's currently mapped creation clips. Controlled
map insertion/removal is declared; this is not full original gameplay execution.
[Reproduction and limits](../../../tests/fixtures/symbol_registrations/README.md)
· [Source check](source-checks.json).

A bounded sparse catalog stores per-object first-tile/name assignments and speed
changes while sharing one working descriptor window. Capacity failure never
evicts another object's data. The native WILD_STICKY descriptor starts with a
different name and receives the binding name on play; that mutation survives
window switches. Atlas frame values and immutable configuration are validated.

Tests compare real interleaved playback with two separate full catalogs,
including window switches while an outer callback is paused, mapped aliases,
cancellation/replay, speed changes and visual overrides. Mixed tween/animation
bodies finish from their own futures. Requested-name loop semantics remain
independent of a looping visual override; its raw completion does not block an
otherwise completed non-looping actor. Earlier goldens remain unchanged.

## Native path and memory admission

All85 allocated native prototype keys register before seed/checkouts; subsequent
keys register on creation. Actual native update/cancel events drive the named
player against the same scene. A proven empty animator update is skipped without
rebuilding descriptors. Actual raw completions still require a real receiver;
unconnected observed callbacks fail closed. This does not invent a normal win
start or claim the full presentation is installed.

Warnings-denied no_std target generation instantiates actual firmware ownership,
initialization, observe and update, plus the proposed common controllers.
[Compiled layout](target-layout.json) · [Reproducible probe](target-probe/Cargo.toml).

| Target layout | Bytes |
| --- | ---: |
| Current actual native reel arena |436256 |
| Included named animator/catalog storage |113032 |
| Included retained target resources |245680 |
| Historical arithmetic remainder after arena delta |533016 |
| Proposed additional controllers at probe capacities |1124336 |
| Proposed shortfall before further integration glue |591320 |

The proposed additional line-owner arena is721312bytes and text layer300320bytes.
They are **not normal firmware allocations**. Full admission requires shared
line/text storage, all actor/future/resource lifetimes and stack peaks, without
silently dropping actors or callbacks. The historical free-region arithmetic is
not a physical memory measurement. Exported entry frames are not total stack
peaks. Native throughput and sustained30FPS remain unproven.

```sh
# Inside target-probe; use a private target directory.
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core \
  --target-dir /tmp/wanted-mixed-actors --lib -- --emit=asm
```

## Validation and artifacts

All746 Rust tests in137 executables pass, with optimized image workloads and
test assertions retained. Every executable in the complete private replacement
archive was re-read and hash-verified. [Test manifest](checks.json).

Complete replacement archive: 394,382,732bytes, SHA256
`170a534c2d81361861c3bd05145e0ab57541d772b219a6aa4e110e6614791c1f`. It contains all137 executables.

Normal app: 5,140,576bytes; OTA0 capacity 5,701,632bytes at
0x200000; 561,056bytes remain. App SHA256
`3c91dcea9b6c9a76ec4f8645ec797aa0b8b8aefff570db02738505c18c6e30b9`; ELF SHA256
`3b574231641228b8e832ea49590394cea0ba24b37cadc30567064ed2677e8bec`.
[Compiler receipt](../../../release/wanted-waveshare-v0.2.29.build.json)
· [ELF sections](elf-sections.json) · [Frozen context](context.json).
Actual code/data/rodata growth is recorded; BSS remains189644bytes. Named storage
is within the explicit reel arena, not an additional BSS allocation.

The first SDK attempt stopped safely at its3GiB floor and produced no admitted
image. The resumed normal build passed after cleanup. Matched29, previous28 and
rollback17 app/ELF pairs were verified. The complete replacement executable
archive was verified before clearing stopped host/codegen/SDK caches and the
exact superseded28 host-only archive. Manifests and raw reports remain.
[Disk reports](disk-bounded-checks.json) · [Protected firmware](protected-firmware-check.json).
Final measured free space: 5.24GiB, below the10GiB preference;
uncertain files were retained. No other project's cache, reference assets,
firmware, backups, journals or source were deleted. Host/SDK stop floors remain
2GiB/3GiB. No USB or physical acceptance was attempted.

The existing115M complete-paid-round local-model audit still matches payout
source fingerprints. No probability/entropy changes or new simulation are
claimed. [Existing audit validation](math-source-check.json).

Next: compact shared line/text storage, connect real parent/phase dispatch and
renderer output, then replace legacy continuation only when actual futures own
it. Attachment materials, camera/GPU precision, blur, feature cinematics/audio,
autoplay interruptions and physical acceptance remain open.

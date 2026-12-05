# v0.2.28 — native target lifetimes and callback order

Local development. Normal firmware now allocates and calls the retained target
resource/lifecycle path. **Win-actor consumers, attachment/Spine materials,
renderer takeover and ordinary sequence continuation remain unfinished.**
The legacy award timeout/highlight cycle remains active. This is no claim of a
new visible win-animation sequence, full source scene parity or30FPS.
No28 USB access, flash, physical animation/audio/optical/FPS acceptance,
new gameplay capture or publication. Public20 and the last verified18 install
remain historical. Next regular GitHub checkpoint30; broad goal remains active.

Production source `8e9389f843123318d75ad706c2b442051c44270d`.

## Normal native binding

The actual firmware `reel_owner::Arena` contains shared retained scene/property
resources. It registers all85 native-policy pooled prototypes before the first
seed/checkouts, using construction-order native keys without assigning activation
UID ranks. A native blank owns a real empty holder with no invented transparent
mesh/material. Newly constructed keys and reused keys retain distinct lifetimes;
checkouts do not recreate wrapper caches or replace existing material identities.
The native policy registration order is not claimed as original metadata.

`Session::seed/observe/update_with_hooks` forwards the real producer peer through
normal reel/VS setup, scene rebind, resets, activation and movement. Existing
empty-hook APIs remain compatible. An additional non-publishing `parent_written`
side channel mirrors actual attachment/live flags synchronously, including
reattachment after parentless eager callbacks. It adds no clock or source event.
The original VS reset adapter still runs before/after peer animator cancellation.

All wrappers receive parentless eager(0), end-reel update(0) and native engine
updates over one frozen active-UID / visible / sticky order. The animator and
post-All/Symbol/attachment boundaries are explicit receiver responsibilities,
not fabricated completed actors. Observe admits actual lifecycle calls, including
real zero-time calls, but never advances elapsed target clocks. Drawing never
updates these resources. The current supported native homes are unit/white tile
and blank prototypes; arbitrary non-null homes are separate Object/Pool inputs.

The resource receiver is mandatory. Normal firmware currently uses `no_actors`:
idle source cache/lifetime updates run, but any unexpected raw property completion
is an error, not a silently dropped callback or a manufactured presentation gate.
Errors latch and invalidate retained use. This deliberately does not pretend the
unconnected win actor pipeline is already playing on the normal device.

## Cancellation and eager callback correction

Ported `zt.cancel`, `Nt.cancel`, `Nt.cancelTween` and `z.resetTween` preserve
active-then-scheduled order for scale then colour. Cancellation signals vector
failure but the joined raw wrapper future still waits for a real object update.
Finish=true marks current times; delayed setup later resets scheduled time, so
it does not skip the source delay. Reset changes wrapper caches, not actual
underlying transforms/materials, and does not erase pending raw future IDs.

A new tween's eager update can finish an OLD wrapper future. That old callback
can update or start another tween before the outer call returns. The outer
next-update listener must be armed only after those callbacks. The backend now
uses unarmed begin -> actual old completion dispatch -> arm, also used by the
common start/body/end integration. A nested zero-time update cannot finish the
outer raw future before that listener exists. Complete symbol/epoch/group tickets
survive reset and callback dispatch; a pool checkout is not grounds to suppress
an old callback or retarget it through a new cell.

## Source and host verification

The new original-source corpus has120 cases /21,720 states /468 ordered
observations. Direct and pooled players match all cancellation, finish, reset
and reentrant eager snapshots. Four new methods match exact UTF-8 offsets and
hashes in the retained official1.75.1 bundle. It uses the hash-pinned original
binding/Nt/G setup with declared empty position/rotation/custom channels and
controlled target fields/future leaves. All older goldens remain unchanged.
[Reproduction and source scope](../../../tests/fixtures/target_lifecycle/README.md)
· [Source checks](source-checks.json).

A host integration runs five genuine paid native rounds against a separate
unchanged Game/session path, comparing outcomes, RNGs, money and pooled visible
identities. It checks actual parent flags during zero-time updates. Another
property diagnostic proves an old raw future survives remove/reset and actual
checkout of the same native object, then completes false while parentless during
real producer activation, before reattachment. An absent consumer fails closed.
These property stimuli are labelled diagnostics, not naturally selected gameplay
frequency. Actual firmware-owner Base/VS/Duel feature transition tests remain.

Initial diagnostic failures were a test attempting activation while still pooled
(fixed to perform the actual checkout), and compact audit assuming every holder
had a base (corrected for explicit empty holders). They were not treated as
passing gameplay. The original source goldens were never rewritten for Rust.

## Actual S3 memory and native ownership code generation

Warnings-denied no_std code generation instantiates the actual firmware owner
initialize/observe/update and eager/reset peers, not an unrelated miniature owner.
[Layout and probe artifacts](target-layout.json) · [Reproduce](target-probe/Cargo.toml).

| Actual compiled layout | Bytes |
| --- | ---: |
| Previous reel arena with same ABI/types |77544 |
| Added target resources768/128/128/256/32 |245680 |
| Current normal reel arena |323224 |
| Arena alignment |8 |

An arithmetic planning comparison with the historical normal891728-byte free
region leaves646048bytes after this actual arena delta. Other bank/frame regions
were not changed. This is not a physical memory observation or admission of all
remaining win actors. Rebudget complete scene/actor/key/timer/material resources,
natural tails and reentrant lifetimes, and measure stack peaks before connecting
the full pipeline. Exported wrapper entry frames are not total call stack peaks.

```sh
# Inside target-probe; use a new private target directory.
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core \
  --target-dir /tmp/wanted-native-targets --lib -- --emit=asm
```

## Remaining work

Bind actual symbol/line/text/Spine/attachment consumers to the shared common
instance and future controllers, preserve source registration/traversal order,
render current real materials/geometry, and let actual parent joins own Game
continuation. Replace legacy win timers only after those real futures are live.
The source tile graph alone cannot stand in for external VS attachment materials.
Camera/renderer/GPU precision, source blur handling, bonus cinematics/audio,
native autoplay interruption, physical controls/listening/optical checks and
sustained30FPS remain open. Continue while USB is disconnected.

## Complete frozen host validation

All740 Rust tests in135 executables pass, with optimized image workloads and
test assertions retained. Complete private archive:393,370,561bytes, SHA256
`b3a5dbb707f73216cb94dda79cef3454448263526d6412552d4b113c353f2ab3`.
Every archived executable was re-read and verified. [Check manifest](checks.json).

The existing115M complete-paid-round local-model audit still matches current
payout-source fingerprints. No new Monte Carlo, original server identity or
certification claim. [Math source check](math-source-check.json).

## Compiled firmware and storage

Normal app:5,106,256bytes; OTA0 slot5,701,632bytes at0x200000; spare595,376bytes.
App SHA256 `d2b65197e683a0f69e8b0366bbd0e5bd1280792409117603e9a47a94834706b9`.
ELF SHA256 `678f47f4705e4463d81be3445993c0b965d7ea89f1adf70fe62f7a4ed024f473`.
[Compiler receipt](../../../release/wanted-waveshare-v0.2.28.build.json)
· [ELF accounting](elf-sections.json) · [Guarded builds](disk-bounded-checks.json).
The normal text section grows18,652bytes and data16bytes; BSS stays189,644bytes.
PSRAM resources are in the explicit reel arena, not a new BSS allocation.
These are compiled facts, not a physical boot, runtime or performance check.

The complete replacement host archive and matched28, current27 and rollback17
app/ELF pairs were hash-verified before clearing stopped host/codegen/SDK caches
and the exact superseded27 host-only archive. Its manifest/reports remain; all
firmware, source, assets, goldens, backups and save journals are preserved.
No other project's cache was deleted. Final measured free space:4.34GiB,
below the10GiB preference; uncertain files were retained. Host/SDK guards kept
2GiB/3GiB stop floors. No device or USB transport was used.

# Preparing v0.2.30 — shared line-material storage

This is a source checkpoint toward30, not a finished version or publication.
The latest normal firmware remains29 from source3c782a5, compiled separately.
No new firmware, flash, physical performance or ordinary win-renderer acceptance
is claimed here. The broad goal remains active while USB is disconnected.

## Implementation

One line-player state machine drives standalone, dense-owner and shared-owner
storage. Per-actor state retains every source join, cancellation preparation,
paused material traversal and callback. `SharedOwners` reserves only selected
materials in a bounded arena; each material keeps its own complete Nt queues,
raw values and committed shader fields. No source clock, end capacity, tween
curve or callback was replaced by a simplified visual.

`Owners` retains the dense compatibility policy. Both use the same semantic
keys, material creation ranks, per-registration snapshot order and source
constructor/callback boundaries. A read-only actor projection exposes retained
poses and draw inputs without copying a whole actor or advancing playback.

Reserve before changing the old mapping. Capacity failure does not evict old
materials or callbacks. If the old actor rejects a ninth pending end/removal
join, return only the new reservation. Detached, unmapped or removed material
states remain leased until the existing explicit release gate proves that no
source timer, constructor, command or captured update pass can reference them.
Empty geometry reserves no materials. A released handle cannot release reused
slots in a later generation.

## Original-source and storage checks

Both storage policies match the unchanged378-case original line-owner corpus:
30240 frames and3752 ordered callback snapshots. Its controlled1/3-path cases
peak at48 retained materials. The standalone actor retains the original shader,
registration, repeated-end and lifecycle replays and all140 independent original
PNG raster comparisons. Earlier source goldens are unchanged.

A new original-JavaScript export covers21 full-grid stress cases,1680 frames
and1253 callbacks over all seven line profiles. Each selected line constructs
four distinct materials. The declared native15-path input table is separate
from the original functions; this fixture does not establish original server
gameInfo identity. All25 cells are selected under replacement, reentrant and
nested AreaWin policies. Output was frozen before adding Rust assertions.
The shared256-slot arena matches every callback, duration, raw value, committed
pose, membership and traversal snapshot, peaking at240 retained materials.
That observed maximum is not a proof of the complete game's worst-case bound.
[Fixture scope and compare-only replay](../../../tests/fixtures/line_material_pool/README.md).

Additional checks fill the shared arena, reject repeated replacement without
changing old mappings/poses/joins, retain materials through actual Removed and
late override callbacks, and recycle them only after explicit release. Source
snapshot references and stale release handles are exercised.

## Actual target layout

Warnings-denied no_std target generation instantiates shared initialization,
start, command callbacks, update, pose and release. [Layout](target-layout.json)
· [Probe](target-probe/Cargo.toml).

|32-actor line layout|Bytes|
|---|---:|
|Previous inline shader arena|721312|
|Current dense compatibility arena|725152|
|Shared512-material arena|240800|
|Shared256-material arena|152736|

The512 policy saves480512bytes against the previous layout, without reducing
its32 actor slots or8 simultaneous end joins per actor. The256 policy saves
568576bytes and passes the full-grid source cases; it is not yet admitted as
sufficient for every complete scene lifetime.

Using the29 planning inputs, additional shared controllers still total643824
bytes with512 materials, or555760bytes with256, against a historical arithmetic
533016-byte remainder. **Full runtime admission remains open.** Text storage,
common key/timer/actor bounds, natural tails, reentrant lifetimes and measured
stack peaks still need work. Entry frames in the report are not total stack
peaks. No physical memory/FPS claim follows from target code generation.

```sh
# Inside target-probe; use a private target directory.
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core \
  --target-dir /tmp/wanted-shared-lines --lib -- --emit=asm
```

Normal win starts, parent/phase dispatch, attachment/Spine materials, renderer
output and Game continuation remain integration work. The existing visible win
timeout/highlight cycle is unchanged. Payout and entropy code are unchanged.
The30 GitHub checkpoint, README/media/flasher update and compiled firmware are
still pending; this source step does not replace that promised checkpoint.

## Frozen source-checkpoint validation and storage

Source commit `5ad4ecc`. All750 tests across137 executables pass, including
all earlier feature/session and renderer checks. [Full manifest](checks.json).
The complete private executable archive was re-read and hash-verified, SHA256
`16e2ab7714fb46726d2b1e7d6f7b36888baa353d5db2ee58ed74ea4ceb69eb0b`.
Both old/new original-source replay commands pass without changing old goldens.
The unchanged115M paid-round math audit still validates current payout sources;
this is not a new probability experiment or original server math claim.
[Math source check](math-source-check.json).

Stopped own host/codegen caches and the exact superseded29 host-only archive
were cleared only after the replacement, native probe artifacts and matched29/
rollback17 firmware pairs were verified. Their manifests remain. All firmware,
source, reference assets, goldens, backups and journals are preserved. Final
measured free space: 5.26GiB. No other project's cache was deleted;
the10GiB preference is not met because uncertain files were retained.
[Disk report](disk-bounded-checks.json) · [Protected firmware](protected-firmware-check.json).

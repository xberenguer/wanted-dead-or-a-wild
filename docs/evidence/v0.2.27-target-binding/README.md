# v0.2.27 — live symbol transform/material binding

Local source/render integration. **Normal Game does not call this pipeline yet.**
Legacy ordinary-win timeout/highlight sequencing remains; this is progress toward
that replacement. No27 USB access, flash, physical animation/audio/FPS acceptance
or publication. Public20 and the last verified18 installation remain historical.
Next regular GitHub checkpoint30. Full recreation goal remains active.

Production source `61876796ff390f2737a9dbb53dc7ecaf202678d2`.

## Delivered behavior

The original `z.tween` prepares/enqueues using its current wrapper cache before
its eager update. The binding preserves that order. At each object update,
channels with active/scheduled work write their cached values, including while
waiting on a delay and on the completing update. Empty channels pull actual
live scale or the first current material colour; no materials leaves the colour
cache intact. Null-home initialization reads scale but sets colour white.
Scale.w is preserved. Actual setters mark retained transform flags. All channel
writes finish before object completion snapshots are reported.

Both dense and copy-on-write compact graphs now retain actual scale and RGBA
material values. Colour writes visit current attached direct-child materials,
including invisible ones, excluding detached ones. No child list is frozen at
begin. Each supported TileElement has one material. Scale feeds the existing
source sampler; the supported static/tile path multiplies actual material RGBA
through its shader. White-only fast paths reject tinted packets before output.
Other linked shader stages and depth/stencil ownership remain caller work.

A shared pool retains per-wrapper inactive caches while allocating full property
players only to active epochs. It never evicts active work. Raw completions carry
symbol/epoch/group tickets; reused group numbers cannot identify old work.
Completion-pending players stay pinned. Parking requires the caller to process
and mirror actual raw future readiness first. Material storage errors poison the
target so a partial write cannot be passed off as a complete frame. Capacity32
is an explicit tested diagnostic choice, not proof every original phase fits.

## Source and host checks

The compare-only literal original corpus has120 cases/21,720 states/150 raw
completion snapshots, including delayed and idle behaviour, live-field edits,
attachment changes, no materials and overlapping cancellations. Both graph
backends match with both direct and pooled players:86,880 state comparisons
and600 callback observations. Seven new methods match exact UTF-8 offsets and
hashes in the retained official1.75.1 bundle. Earlier tween-body600/22,063 and
property/text goldens remain unchanged.
[Source replay and limits](../../../tests/fixtures/target_binding/README.md)
· [Source check](source-checks.json).

The common start/body/end integration test now runs against actual retained
scene targets and pooled players rather than isolated vector Objects. It keeps
real selector/timer/future order, early gates/natural tails, overlapping full-Duel
classes, repeated aliased end visits and all seven global colour classes.
Traversal and clock are still diagnostic host inputs, not original native scene
traversal or normal Game. Error/capacity and generation tests are separate.

## Rendered diagnostic

![Host diagnostic over a real local paid-round snapshot](bound-symbol-diagnostic.gif)

This is one genuine local paid round (seed1, settled at2410ms, $2 stake,
$0.20 win, resulting balance$4998.20). Its actual local union mask5184 explicitly
dispatches the original pulse/dim recipes, then white restore. This is not an
original phase-list recording or normal Game footage. The diagnostic clock takes
100 updates of0.016s; every second update is recorded. GIF delays quantize to
centiseconds. This says nothing about physical display rate.

The renderer uses retained backing poses, the captured source camera plus the
declared round fit, actual scale/material state and existing64x64 RGB565/alpha
art. It does not establish original full-resolution GPU sampling/pixel identity.
Geometry, materials and pixels change, then the exact baseline frame returns.
Repeated drawing neither advances animation nor changes money/outcome/cosmetic
RNG. All50 raw property completions drain, with no active player left.
[Capture provenance and every raw-frame hash](capture-manifest.json).

Reproduce with a **new** output directory directly under private
`work/target-binding/` (existing paths/symlinks are rejected):

```sh
cargo +stable run --offline --locked --example bound_symbol_frame -- \
  /absolute/project/work/target-binding/new-capture
```

## Complete validation

All735 Rust tests in133 executables pass at the frozen source, using optimized
CPU image workloads with test assertions retained. The complete private archive
is392,323,816bytes, SHA256
`aebcc3385e27c7c74a8e8fe17e9ead99f7162cf409ef5981e497b1ff50568d7f`.
Every archived executable was re-read and hash-verified. The capture generator
is separately preserved. [Check manifest](checks.json).

The historical115M complete-paid-round local-model audit still matches current
payout-source fingerprints; no new Monte Carlo or original-server math or RNG
certification claim. [Math source check](math-source-check.json).

## Actual S3 code generation

Warnings-denied no_std compilation instantiates registration, begin/update,
completion/parking, state, epoch and retained holder binding.
[Target layout](target-layout.json) · [Probe](target-probe/Cargo.toml).

| Tested target storage | Bytes |
| --- | ---: |
| One full property Object |3472 |
|768 wrapper caches plus32 active players |169600 |
| Compact scene768/0/128/256 with scale/RGBA |71448 |
| Pool alignment |8 |

The scene and player pool together occupy241048bytes before alignment with
other components. This is not the full source runtime, total stack peak or
actual allocation in normal firmware. The pool begin entry uses7120 stack
bytes at these compiler settings; object creation temporaries remain a future
optimization. Current normal firmware allocates its existing banks, two frame
buffers, VS/FX/background and reel owner through `used_psram`; an older proposed
879240-byte source plan is not already allocated there. Budget the complete
shared pipeline from the actual layout before activation.

```sh
# Inside target-probe; use a new private target directory.
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core \
  --target-dir /tmp/wanted-target-binding --lib -- --emit=asm
```

## Next work

Bind actual scene construction/lifetimes, all required symbol/line/text actors,
source traversal clocks and parent sequence continuation into normal Game.
Replace the legacy timers only when those real joins own continuation. Preserve
current reference assets, source fixtures, rollback and save journals. Full
feature cinematics/audio, browser/GPU fidelity, native autoplay interruption and
sustained30FPS remain unfinished. Disconnected USB does not block source,
host-render or compiler work.

## Compiled firmware and storage

Normal firmware is5,087,600bytes, leaving614,032bytes in the5,701,632-byte OTA0
app slot at0x200000. App SHA256:
`647ff6ef09c6a5ef8715e741547e58c3292a0aea11b6953d07e697dd7c89b2c7`.
ELF SHA256:
`c56a6c3e8dca4f8786748f5d3621e12ea7f884cefd1ef21e7ffda366d6ad914d`.
[Compiler receipt](../../../release/wanted-waveshare-v0.2.27.build.json)
· [ELF accounting](elf-sections.json) · [Guarded build checks](disk-bounded-checks.json).
Data/BSS/text/rodata sizes are unchanged from26 because this new binding is
unused by normal Game. Compilation does not establish device operation.

The complete replacement host archive and matched27, current26 and rollback17
firmware pairs were hash-verified before clearing stopped host/codegen/SDK
caches and the exact superseded26 host-only archive. All source, original
assets, goldens, reports, firmware, rollback, backups and save journals remain.
No other project's cache was deleted. Final measured free space:4.39GiB,
below the10GiB preference; uncertain files were retained. Host and SDK guards
kept2GiB and3GiB stop floors respectively.

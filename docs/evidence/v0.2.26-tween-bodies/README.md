# v0.2.26 — original tween bodies and shared start joins

Local source/controller integration. **Normal Game does not allocate/call this
pipeline yet.** Its legacy award timeouts and highlight cycle remain. No26
device access, flash, physical animation/audio/optical/FPS acceptance, new
gameplay recording or publication occurred. Public20 and the last verified18
installation remain separate historical records. Next regular checkpoint30.

Production source `e34edf282a9421c7ed1f2fa06bf24e504fa5cc9a`.

Normal app: 5,087,600bytes; OTA0 spare 614,032bytes.
App SHA256 `53ce4bf2fa2b82cadd4a73e4dd68b45a509ab28f07a1dd687671f1325c8f20c4`;
ELF SHA256 `a2905a05f850906d33cf84b46add5dc6453772506840d1c3d804401dad63f538`.
[Compiler receipt](../../../release/wanted-waveshare-v0.2.26.build.json)
· [ELF sections](elf-sections.json). Normal data/BSS/text/rodata sizes remain
unchanged because the new controller path is unused. This is compiled
accounting, not a physical resource measurement.

## Delivered behavior

`tween_presentation` implements the original xd.presentSymbol continuation with
the actual shared instance dictionary: resolve the current mapping at entry,
update literal metrics, register the after publication, activate, resolve the
real All target and use actual tween-return readiness. Raw completion drives
deactivation; mapped completion preserves its own lazy observation/readiness.
Late publications retain original Win arguments across equal-key replacement.
Null publishers still queue their original timers. Missing targets still
activate/deactivate and return ready mapped futures.

The common owner has an explicit custom-end boundary. It detaches the current
mapping immediately and waits for actual Show before delegating EndBody.
`tween_ends` retains that instance, selects its phase grid at the callback and
reads masked cells live in order. It preserves selected-grid identity across
model replacement and performs no end filtering/deduplication. All cells are
collected before observing their raw futures. The actual join triggers common
Complete, ignoring cancellation booleans and base indefinite/end-delay policy.
An empty end still visits cells and waits for object updates; null skips them.

The existing Kc.start controller now accepts typed body configs/cells while
preserving animation defaults. Tween starts use actual registrations rather
than an invented animation name. Global color classes are accepted by the same
selection and mask-delay path, retaining their actual speed predicates. Reuse
an appropriately unified native start arena rather than automatically allocating
two complete engines.

## Verification and corrected findings

All728 Rust tests/129 executables pass. New literal-source comparison matches
600 cases/22,063 ordered events, including returned status and mapped status
during raw deactivation. It executes original xd/Kc/G, the actual target
accessor, phase grids and delays with declared target/raw-future adapters.
[Fixture/reproduction scope](../../../tests/fixtures/tween_bodies/README.md)
· [Source verification](source-checks.json) · [Check manifest](checks.json).

Five newly captured methods match their exact offsets/hashes in the retained
official1.75.1 client. Historical240 start cases/9,865 snapshots and80 instance
cases/1,726 snapshots replay unchanged. Existing property/text goldens remain.
CI adds compare-only body replay; no remote CI result is claimed.

Three host integration tests connect actual property Objects to the real
selector, typed Kc.start, body, timer and end pipeline. They cover pulse override
gates, natural visual tails, overlapping full-Duel classes sharing targets,
alias endings, all seven global colors and zero-duration/null-end behavior.
These are diagnostic traversals, not a combined original NT/scene-clock replay
or normal Game/native motion capture.

Review added a source observation that reproduced a readiness bug: the mapped
future had appeared ready during deactivation before its own callback. It now
waits for mapped notification. Trigger consumption is one-shot before dispatch;
a temporarily full owner stack no longer consumes pending custom completion.
Dedicated lease, invalid-class, premature-end, silent-timer and capacity/retry
checks pass. An initial smoke assertion confused natural and override gates;
it was corrected to require active tails only for real duration overrides.
Pre-fix full passes and failed regression logs remain private historical
evidence; only the final frozen pass is counted.

A fresh validator checks the unchanged historical115M paid-round math evidence
and source fingerprints. No new Monte Carlo or original-server/certification
claim is made. [Math source check](math-source-check.json).

## Actual S3 compilation and memory boundary

The no_std probe instantiates body initialization/entry/target/playback,
callbacks/observation/release, common custom end, grid ending and typed start
selection/joins with warnings denied. Assembly and probe/dependency RLIBs are
retained privately with hashes.
[Layout and individual entry frames](target-layout.json)
· [Reproduction crate](target-probe/Cargo.toml).

| Declared target arena | Bytes |
| --- | ---: |
|64-cell,24-call body |3,888 |
|16-end,24-call ending |3,184 |
|8-group,64-child,24-call typed tween start |13,200 |
| Equal-capacity animation-default start |13,776 |

Typed start storage saves576bytes at these capacities. Individual exported
entries include body-next784, end-next400, start-next288 and selection1312bytes;
these are not total call-stack peaks or target execution. Appending body/end
7,072bytes to the historical4,888 planning remainder would exceed it before
property storage. That comparison describes an old proposed full-source plan,
not the current normal firmware's actual allocated layout. Inspect
`firmware/src/main.rs` offsets through `used_psram`, admit a complete shared
runtime/lifetime budget and then bind real targets/scene clocks. Do not let
disconnected hardware prevent that source/build/host work.

To reproduce, enter target-probe and run:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target xtensa-esp32s3-none-elf -Zbuild-std=core \
  --target-dir /tmp/wanted-tween-bodies --lib -- --emit=asm
```

## Preserved artifacts and remaining work

Complete final executable archive:378,207,558bytes, SHA256
`7795cce582473d90b0f73622ce589dfeb2deec72941ba72f87307aa7a1fda378`.
Matched25/current,24/prior and17/rollback firmware were verified before clearing
stopped host/codegen caches and the superseded25 host-only archive. Its
manifest/raw reports and all firmware remain. No other project's cache or
source/reference/golden/report/backup/journal was removed.

Next bind shared actual wrapper transforms/materials and external z.update
synchronization, source traversal/clocks and Game continuation. Carry the actual
parent end argument, including grid-phase Win clones; do not replace key lookup
with an old captured instance. Preserve aliases, natural tails and late callbacks.
Full scene/cinematic/audio/GPU/browser behavior, the historical native autoplay
interruption and sustained30FPS remain unfinished. Keep the broad goal active.

The stopped SDK cache was also cleared after preserving and hash-verifying the
matched26 app/ELF/receipt. All firmware pairs remain. Final measured free space:
4.47 GiB, below the10 GiB target. No uncertain cache was removed to chase
that target; the build used guarded2 GiB host/3 GiB SDK stop floors.

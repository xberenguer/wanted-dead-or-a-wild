# Per-symbol animation presentation checkpoint

`animation_presentation` now executes the original per-symbol continuation through
explicit activity/playback/timer/publication effects and the real common instance
owner. It preserves lookup after activation/play callbacks, current registration
loop state, undefined-duration NaN metadata, no-op publication timers, and the
timer/symbol race with its losing timer still queued.

[240 original-code cases / 6,244 snapshots match](source-replay.json).
[All 15 pinned functions match the cached original client](source-functions.json).
The [fixture contract](../../../tests/fixtures/animation_presentation/README.md)
declares controlled activity, animator and future leaves and excludes full
future-class subscriber semantics and Kc.start. A separate [nine-snapshot timer
edge replay](timer-edge-replay.json) covers nonfinite/negative delays and signed
zero through literal Component methods. The validated timer API is preserved;
the new `schedule_source` accepts literal source delay values.

The retained integration test connects the actual SymbolAnimator, pooled-object
activity ledger, instance owner and Component timers. It tests both directions
of requested/effective loop overrides, taking duration from actual playback and
the indefinite flag from `Bank::requested_loop`. Animation completion leaves the
loser timers scheduled; their later expiration causes no duplicate completion.
This test uses bring-to-front=false and does not prove native reparent/Z hooks.

[All 566 host tests / 92 executables pass](host-checks.json).
[Full log](host-all-targets.log), [focused log](focused-tests.log),
[checked inputs](checked-inputs.json). CI compares both original-code probes
without rewriting their frozen outputs.

No_std Xtensa compilation passes with warnings denied. The candidate
Presentations<256,16> arena uses 11,408 bytes; Event uses 24 bytes. The emitted
next-event wrapper frame is 320 bytes and start is 208 bytes.
[Build log](xtensa-check.log), [wrapper](target-lib.rs),
[assembly](xtensa-animation-presentation.s),
[configuration, component sizes and emitted frames](target-codegen.json).

The remeasured line/text/symbol/instance/timer/front-end arenas total 807,720
bytes. Against the historical installed free-PSRAM measurement of 891,728 bytes,
this leaves 84,008 planning bytes before parent groups and drawing state.
The 256-cell capacity has not yet been proved sufficient for a whole scene.
These are component code-generation values, not linked firmware, simultaneous
native allocation, stack high-water or physical frame-rate acceptance.

The [local audited math is unchanged](math-model-unchanged.json).
The [recorded release check](recorded-release-check.json) verifies historical
release evidence, not live board status or current-source firmware parity.
No new firmware was flashed or published. Installed-version evidence remains
v0.2.13; the next GitHub publication checkpoint remains v0.2.20.

Current/rollback firmware, the latest existing complete host archive and four
focused test executables were [preserved and hash-verified](preserved-artifacts.json).
After all builds completed, their inactive Cargo caches were
[removed](cache-cleanup.json), reclaiming 2,416,640,000 filesystem bytes and
leaving 9,584,640,000 bytes free. Source and original/reference assets remain.

The [integration contract](../../ANIMATION_PRESENTATION.md) identifies the next
work: actual Kc.start selection/markers/publication/joins, parent gate/show signals,
renderer/Game wiring, tween/action bodies and drawing. The coordinator must keep
returned cell futures and captured win metadata alive for all outstanding users.
This checkpoint does not establish full original gameplay, graphics or sound
parity on the physical device.

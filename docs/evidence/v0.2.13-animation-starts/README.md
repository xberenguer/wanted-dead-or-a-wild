# Parent animation start checkpoint

`animation_starts` now connects full admitted native SymbolWin type 0 Kc.start
to the common instance owner, source-based per-cell presentation and real timer
queue. It preserves construction-before-selection, frozen selected identities,
publication/mark/cleanup/play order, the captured parent's join, separate override
gate timer, empty-start signals and returned null/non-null gate identity.

[240 original-code cases / 9,865 snapshots match](source-replay.json).
[All 19 pinned functions and consumer excerpts match the cached client](source-functions.json).
The [fixture contract](../../../tests/fixtures/animation_starts/README.md)
declares the fixed-grid/delay, filter, animator, activity and future-class leaves.
Literal first/or and parallel join functions execute alongside full Kc.start and
presentSymbol; this is not the earlier construction-prefix sentinel probe.

The native component test connects Starts, Instances, Presentations, Marks and
Component timers. Reentrant cases mutate the view before/after selection, nest
starts, replace keys, end or clear during gate/show and update timers recursively.
A separate retained-binding test feeds real pooled handles through renderer
admission and grid timing. Rejected and deduplicated cells still contribute
full-mask delay ranks and visual RNG samples. Summary-skipped animation selection
consumes no visual draws.

The shared mark store keeps persistent symbol membership separately from counted
column occurrences. A [13-snapshot identity probe](mark-replay.json) executes the
original parameterized SymbolPassed constructor: equal groupId values still make
distinct reference identities; aliases reuse identity. Registered native type tags
preserve this distinction. Duplicate column entries remove one at a time, and
symbol reset does not prematurely clear column timers.

[All 570 host tests / 93 executables pass](host-checks.json).
[Full log](host-all-targets.log), [focused log](focused-tests.log),
[checked inputs](checked-inputs.json). CI compares both frozen original-code probes.

No_std Xtensa compilation passes with warnings denied. Frozen selection arrays
remain in their arena slots; timer/future continuations copy a small call header.
Starts<128,256,16> uses 16,528 bytes, Marks<768,32> uses 7,048 and Event uses 48.
The emitted next-event wrapper frame is 800 bytes, selection-receipt wrapper 80,
and the bound-selection helper 1312. [Build](xtensa-check.log),
[wrapper](target-lib.rs), [assembly](xtensa-animation-starts.s),
[configuration/sizes/frames](target-codegen.json).

All checked component arenas total 831,296 bytes, leaving 60,432 planning bytes
against the historical installed free-PSRAM value 891,728. These candidate bounds
have not been proved sufficient for every simultaneous scene/timer tail. This
is not linked firmware, simultaneous allocation, live stack high-water or FPS
acceptance. Drawing state and complete renderer coordination still need budgeting.

The [audited local math is unchanged](math-model-unchanged.json).
The [recorded release check](recorded-release-check.json) verifies historical
evidence, not live board status or working-source firmware parity. No new flash
or GitHub publication was made. Installed-version evidence remains v0.2.13;
the next publication checkpoint remains v0.2.20.

Current/rollback firmware, the latest existing complete host archive and two
focused executables were [preserved and hash-verified](preserved-artifacts.json).
After all builds completed, their inactive Cargo caches were
[removed](cache-cleanup.json), reclaiming 2,990,080,000 filesystem bytes and
leaving 9,543,680,000 free. Source, original assets and reports remain.

The [integration contract](../../ANIMATION_STARTS.md) requires actual native
drawing, full renderer/WinRun/Game wiring, tween/action bodies, callback trampoline
and memory/performance acceptance. Returned gates must be captured after inline
callbacks, start scopes drained, and renderer subscriptions attached afterward.
Group release does not release outstanding per-cell timers or captured Win data.
This checkpoint does not prove complete physical gameplay/graphics/sound parity.

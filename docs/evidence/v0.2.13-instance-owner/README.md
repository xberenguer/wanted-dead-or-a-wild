# Presentation instance lifecycle checkpoint

The common `presentation_instances` owner now follows the original construction
prefix, same-key replacement, end/clear dictionaries and gate/show/complete
signals. Keys are interned across registrations, and runtime metrics are sparse.
`presentation_timers::live_bank` exposes source scheduled-array length, including
an expired callback pending its source post-callback removal.

[80 original-code cases / 1,726 snapshots match](source-replay.json).
All 12 pinned functions were [found verbatim in the cached original client](source-functions.json).
The [fixture contract](../../../tests/fixtures/presentation_instances/README.md)
states the controlled sentinel after `createInstance` and the exact scope of the
one-shot future/map roots. This is not a complete original `start` or future
backend. [Owner contract](../../PRESENTATION_INSTANCES.md).

The focused stress case keeps 720 empty prefix instances alive at once across
48 selected native-projection symbol/tween registrations and 15 distinct wins.
All end and release successfully, with only 15 leased key strings. A second
case checks suspended parent/child scopes, external leases and sparse-metric
capacity without eviction. These cases test ownership, not rendered scenes.

[All 562 host tests / 91 executables pass](host-checks.json).
[Full log](host-all-targets.log), [focused log](focused-tests.log),
[checked input hashes](checked-inputs.json). CI compares the original-code
fixture without rewriting goldens.

No_std Xtensa compilation passes with warnings denied. The configured owner
with 768 instances, 64 distinct keys, 128 nonempty metrics, 16 suspended calls,
147 registrations and 32 clear keys uses 58,488 bytes. Its emitted `next_event`
wrapper frame is 688 bytes. [Build log](xtensa-check.log),
[wrapper](target-lib.rs), [assembly](xtensa-instance-owner.s),
[configuration and emitted sizes/frames](target-codegen.json).

The checked line, text, symbol, instance and new timer arenas total 796,312 bytes.
Compared only with the last installed build's historical 891,728 free PSRAM
measurement, that leaves 95,416 planning bytes before additional scene/group
storage. This is not simultaneous allocation, linked firmware, native stack
high-water, physical frame-rate or full-scene acceptance.

[Audited local math is unchanged](math-model-unchanged.json).
The [recorded release check](recorded-release-check.json) verifies historical
release evidence, not a live board or working-source firmware. Installed
v0.2.13 is unchanged. No new firmware flash or GitHub publication was made;
the next publication checkpoint remains v0.2.20.

Current/rollback firmware, the latest existing complete host archive and both
focused test executables were [preserved and hash-verified](preserved-artifacts.json).
After both builds completed, their inactive regenerable Cargo caches were
[removed](cache-cleanup.json), reclaiming 2,211,840,000 filesystem bytes and
leaving 9,379,840,000 bytes free. Source, original assets and evidence remain.

The next integration must add actual cell activation, animation/timer races,
subscriber ordering, joint actor futures and the Game gate. It must retain
handles for every external callback and connect the real timer for `EndDelay`.
This checkpoint does not establish graphics, sound or original-outcome parity.

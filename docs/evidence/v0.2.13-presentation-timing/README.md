# Presentation timing checkpoint

`presentation_grid` now implements the source's mask-relative occupied-coordinate
delays. Its first occupied column is rank 1. `TileClock::regular_masked` accepts
the actual sparse mask; the full-width convenience and its earlier incorrect
zero-based delay documentation are corrected. No-pattern visual sampling is
explicit and separate from outcome RNG.

[6,546 original grid cases / 48,108 samples match](grid-replay.json), including
sparse/irregular masks and mixed row/column/random timing. The
[fixture contract](../../../tests/fixtures/presentation_grid/README.md) identifies
the controlled grid/random leaves and captured native-projection presets.

The common timer module moved to `presentation_timers` and supports explicit
bank counts while preserving the existing text/line default of 11. Its expired
node stays present through the callback. Nested updates can remove that node;
a one-shot flag suppresses repeated callbacks, and a generation distinguishes a
replacement that reused the native slot. This corrects the earlier removal-before-
callback behavior. [147-bank source replay](timer-replay.json) matches 12,379
operations / 709 callbacks. [Fixture contract](../../../tests/fixtures/presentation_timers/README.md).
Whole scheduled-array replacement/dispose is not part of this timer API.

[All 559 host tests / 90 executables pass](host-checks.json), including existing
text-resource/ownership and line-registration snapshots after the shared timer
change. [Full log](host-all-targets.log), [checked inputs](checked-inputs.json).
CI compares both new original-code fixtures without rewriting frozen goldens.

No_std Xtensa compilation passes with warnings denied. TimerPool<512,147> uses
12,880 bytes and its cursor 32 bytes. Updated dependent arenas measure 360,224
bytes for the checked line owner and 298,784 bytes for keyed text (increases of
144 and 528 bytes from their previous historical code-generation reports).
[Build](xtensa-check.log), [wrapper](target-lib.rs),
[assembly](xtensa-presentation-timing.s), [code-generation data](target-codegen.json).
These are component ABI values, not full native memory/stack/FPS acceptance.

The [audited local math is unchanged](math-model-unchanged.json).
The [recorded release check](recorded-release-check.json) does not contact the
board or prove working-source firmware parity. Installed v0.2.13 remains
unchanged, and no new flash or GitHub upload was made. The next publication
checkpoint remains v0.2.20.

Current/rollback firmware and the latest existing complete host archive were
[hash-verified](preserved-artifacts.json); the two focused executables are
preserved too. Original source, fixtures, reports and assembly remain.
Inactive Cargo caches were [removed](cache-cleanup.json), reclaiming
2,744,320,000 filesystem bytes and leaving 9,461,760,000 bytes free at cleanup.

The full presentation instance/activity owner, animation/timer races and joint
actor futures still need integration with actual drawing, publications/audio and
the Game gate. These corrections prepare that path; they do not establish full
physical gameplay, original-odds, graphics or sound parity.

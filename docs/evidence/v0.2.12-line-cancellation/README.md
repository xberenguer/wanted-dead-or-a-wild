# Payline cancellation source checkpoint

The resumable actor now matches the original repeated-end callbacks, including
canceled tweens resolving with false and completing an ignored-value join before
later erases finish. It preserves each cancellation snapshot, replacement append
boundary and separate committed shader fields. Nested command draining leaves
the parent callback's show/material traversal suspended.

The original 42 shader cases and 189 registration cases still pass. The
252-case repeated-end corpus (11,979 frames / 315 callbacks, including 63 added
repeat cases) now matches the Actor. A new independently frozen JavaScript corpus
adds 630 cases / 5,944 frames / 960 callbacks: multiple ends in one callback,
pre-update ends and counts 0/3/5/6/75. It uses literal original functions with the
same declared mesh/matrix/resource/UID leaves. [Replay](source-replay.log),
[fixture contract](../../../tests/fixtures/line_presentation/README.md).

All **541 host tests across 84 executables** pass at this source checkpoint,
including all 140 independent original-PNG CPU raster references. Existing
test-only warnings remain. [Full log](host-all-targets.log),
[checked inputs](checked-inputs.json), [executed binaries](host-executables.json).
The later menu-corner change has its own tests and build record.

No_std Xtensa library compilation passes with warnings denied:
[wrapper log](xtensa-check.log), [actor log](xtensa-actor-check.log),
[wrapper](target-lib.rs), [wrapper assembly](xtensa-wrapper.s),
[actor assembly](xtensa-actor.s). The Actor is **36,032 bytes**. Observed actor
initialize/next/end/end-job/command frames are 176/544/48/416/48 bytes; wrapper
initialize/next/end/command/draw frames are 48/32/32/32/1,184 bytes. These are
individual library code-generation frames, not total call-chain or task
high-water measurements. Use in-place initialization of renderer-owned PSRAM.
Eight simultaneous admitted end joins are an explicit device capacity; refusal
precedes mutation and cannot drop or coalesce an existing future.

[The audited local math remains unchanged](math-model-unchanged.json); all ten
[balance-admission tests](balance-gate-tests.log) pass. The
[release checker](recorded-release-check.json) validates historical evidence,
without contacting the board or matching working source to published v0.2.10.
Current/rollback firmware pairs and the complete installed-v0.2.12 host archive
were [hash-verified and retained](preserved-artifacts.json).

Shared registration/key/material/timer lifetimes and actual native win-scene
integration remain unfinished. Global Haxe material/UID policy, camera/pass,
symbol activity, Game completion and audio routing are not established by these
controlled source fixtures. This checkpoint itself performs no flash and makes
no new original GPU, optical or physical frame-rate claim.

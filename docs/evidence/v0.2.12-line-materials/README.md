# Per-material line presentation checkpoint

This is a source/library checkpoint of development v0.2.12, before the RTP rebalance. It is not installed firmware or device-performance acceptance.

- All **529 host tests across 82 executables** passed: [raw log](host-all-targets.log), [checked source and fixture hashes](checked-inputs.json).
- Compare-only literal original JavaScript passed **42 shader traces**, plus **189 registration cases, 10,725 frames and 243 callback snapshots**. Actual actor drawing matched **140 independent original-PNG CPU references**. [Replay log](source-replay.log).
- Xtensa no_std library compilation with warnings denied passed: [log](xtensa-check.log), [wrapper source](target-check-lib.rs), [assembly](xtensa-line-materials.s). Actor state is 3,960 bytes; observed constructor/next/draw wrapper stack allocations are 4,000/32/1,184 bytes. These are not linked SDK or measured whole-task high-water figures.
- The [retained host-executable manifest](host-executable-archive.json) identifies the private 82-executable archive. Old host-only archives were removed only after replacement and current/rollback firmware hashes were verified; JSON manifests, source and raw logs remain. [Cleanup receipt](superseded-host-archives-cleanup.json).
- The release verifier passed against recorded historical evidence, without matching the current source or contacting the device: [log](recorded-release-check.log).

[Structured checks and remaining work](checks.json) · [Integration contract and limits](../../LINE_PRESENTATION.md)

Full win-key semantics, repeated end batches, containing registration ownership, native pass/camera integration, Game completion gating and device timing remain unfinished. The last verified installed image remains v0.2.11.

The private host archive was later superseded by the verified balanced-model archive; its original manifest remains here. [Later cleanup receipt](../v0.2.12-math-balance/superseded-archive-cleanup.json).

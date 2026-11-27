# Independent timing instrumentation review

No blockers found in the frozen work patch or its actual production integration. All five production files match the frozen candidate byte-for-byte. No production edits, duplicate Cargo/rustc/SDK checks or hardware actions were performed by this review.

## Publication and bounded reads

There is one native publisher in core1’s worker after the blocking panel transfer completes. It publishes all panel fields under an odd/even generation with SeqCst payload atomics; no waits or callbacks occur inside publication. Main performs one bounded snapshot attempt only when printing periodic status: one load if already busy, otherwise thirteen loads. A racing read keeps the last coherent sample and marks it stale. Legacy retrying getters remain unused by main. Buffer ownership and transfer/drop order are unchanged.

## Counter meanings

Panel motion/VS count and raw sums are cumulative over consecutive admitted transfer jobs. Full/Game jobs break the motion chain; non-ReelsVs jobs break the VS chain. Real admitted stalls are retained. Producer cadence now applies the same boundary rule to consecutive partial render starts. VS totals classify ReelsVs jobs, not every frame containing a held VS overlay.

Exact interval averages can be calculated from panel raw-sum deltas and count deltas. Lifetime worst cannot be converted into a window worst. Producer legacy motion average remains rounded with no raw producer sum output. Panel snapshot coherence also does not imply that current App phase, latest producer render_us and last completed panel push_us describe the same frame; do not add those timings as matched-frame latency.

## Save-span and flash safety

The gate span includes preference capture, canonical record preparation, synchronous Store callback and result mapping. It excludes SaveMetrics.record and periodic printing. Drain time includes audio pumping performed inside wait_idle. Explicit pre/post pumps are measured separately. Store time includes the flash RefCell borrow, encode/CRC and erase/program/guard work, so it is not labeled flash-only time. Callback presence distinguishes real attempts from unchanged/deferred/invalid checks, and inconsistent accounting is reported.

The underlying preference/retry policy and Store uncertainty repair are unchanged. Real flash work retains frame-pool drain and sound pumps around the same exclusive synchronous Store call. No partition, artwork, gameplay, presentation clock, panel scheduling or codec change is introduced.

## Harness and evidence

The CI command now compiles panel_worker_host.rs, which declares the metrics helper once and the real worker once. Its fourteen distinct tests are seven helper cases and seven existing pool/cadence cases. The work Cargo configuration disables automatic/lib test discovery and selects that one harness; Cargo and direct-rustc runs are two verifications of the same fourteen cases, not twenty-eight distinct new tests.

Reviewed successful work release, standalone warning-clean, no_std and72-field status-format evidence. git diff --check is clean. Root’s final production suite/SDK/native evidence is separate and was not inferred from these host results. No physical FPS, audio or optical acceptance claim is made. Exact source hashes are in REPORT.json.

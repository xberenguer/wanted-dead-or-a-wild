# v0.2.6 timing audit and candidate handoff

`timing.patch` is an exact work-only patch against the integrated preferences-only
v0.2.6 source recorded in `baseline.json`. This agent edited work copies only, ran no SDK
build and accessed no device. Root has since adopted the frozen patch; the exact
five-file identity is checked in CHECKS.json. Native SDK compile/link verification
is owned by root. The candidate adds diagnostics, not a render/DMA/clock change.

## Files and checks

The five-file patch changes native `main.rs`, `panel_worker.rs`, adds pure
`runtime_metrics.rs` and host-only `panel_worker_host.rs`, and points the existing
CI worker command to the host entrypoint. The entrypoint imports actual modules;
it contains no copied pool/clock/render logic.

One host harness runs **14 distinct tests**: seven new diagnostic tests plus the
seven unchanged pool/cadence tests. Both release Cargo and the direct CI-style
rustc invocation pass with `-D warnings`. A no_std host library check passes.
`format-check.rs` compiles the exact periodic status format with all 72 argument
positions; the actual native main/SDK still needs its target compile. The patch
passes `git apply --check`. The concurrency check forces reader acknowledgements
every 1,024 publications, rather than relying on scheduler overlap.

```sh
CARGO_TARGET_DIR=work/host-target RUSTFLAGS='-D warnings' cargo +stable test --manifest-path work/v026-timing-audit/Cargo.toml --release --locked --offline
rustc +stable --edition=2024 -D warnings --test work/v026-timing-audit/candidate/panel_worker_host.rs -o work/v026-timing-audit/panel-worker-host
work/v026-timing-audit/panel-worker-host
```

After adoption, the equivalent standalone path is
`firmware/src/panel_worker_host.rs`; directly compiling `panel_worker.rs` alone
cannot resolve its new shared helper. CI is patched accordingly. Seven helper
tests run once in that harness, not once per copied implementation.

## Existing counters: exact meaning and limits

- `render_us` is the last producer render span, beginning after acquiring a free
  buffer. It includes scene/underlay selection, Canvas drawing, native effects
  and VS rendering (and audio polls inside rendering). It excludes earlier input,
  App/effect updates, save admission/drain/flash, acquisition failures, final
  standalone audio pump and submit. It is not a cumulative render average.
- `push_us` is the most recently completed worker transfer, including brightness
  handling, address commands, packing and DMA completion. Render and push overlap
  across cores; their sum is not a frame interval. Last render and last completed
  push can refer to different jobs. `panel_last_seq` identifies the push job;
  current Game mode/phase printed on a status line is not a frozen render stamp.
- `panel_motion_*` admits gaps between consecutive Reels/ReelsVs completions.
  Full/Game jobs break the run. The VS subset requires consecutive ReelsVs jobs.
  No elapsed-gap cutoff hides stalls; a long gap with no intervening nonmotion
  completion remains counted. These are admitted-completion intervals, not all
  scene/GUI transfers, a physical scan cadence, or a minimum-FPS guarantee.
- Old producer `motion_*` admitted the first partial after a nonpartial job.
  The candidate requires both consecutive producer frames to be partial, matching
  the worker's admission rule. This intentionally changes producer interval
  population; do not compare old/new producer means as identical samples.
- Old count/mean/worst fields were separate atomic reads; a reader could combine
  an old count with a new mean. The new single-publisher atomic generation guards
  all panel fields and split 64-bit raw sums as one coherent snapshot.

## Coherent, bounded publication

Core1 is the **only publisher**. It publishes after actual transfer completion,
before releasing the immutable read frame, with no wait/callback in publication.
Every payload and generation access is SeqCst, so no unsafe shared plain data or
64-bit atomic support is needed. Generation wrap is covered. This ordering is
chosen for a simple auditable proof; its native overhead has not been measured.

Main calls `try_metrics()` once per periodic status. A racing/busy read returns
None immediately; main retains its last coherent sample and prints
`panel_stats_stale=1`. It never spins waiting on core1. The old
`metrics()/cadence()/vs_cadence()` signatures remain for old host fixtures, but
are retrying compatibility getters and **are not called by production main**.
Separate calls to them need not describe the same job; new consumers should use
one snapshot. Pool ownership, snapshot pinning and DMA transfer code are unchanged.

## New periodic fields and consumer guidance

All existing field names are retained. Eighteen fields append to the existing
three-second status line; there is no new per-frame USB output.

| Fields | Meaning |
| --- | --- |
| `panel_last_seq`, `panel_stats_stale` | Completed job identity; 1 means retained earlier coherent data. |
| `panel_motion_total_us`, `vs_panel_total_us` | Exact cumulative sum of admitted completion gaps. |
| `store_errors` | Native Store erase/program errors; not read/CRC scan failures. |
| `pref_checks` | Gate calls, including unchanged/deferred/invalid calls. |
| `pref_attempts`, `pref_stored`, `pref_failed` | Actual synchronous Store callback calls and their acknowledgements. |
| `pref_deferred` | Retry-throttled gate calls, with no Store callback. |
| `pref_invalid`, `pref_last_invalid` | Cumulative strict-capture errors and last code: 1 stake, 2 volume, 3 brightness, 4 autoplay option. No per-dirty error printk. |
| `pref_gate_total_us`, `pref_gate_worst_us` | Cumulative full gate span and lifetime maximum, including commit work. |
| `pref_drain_total_us` | Panel drain, including its audio polling. |
| `pref_store_total_us` | Whole Store.update: encoding, CRC, erase/program and storage guards. It is not pure flash silicon time. |
| `pref_pump_total_us` | Standalone audio pumps before/after Store; excludes pumps already inside drain. |
| `pref_accounting_errors` | Any mismatch between returned gate outcome/callback presence or nested spans exceeding total. Expected zero. |

For a window between two nonstale snapshots from the same run, use
`delta(total_us)/delta(count)` for the exact admitted interval mean and
`1e6*delta(count)/delta(total_us)` for admitted-completion FPS. Require positive
count/sum deltas and reject decreased/reset/wrapped counters. Do not reconstruct
raw time by multiplying a truncated cumulative average by its count. Cumulative
worst values cannot be subtracted into a window worst; use a fresh run or an
explicit future window/epoch measurement for that. These legacy count fields
retain their finite 32-bit range.

Gate time minus drain/Store/standalone-pump totals is residual projection,
canonical-App construction and timing overhead. No-callback calls do not count
as erase/program attempts. Counter-recording/publication/formatting overhead is
not subtracted or declared free. Acknowledged Store writes/errors can be checked
against callback counts; the existing uncertainty repair remains untouched.

## Source-backed bottlenecks and smallest next step

The old save work precedes the render timer, and draining the worker/parking
cores can enlarge completion gaps without a slow `render_us` sample. The new
fields let later native runs confirm no Store callbacks during pure gameplay,
then attribute a real preference change to drain versus Store versus pump time.
Keep the flash drain/cache/core guards; do not remove them to improve a number.

Historical diagnostic evidence already separates another limit:
`work/sticky-profile/analysis.json` is a prior muted, forced private-App device
profile, not a new v0.2.6 run. Its 25-synchronized case measured about 58.75 ms core0
work: background 12.49 ms, static 6.90 ms, blend 34.58 ms, decode 2.58 ms including flash
0.82 ms and populate 1.74 ms. Staggered clocks measured about 136.45 ms with 20.1 decode
misses/frame. The audio-poll rerun in `work/audio-poll-profile-device/checks.json`
checks the later polling fix. These forced profiles do not establish natural
outcome frequency, current device FPS, original GPU identity or physical audio
acceptance. The retained scalar ELF audit finds no divide in that blend path;
there is no basis to promise that another arithmetic kernel is faster.

The smallest useful follow-on is this diagnostic patch plus target compilation,
then, once a device is available, a quiet repeated natural Base/Duel/Train run
with unchanged settings and a separate deliberate preference update/retry test.
Check attempt/error accounting, exact admitted window means, underruns and
worst-interval scope. Measure diagnostic overhead if comparing fine differences.
Save removal alone cannot establish 30 FPS for a workload whose historical blend
stage already exceeded 33 ms. Further cache/background/blend work should follow
those measurements, preserving pixels/order/clocks. No additional optimization,
new native measurements or FPS/endurance claims are included here.

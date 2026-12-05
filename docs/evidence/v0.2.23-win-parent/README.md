# v0.2.23 — original win parent futures

Local source integration, not a newly installed win-effects update. The normal firmware compiles, but does not allocate/call this bridge yet. Its normal-speed2000ms winning/650ms zero-win award thresholds (with the existing3x turbo multiplier) and500ms line rotation remain; these are the next live integration work, not claims of original behavior. No device/serial port was opened. Public release stays20, next normal upload30; the last installed18 remains separate historical evidence.

Production source `c717b57b07c25141c5ac7315a79e99dbdfea5cf2`. Normal ESP32-S3 app5,087,600bytes, SHA256 `90cd5085547bdcea1ace27ed7e6131576f7dcba34c7197d7c4a82851a9263ad7`; ELF `233b2feb42b8acbc7195eae48373fec2ec6fcf961a7a08392b0c61982b8d00f1`. [Compiler receipt](../../../release/wanted-waveshare-v0.2.23.build.json). OTA0 capacity5,701,632bytes leaves614,032bytes. All four measured ELF sections are unchanged from22 because the new bridge is not called by normal Game. This is compiled section accounting, not native memory/performance acceptance.

## Original behavior ported

`show_win::Invocation` replaces the old bit-set-only assumption for a whole renderer invocation. It calls every selected registration in input order, excludes only null start futures from the parent join, and retains the original non-null result order regardless of callback order. Grid phases pass a cloned all25-cell/null-symbol win while keeping the original financial win and hide/show/publication area separate.

After all actual starts finish, normal wins dispatch each actor's ending and continue without waiting for those tails. Idle waits the actual end futures. Null/ready/pending end futures and end suppression retain their source semantics. All-null starts never hide/show symbols. No fixed duration, background draw or Game age can finish a pending parent.

The original outer B1 signal, function return and caller subscription are distinct. A synchronously completed call cannot notify its external caller until return. An asynchronous callback can reenter the sequencer before the same invocation's final showSymbols. Idle restores symbols immediately while waiting for endings. The new protocol preserves these boundaries and checks invocation generations, callback kinds, actual call returns and32-bit capacity admission.

`win_run::Step::show` binds the actual captured Win and original sequence token to that parent. `Show::resolve` requires its subscribed Complete event and the matching active sequence; Signal alone, a foreign/cancelled run or a duplicate resolution cannot advance it. This adapter never pays a win, calls outcome entropy or modifies App/Game.

## Verification

714 Rust tests across125 executables pass with offline/locked inputs, incremental compilation off, two jobs and a monitored2GiB disk floor. The native build uses the separate3GiB floor. [Check manifest](checks.json).

The new independent [original fixture](../../../tests/fixtures/show_win/README.md) executes the unchanged official1.75.1 showWin body, five original G combinators and four original LazyFunc methods. All ten captured function strings were checked against the retained official client bytes/hash.672 cases /11,104 ordered events match Rust, including no registrations, null starts, mixed and all-null endings, ready/pending futures, reversed completion, early completion during construction and reentrant callers. A compare-only CI step is added; no remote23 CI pass is claimed.

A genuinely paid small summary now goes through its actual keyed text start gate, renderer parent and bound sequence continuation. Its natural text tail remains until original removal. A second genuine paid win supplies the real idle line/text inputs: original line shader/material futures and retained text owners join independently, both receive real end calls, symbols restore while ends are pending, and the parent completes only after both removal futures. The declared test traversal is not a claim of the original complete scene hierarchy/engine-delta clock. Payout/ledger state is unchanged.

The first full pass was deliberately stopped to expand null end-future coverage before freezing the final fixture. Its interrupted report and original first fixture are retained privately and not counted as a pass. The final714/125 pass uses the expanded original trace SHA256 `6e71625bfbe9fa3a2b271f4ad8ac44fbd3b621795ea5108d7621408f805677fc`. Complete test-executable archive SHA256 `b44aa161fb546586732ba120dc55524ac2f174cfd7739b34efa0e4434deb6024`; every archived executable was independently re-read and verified. Private reports and artifacts are in `work/win-parent/`.

## Limits and next integration

The oracle receives an already selected/sorted phase list; Lg.sort, complete filter/registration selection, symbol publication payloads, area geometry and underlying signal leaves are controlled adapters. Actual line/text owner tests do not constitute the complete renderer. No new motion recording is presented for this source-only change; the22 capture retains its own version/provenance.

Next connect the source registration selection and symbol/line/text/timer owners to the native scene, admit their actual memory and traversal order, and let real ordinary completion drive Game continuation. Then replace the invented line/highlight cycle and old Award timeout. Source cancellation must retain legitimate ending actors across continuation/new reveal. Remaining feature cinematics/scenery/audio, full GPU/clock identity, the historical18 autoplay interruption, physical motion/tearing/audio and sustained30FPS remain open. Keep the full goal active.

Stopped host/SDK caches were removed only after verifying current23, prior22, public20, installed18 and rollback17 app/ELF pairs plus the new125-executable archive. The superseded22 host-only archive was removed by exact manifest hash. All source, original assets, goldens, reports, firmware, backups and journals remain preserved.

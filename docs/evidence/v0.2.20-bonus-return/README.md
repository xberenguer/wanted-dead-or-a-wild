# v0.2.20 source-timed bonus return — compiled preview

**Not installed or device-tested.** The user requested continued work without USB and publication at every tenth version. Source/build, host validation, publication and native acceptance remain distinct.

Production source: `916a681b4cd2e8c3377ffaf1d6be02b444d930c1`. Normal application2,371,008bytes, SHA256 `5ee063fbda301c067af78888b580f0a2c635152e9df526c9e2de7564624c97ac`; matching ELF SHA256 `7f7daa3b0eab9806cfbfc3c0c5bd41198a7e871905a13b0925f41ff5df100256`. Default primitive self-test on, diagnostics off,128KiB main-stack reservation unchanged. [Compiler-input receipt](../../../release/wanted-waveshare-v0.2.20.build.json).

## Changed behavior

- Original Uc removes the result dialog, fades the feature scene from0.65 to black over500ms, restores Base at the500ms callback, then starts an independent500ms fade-in. The simulator now follows that order.
- Manual presses are consumed during the pending swap. Accepted continuation finishes even if autoplay is stopped, without placing another wager. The existing150ms Base autoplay gate applies once Base is ready, including during restoration.
- Whole-scene opacity is applied after external native VS composition. The adapted money HUD remains readable. Both retained canvases use full updates during the transition and must be freshly primed before normal partial updates.
- The19 result entry/flicker remains. Zero/nonzero automatic results reach Base readiness at1,250/2,750ms and finish the independent restore at1,750/3,250ms. The original idle click timeout stays omitted at the user's request.

- Preserve the startup overview volume shortcut: small hold toggles100%/10%, with transient percentage and optional tick; continuing clears the feedback. The regular factory default remains10%.

## Evidence

698 Rust tests across122 executables,40 standalone firmware tests,27 source/crypto/math/tool workflow steps and18 release-verifier tests passed. The original-source replays include113 result-entry observations plus12 return callback events and9 opacity samples. Tests cover repeated/manual/automatic input, clock wrap, outcome-word isolation, fault atomicity, no-debit boundaries and full/compact frame composition. Existing warnings remain.

[Original return fixture](../../../tests/fixtures/feature_exit/README.md) · [Original entry fixture](../../../tests/fixtures/feature_result/README.md). These verify source behavior and simulator composition, not original GPU pixels or optical motion. Source payout/entropy/save-format files and all external asset fingerprints remain unchanged. The existing115M-transaction local-model evidence gate remains valid; no new calibration or original server-math identity is claimed.

Five fresh continuous silent host GIFs total77.2seconds. The new4.2second Duel return segment repeats the same public input workflow and records one continuous result/fade/Base-spin window; it is not stitched. Five full-size host previews use actual public feature purchases from the funded host constructor. Their trace and raw frames are retained. [Media provenance](../../media/animations.json) · [Host previews](../../media/v0.2.20-host/manifest.json). Historical native captures retain their actual version.

## Pending acceptance

Actual20 installation/readback, all-three-bonus hardware continuation, physical sound, tearing and sustained30FPS remain pending. The previous18 Duel interruption remains unresolved historical evidence; it is not relabelled as20's not-run status. Original pre-result actor fading, ordinary win lines/countups, big-win tiers, full feature cinematics/scenery/audio and full scene-renderer integration remain unfinished. Exact browser cosmetic samples and GPU filtering are not reproduced by CPU RGB565 rendering.

Current20/19, installed18 and rollback17 binary/ELF pairs are preserved privately, along with the latest complete host executable archive and all historical reports, device backups and journals. Only stopped regenerable caches and hash-verified superseded host-only archives may be cleaned.

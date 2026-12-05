# v0.2.20 — source-timed bonus return

Offline Rust play-money recreation for the Waveshare ESP32-S3-Touch-AMOLED-1.75C. This is a compiled-only development preview: **not installed, readback-verified or tested on hardware**. The user requested continued work while disconnected and a complete publication every tenth version. The separately retained last-device record is v0.2.18.

- Include v0.2.19's original500ms result-text entrance/flicker,250ms background dim and zero-result count timing.
- Follow original Uc: remove the result, fade the feature scene to black over500ms, restore Base at its callback, then fade back in independently over500ms. Keep the settled return and current grid.
- Consume repeated result presses during the swap. Stopping autoplay finishes accepted continuation without another wager. Base autoplay retains its150ms gate and can resume during restoration.
- Apply scene opacity after VS composition; keep the adapted money HUD readable. Full-frame transitions re-prime both retained canvases before partial updates resume.
- Preserve the startup overview volume shortcut: small hold switches100%/10%, with a brief percentage and optional tick. Both continue buttons retain the chosen volume. Factory default remains10%.
- Notify the web flasher when a release is published.
- Refresh five continuous silent host GIFs totaling77.2seconds, including a4.2second Duel-result/Base-return sequence, and five full-size host previews. Native screenshots remain explicitly historical.
- Attach the full14-payload browser-flasher bundle, matching manifests, receipts and checksums. Preserve the normal10% factory volume and all saved levels; no device settings were changed.

## Verification

698 Rust tests across122 executables,40 standalone firmware tests,27 source/crypto/math/tool workflow steps and18 release-verifier tests pass. The original-code fixtures include113 entry observations plus12 return events and9 opacity samples. Repeated/manual/automatic inputs, clock wrap, no-debit boundaries, transactional faults, outcome-word isolation and full/compact composition are checked. Existing warnings remain.

Production compiler inputs: `916a681b4cd2e8c3377ffaf1d6be02b444d930c1`. Recorder snapshot: `916a681b4cd2e8c3377ffaf1d6be02b444d930c1`. Exact source, archive, media and build hashes are retained. Source publishing, CI, package verification and hardware acceptance remain distinct.

Payout weights, save format, native entropy code and external assets are unchanged. The prior115M-transaction local-model audit still applies:97.2698% Base,96.3030% Train,96.6962% Duel and96.7241% Dead estimated returns. These are not original server RTP or certification.

## Installation

Normal app `wanted-waveshare-v0.2.20.bin`:2,371,008bytes, SHA256 `5ee063fbda301c067af78888b580f0a2c635152e9df526c9e2de7564624c97ac`. Matching ELF SHA256 `7f7daa3b0eab9806cfbfc3c0c5bd41198a7e871905a13b0925f41ff5df100256`. Primitive self-test defaults on; diagnostics off;128KiB main-stack reservation unchanged. OTA0 is `0x200000` in the documented32MB layout.

Use the complete browser-flasher package for supported layouts and a recognized unencrypted32MB Waveshare bootloader. Save its offered recovery backup. The bundle includes partition/selector/application and all11 asset payloads; it preserves bootloader, NVS/calibration and Wanted settings sectors. It is not an old-OTA1 application. The generic local wanted-waveshare.bin remains historical recovery. See docs/INSTALL.md.

No20 native installation/readback, all-mode continuation, optical tearing, physical audio or sustained30FPS acceptance is claimed. The historical18 Duel interruption is unresolved; it is not relabelled as20's not-run status. Original pre-result reel-actor fades, ordinary win lines/countups, big-win tiers, cinematics/scenery/audio and complete source-scene integration remain unfinished. CPU filtering and cosmetic sampling differ from original GPU/browser output. The broader goal remains active.

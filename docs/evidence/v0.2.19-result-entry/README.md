# v0.2.19 original result entry — local development

Production compiler inputs match source commit `afdb3926b4ef73c7f8a1c9a3f750bad87aa758b4`. Normal app: 2,367,360 bytes, SHA256 `e95503c1940bc968b9980d373bf2a28d3a75c34a03587891a8eac6e36c99a652`. Matching ELF SHA256 `fdbf18c79922492a892a269d69e251fbce6ca0162462ec302d8b7b09aa8d14f9`. Primitive self-test remains enabled; diagnostics disabled. The 128 KiB stack reservation is unchanged and the native link succeeds. **Compiled only; no device flash, current-device validation or publication.**

## Implemented behavior

- Background dims from 1 to 0.65 over the original 250 ms pre-dialog interval. The result number appears afterward.
- Title, rounds-played footer and continue prompt use the original 500 ms enter duration and `random*t*(1-t)+t` curve. The numeric object remains independently opaque and counts over 2 seconds for nonzero totals.
- Zero totals request no number count. The user-selected immediate autoplay policy therefore keeps only the 500 ms text entrance and existing scene budgets: 1,750 ms for zero results, 3,250 ms for nonzero results. The source25second idle click timeout remains intentionally omitted.
- After each canvas has a settled background, entry updates restore 426×312 pixels. After each canvas has fully visible text, number updates restore 426×118 pixels. Scene/message changes still require a full prime. Ownership/publication stays in the existing worker.

## Verification

689 Rust tests across 121 executables pass. 14 tests of the actual changed worker/metrics module pass. A compare-only Node replay checks 113 observations by executing unchanged official 1.75.1 result, dialog/tween configuration and all three feature-exit functions. [Original fixture and scope](../../../tests/fixtures/feature_result/README.md).

The new retained-buffer test alternates both canvases over 101 frames, comparing every output pixel to a complete frame. The 54-case full/compact diagnostic parity suite passes, with one separately labelled 700 ms Train-result CRC updated for the intended fade. Older fixture files remain unchanged. These are simulator/source consistency checks, not original GPU or optical acceptance.

Payout, save-format and entropy sources remain unchanged from the verified 18 production source. The existing 115M-transaction local-model evidence gate still passes; no new probability calibration is claimed. External asset fingerprints also remain unchanged.

## Remaining work and preservation

The exact original browser random sequence is unavailable. Runtime cosmetic sampling uses a deterministic clock hash, independently of outcome entropy. CPU opacity/RGB565 filtering differs from original GPU rendering. Original symbol/reel-actor fade, full exit/scene swap and audio choreography remain unfinished. No new hardware FPS, tearing or physical-audio claim is made.

The last verified Wanted installation remains18; its incomplete Duel/Dead native checks are still pending. The user explicitly requested progress without the device. No USB device was opened or flashed for19.

Private matched19/18/17 firmware pairs are preserved. The latest complete 121-executable archive was independently read back and hash-verified. Its manifest/logs are retained; the superseded18 host-only archive and stopped SDK/host caches were removed after preservation. No source, reference assets, device backups or journals were deleted.

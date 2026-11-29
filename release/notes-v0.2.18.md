# v0.2.18 — Menu and bonus-result corrections

Offline Rust play-money port for the Waveshare ESP32-S3-Touch-AMOLED-1.75C. A corrective development preview; full fidelity remains unfinished.

- Menu now shows The Great Train Robbery, Duel at Dawn, Dead Man’s Hand and Settings. Every new opening selects the first game; Settings starts on Volume. Selected rows use a clear full-width highlight; version stays in the corner.
- All three generic bonus-complete panels are replaced by a shared original 1.75.1 source layout: TOTAL WIN lettering, original numeric artwork, two-second countup, complete settled round return, actual free-spin count and CLICK TO CONTINUE. CPU filtering, random source flicker and full transition/audio timing remain gaps.
- Main README adds official original-game links, all 15 source-verified payline routes and the current simulator paytable, explicitly separate from the unavailable original numeric table/server odds.
- Twelve fresh native framebuffer captures and four regenerated silent continuous host GIFs totaling 73 seconds. Duel/Dead result stills are labelled host previews, not device photographs.
- Payout weights, entropy service and save format unchanged.10% factory volume default retained; saved volume preferences are preserved.

## Completed validation and pending checks

686 host Rust tests across120 executables, 40 standalone firmware tests and 27 source/crypto/math/tool steps pass. Existing warnings remain. Full programmed-envelope readback,12 protected spans and fresh mapped-app proofs pass; no selector/partition/asset writes.128 KiB main-stack reservation remains intact.

Native startup/credits, the four-entry Menu and Settings were exercised. A genuine Train buy completed 10 free spins, showed the complete $50.80 return at $1 stake, matched all 217,156 host-reference pixels and continued into a paid Base spin with infinite autoplay retained.

**The complete three-mode native suite remains incomplete.** The following Duel run stopped after autoplay unexpectedly became inactive during Ready→Spin. Cause is unresolved; USB disappeared before a clean retry. Duel and Dead result/continuation checks are pending. The failed raw run is retained alongside an explicitly scoped verification of its completed prefix. This preview does not claim all requested hardware checks passed, original GPU/optical equivalence, sustained 30 FPS or physical sound acceptance.

At the last completed handoff the device was at zero-credit Game, auto off, sound on/music off and its prior saved 100% volume. This is separate from the 10% factory default. See docs/HANDOFF.md and the evidence for exact state.

## Artifact and installation

`wanted-waveshare-v0.2.18.bin`: 2,368,144 bytes, SHA256 `3befa08da6faf8c4ddfa0186bba5959b1abf78beb17149e0869bcee7af7d4b8f`. Exact production compiler inputs are commit `9f3b9ac70282c2d2b605a705cc7183d3c742d26e`; later tests/media/publication commits are distinct. Normal firmware, default primitive self-test enabled, diagnostics disabled.

App-only for the existing prepared 32 MB layout, enlarged OTA0 at `0x200000` and matching retained asset banks. **Not a clean-device installer**, and not an old-OTA1 image. Do not erase the chip. Preserve current18 and rollback17 pairs and flash/journal backups. The generic local wanted-waveshare.bin is historical recovery.

The unchanged local 115M-transaction audit estimates 97.2698% Base, 96.3030% Train, 96.6962% Duel and 96.7241% Dead returns. These are local host-model estimates, not original server odds, device long-run measurements or certification.

Broader original-scene/Game integration, win tiers, feature cinematics, scenery/background/audio timing and performance acceptance remain open. The larger goal stays paused for the user’s break. Normal publication cadence resumes at 0.2.20 and every tenth patch unless separately requested.

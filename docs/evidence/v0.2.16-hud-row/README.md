# v0.2.16 — autoplay icon beside WIN

The original autoplay outline now sits immediately to the right of WIN, on the same row as balance and bet. It switches to the original stop square while autoplay is enabled, including a finite session's already-started final round. There is no extra AUTO/FOREVER text, counter or autoplay row. The large-button hold remains the control.

The original icon-font outlines and sizes are unchanged from v0.2.15. The icon occupies (333,400),24×28, with the22-pixel glyph centered vertically. It stays inside the round glass and the existing HUD transfer window. No panel transport, reel geometry, input policy, outcome code or probabilities changed.

Common balances/wins and all 17 selectable bet amounts retain their native16px font. Long values continue to shrink only within their fields. Equal balance/WIN budgets are83/78/74px for41/50/59px bet strings. Free-spin information retains its existing placement below the main row.

| Autoplay off — host preview | Autoplay enabled — host preview |
|---|---|
| ![Autoplay icon beside WIN](autoplay-off.png) | ![Stop square beside WIN](autoplay-on.png) |

These host inspection states are not physical screenshots or gameplay recordings. The install passed complete app-envelope readback, all 12 protected spans before/after and two fresh mapped boot proofs. [Install checks](install.json). The native overview matches all 217,156 expected pixels; off/on glyph regions match host pixels exactly, including during a genuinely purchased Duel feature. Fresh reboot restores zero-credit reels with saved 10% volume, sound on and music off; all observed owner/RNG/error checks are healthy. [Native UI checks](native-checks.json) · [Serial evidence](native-serial.log). These are framebuffer/control checks, not physical optical or frame-rate measurements.

All 73 targeted Rust tests across 8 executables pass: icon status, full/compact HUD, all54 diagnostic surfaces, asset routes, startup, credit controls and volume. The v0.2.15 foundation passed the complete 654-test/112-executable Rust suite and 43 Python checks. This UI-only version does not claim that complete suite was repeated. The unchanged mathematics gate also passes.

The historical54-surface manifests remain preserved. A new15-case HUD overlay records the approved local layout; it is a simulator regression fixture, not evidence of original-game pixel identity. New checks require matching metadata and full/compact pixels, and keep the original game's separate icon provenance. The genuine loader/overview and their filtering/animation limitations are described in the [startup evidence](../v0.2.15-startup/README.md).

| Native zero-credit reels | Native purchased Duel with autoplay enabled |
|---|---|
| ![Native zero-credit reels and autoplay icon](native-reels-zero.png) | ![Native autoplay stop square during Duel free spins](native-autoplay-free-spins.png) |

These are actual CRC-checked pinned native framebuffers. [Capture hashes and exact PNG/RGB565 round trips](native-media.json).

This is a local development update. The published checkpoint remains v0.2.10; the next scheduled GitHub refresh is v0.2.20.

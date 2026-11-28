# Wanted Dead or a Wild

A Rust, offline, play-money recreation of **Wanted Dead or a Wild** for the **Waveshare ESP32-S3-Touch-AMOLED-1.75C**: 466×466 round display, physical buttons, sound and saved preferences.

**v0.2.10 development preview.** [Firmware and release assets](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.10) · [Current build and verification](release/current.json) · [Full gameplay guide](docs/GAMEPLAY.md). The full-fidelity goal remains unfinished.

## Watch gameplay

These are **silent v0.2.10 host recordings** of actual simulator play, with a documented replay seed and continuous source clock. They use 352×352 output and 30 source frames/second; GIF palette/downscaling is explicit. They are not physical-device FPS measurements or original casino footage.

| Normal paid spins — 12 s | Duel at Dawn — 22 s excerpt |
|---|---|
| ![Recorded normal paid spins](docs/media/host-paid-spins.gif) | ![Recorded purchased Duel with genuine VS action](docs/media/host-duel-at-dawn.gif) |

| Train sticky Wilds — 20 s excerpt | Dead Man's Hand → Showdown — 21 s excerpt |
|---|---|
| ![Recorded naturally awarded sticky Wilds](docs/media/host-train-sticky-wilds.gif) | ![Recorded collection finale and complete Showdown](docs/media/host-dead-mans-hand.gif) |

Each recording run starts from fresh boot and actual credit-entry actions; the GIFs show the documented continuous windows. Feature purchases charge the displayed stake. No grids, results, multipliers or outcome sequences are hand-set. [Exact capture settings and traces](docs/media/animations.json) · [Reproduce the recordings](docs/media/recorder/README.md).

## What works

- Five reels/five rows, 15 implemented paylines, 17 selectable stakes, Wild substitution and VS multiplier reels.
- Original VS body/numeral animation, sequential duels, click acceleration and source-derived audio.
- Train's 10 free spins/sticky Wilds; Duel's 10 free spins; Dead Man's Hand collection, respins and Showdown rules.
- Original bonus-buy cards: Train **80×**, Duel **200×**, Dead Man's Hand **400×**; purchases use simulated credits and confirmation.
- Fresh-zero startup, custom credit entry, Normal/Turbo play, finite/infinite autoplay, history, brightness, sound/music and saved preferences.
- Native AES-256 CTR-DRBG outcome service, fresh per-action entropy, fault handling and default primitive self-test. [RNG evidence and limits](docs/RANDOMNESS.md).

## Controls and current changes

| Screen | Large left button | Small right button |
|---|---|---|
| Game | Tap: spin/advance; hold: toggle infinite autoplay | Open Menu and stop autoplay |
| Menu | Select | Tap: next; hold: back |
| Volume | Louder | Tap: quieter; hold: back |
| Credit entry | Increment digit/select; hold: previous digit | Next digit/action; hold: cancel |

The full credit editor appears at boot; the **first large press changes 0→1 immediately**, without resizing or an extra opening press. Insert adds credits once and does not spin. A hold of the small button directly from boot opens settings.

The Menu now shows its version. Volume defaults to **10%**, retains saved levels/mute without a startup cap, and uses 1% steps through 10%, then 10% steps. Every reboot clears credits, rounds/history and autoplay while keeping preferences. The checked device is left at 10%, sound on/music off.

## Current device captures

These are actual v0.2.10 native framebuffers, not camera photographs.

| Boot credit editor | First large-button press |
|---|---|
| ![Actual zero-credit boot](docs/media/v0.2.10/boot-zero.png) | ![Actual immediate first increment](docs/media/v0.2.10/first-press.png) |

| Menu version and saved 10% | Large raises, small lowers |
|---|---|
| ![Actual native Menu with version](docs/media/v0.2.10/menu-version-ten.png) | ![Actual native Volume controls](docs/media/v0.2.10/volume-ten.png) |

[32 versioned native captures and checksums](docs/media/manifest.json) · [Earlier gameplay/card/intro gallery](docs/GAMEPLAY.md).

## Verification and remaining gaps

The installed normal image is **1,220,016 bytes**, app SHA256 starts `f3279996e21a`. Full staged-envelope readback and two fresh mapped-slot/ELF nonce proofs pass. Forced-outcome/fault diagnostics are disabled. **478 host tests across 70 executables** pass, alongside 40 standalone firmware-module checks and separate tool/source checks. Both initial credit frames match 217,156 host pixels each; five menu/volume panels match 92,480 pixels each. Native checks cover a real cryptographic paid spin, volume directions, hold-back and fresh-zero reboot retaining 10%. [Exact build/native evidence](release/development-v0.2.10.json).

Earlier QA2 checks completed all three purchased features into the next paid Base spin without stopping infinite autoplay. That build's VS subset averaged **27.86 FPS**, below target, and Duel/Dead invalidated source-backed reel ownership with an unsupported fallback. Those timing/ownership observations retain their QA2 identity; they were not remeasured across all features in the final menu/volume image. [Bonus evidence and conditions](docs/evidence/v0.2.10-bonus-continuation/README.md).

Still unfinished: original ordinary-win green-line/countup orchestration, startup/bonus cinematics, Train carriage/rails/focus, lighting/background transitions, broader sound synchronization and consistent 30 FPS. Framebuffer checks do not establish optical tearing, original GPU pixels or physical audio acceptance. [Reference coverage](docs/REFERENCE_COVERAGE.md) · [Screen inventory](docs/screens/MATRIX.md) · [Roadmap](ROADMAP.md).

## Mathematics

The original proprietary reel strips/probabilities are unavailable. This simulator uses **provisional local weights and does not reproduce the original odds or RTP**. A 23-million-transaction audit measured:

| Simulator policy | Measured return |
|---|---:|
|Base|104.7073%|
|Train buy|14.3139%|
|Duel buy|56.5300%|
|Dead buy|202.0446%|

These are simulator measurements, not original-game claims. Stronger randomness does not repair the probability model. [Reproducible math audit](docs/MATH_AUDIT.md).

## Build and installation

```sh
cargo +stable test --locked --all-targets --features rng-self-test
```

Host checks use committed converted assets. Firmware builds still depend on a local ESP toolchain/linker/vendor setup; a clean-clone firmware build is not verified. The attached app requires the documented 32 MB layout, matching asset banks and the enlarged **OTA0 app at 0x200000**. It is **not a clean-device installer**, and does not fit the old OTA1 app slot. [Build/install details](docs/GITHUB.md) · [Release notes](release/notes-v0.2.10.md).

GitHub checkpoints update source, firmware, README release information, feature/control guides, screenshots, graphics and recorded gameplay GIFs at **v0.2.10, v0.2.20, v0.2.30 and every tenth patch**. Media matches the published version and demonstrated features. Earlier captures keep their actual build identities; a release does not establish full fidelity.

Original art, animations, fonts, audio and reference excerpts come from the official game/demo version 1.75.1. [Attribution and asset scope](docs/ATTRIBUTION.md) · [Official game](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild).

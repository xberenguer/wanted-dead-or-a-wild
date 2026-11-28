# Wanted Dead or a Wild

A Rust, offline, play-money recreation of **Wanted Dead or a Wild**. The current hardware target is the **Waveshare ESP32-S3-Touch-AMOLED-1.75C**: 466×466 round display, physical buttons, sound and persistent preferences.

**Published version: v0.2.5 development preview.** [Firmware and release assets](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.5) · [Current build and device verification](release/current.json) · [Gameplay and gallery](docs/GAMEPLAY.md). The full-fidelity goal is unfinished.

The connected Waveshare was last verified on **v0.2.10**, a local development checkpoint. The menu shows a small automatic version label. The Volume editor now uses **large: louder / small: quieter**, with small-hold back. The default is **10%**; saved levels, including mute, are retained without a forced startup cap. The actual device is left at10%, sound on/music off, with fresh-zero reboot verified. [Native menu/volume evidence](docs/evidence/v0.2.10-menu-volume/README.md)

The **1,220,016-byte** normal image is installed in OTA0 with complete staged readback and two fresh mapped-slot/ELF nonce proofs. Forced-outcome/fault diagnostics are disabled; the default AES/CTR-DRBG known-answer preflight passes on the target. Both initial credit frames match all217,156 checked host pixels, and five menu/volume panels each match all92,480 panel pixels. A real paid spin completes using the cryptographic outcome service.

All **478 host tests across70 executables** pass. [Current local device record](release/development-v0.2.10.json) · [Host checks](docs/evidence/v0.2.10-menu-volume/host-checks.json)

Published firmware and gameplay GIFs remain **v0.2.5** until the v0.2.10 GitHub checkpoint is published. The earlier QA2 three-bonus autoplay check remains separate: Train, Duel and Dead continue into the next paid Base spin, but its VS subset averaged27.86FPS and Duel/Dead invalidated source-backed reel ownership with an unsupported fallback. These were not remeasured across all features in the final menu/volume image. [QA2 bonus evidence and limits](docs/evidence/v0.2.10-bonus-continuation/README.md)

## Watch gameplay

These are **silent recordings of the published v0.2.5 Rust simulator on the host computer**, sampled at 30 source frames/second and encoded at 352×352. Symbols, wins and multipliers come from the unchanged simulator's seeded RNG and real credit/buy flow; nothing was hand-posed. GIF downscaling/palette conversion is explicit. This is not physical-device FPS or original-casino footage.

| Normal paid spins — 12s | Purchased Duel at Dawn — 22s excerpt |
|---|---|
| ![Actual host recording of normal paid spins](docs/media/host-paid-spins.gif) | ![Actual host recording of purchased Duel at Dawn and genuine VS](docs/media/host-duel-at-dawn.gif) |

**Train sticky Wilds — 20s continuous excerpt**

![Actual host recording of naturally appearing Train sticky Wilds](docs/media/host-train-sticky-wilds.gif)

[GIF capture details](docs/media/animations.json) · [Developer reproduction guide](docs/media/recorder/README.md)

The fixed seed belongs to these repeatable host recordings. The installed v0.2.10 connects AES-256 CTR-DRBG and the reviewed offline SAR entropy adapter. Target known-answer tests and actual outcome use pass in the normal build; the labelled simulated fault path was checked separately in QA2. Independent entropy/certification and original probability-model parity are not established. [Current randomness, standards gaps and Phoenix comparison](docs/RANDOMNESS.md)

## Native display captures

**v0.2.10 actual native captures**

| Menu version and saved10% | Large raises, small lowers |
|---|---|
| ![Actual native menu with version](docs/evidence/v0.2.10-menu-volume/native-menu-version-ten.png) | ![Actual native volume controls](docs/evidence/v0.2.10-menu-volume/native-volume-ten.png) |


**v0.2.9 actual paid-spin framebuffer** — the captured rolling frame preserves all 942 checked original green-title pixels. This is a native framebuffer capture, not a camera photo or animation recording.

![Actual v0.2.9 paid-spin framebuffer](docs/evidence/v0.2.9-native/real-spin.png)

**v0.2.8 menu focus — actual native framebuffer captures**

| Duel BUY selected | Main-menu Duel selected |
|---|---|
| ![Actual v0.2.8 Duel BUY selection](release/menu-focus-ui-only-v0.2.8/native-final-duel-buy.png) | ![Actual v0.2.8 main-menu selection](release/menu-focus-ui-only-v0.2.8/native-menu-03.png) |

The following gameplay/credit captures retain their published v0.2.5 checkpoint identities.

| Base game — v0.2.5 native capture | Real paid spin — v0.2.5 native capture |
|---|---|
| ![Current funded Base game with wider HUD](docs/media/interface-funded-base.png) | ![Current real paid Base spin](docs/media/interface-paid-base-spin.png) |

| Fresh-zero startup — v0.2.5 native capture | Calm credit-action focus — v0.2.5 native capture |
|---|---|
| ![Current fresh-zero startup](docs/media/interface-startup.png) | ![Current selected Insert action](docs/media/interface-insert-zero-focused.png) |

| Original bonus-buy card — device capture | Source-fitted Duel introduction — device capture |
|---|---|
| ![Duel bonus-buy card](docs/media/buy-duel.png) | ![Static Duel introduction](docs/media/duel-intro.png) |

The following PNGs are actual native framebuffer captures, separate from the host GIFs above. The first four pictures are from the selected **c4d5866b** build; the buy-card and static-intro pictures retain their earlier checkpoint identities. [All 24 captures, versions and checksums](docs/media/manifest.json)

## What works

- 5×5 reels, 15 implemented paylines, selectable stakes, Wild substitution and VS multiplier reels.
- Original VS animation/numerals, sequential duels, click acceleration and source-derived audio.
- Train's 10 free spins and sticky Wilds; Duel at Dawn's 10 free spins; Dead Man's Hand collection, respins and showdown rules.
- Original white/green bonus-buy cards: Train **80×**, Duel **200×**, Dead Man's Hand **400×**. Purchases use simulated credits and require confirmation.
- Fresh-zero startup with custom simulated-credit entry, Normal/Turbo play, finite/infinite autoplay, session history, quiet volume control and saved preferences. Credits/current rounds/history reset on reboot.

[The feature guide](docs/GAMEPLAY.md) explains controls, bonuses, more captures and the remaining visual gaps. The cabinet and HUD are fitted to the round display; touch control is not enabled.

## Published v0.2.5 device checks

The published **c4d5866b** app is **1,076,544 bytes**, built from code checkpoint **24846fe**, with full app readback verified. **345 host tests and 33 standalone tests pass.** Native checks cover fresh-zero boot, four-zero startup/header/amount formatting and clear credit entry, zero rejection, cancellation, exactly-once addition and a separate first wager. Five UI frames each match all **217,156** host-reference pixels; all nine captures pass source CRC/SHA. The wider HUD matches **9,797** reference pixels, and the real paid-spin capture preserves all **942** original green title pixels. [Current build](release/current.json) · [Native evidence](release/development-credit-start-v0.2.5.json)

Infinite autoplay completes Duel intro → all 10 free spins → Summary → the next paid Base spin; Summary-to-Base measured **1.352 seconds** in this run. With **sound on, music off, volume 1%**, 1,507 panel-motion intervals averaged about **35.40 FPS**; the 254-interval VS subset averaged **28.23 FPS**, worst **78.605 ms**. These samples do not establish a 30 FPS minimum, heavy-Train performance or optical acceptance.

Volume **1% → mute → 1%** and controlled fresh-zero reboot pass, with tested preferences retained. Startup BALANCE, credit-header BALANCE and the amount editor display **$0,000.00** at zero. Selected actions use green/neutral fill, a slim border and bold text. Wider balance/WIN fields retain 16px values. Menu remains on the small right button.

The source-fitted static Duel introduction is installed; mascot motion/fades remain unfinished. The startup/funding screen is a custom Phoenix-derived simulator interface. Original Wanted startup mascot/preloader presentation is still unfinished.

Still unfinished: original green-line/countup orchestration, animated bonus introductions and transitions, Train carriage/rails/focus, background lighting, broader sound synchronization, heavy-effect performance and optical/reference acceptance. Source-only prototypes are not presented as shipped features. [Reference coverage](docs/REFERENCE_COVERAGE.md) · [Screen inventory](docs/screens/MATRIX.md) · [Roadmap](ROADMAP.md)

## Mathematics

The original proprietary reel strips and probability distributions are unavailable. This simulator uses **provisional local weights** and does **not reproduce the original odds or RTP**. A 23-million-transaction audit measured Base return **104.7073%** and Train/Duel/Dead buy returns **14.3139% / 56.5300% / 202.0446%**. These are measured simulator results, not original-game claims. [Math audit and reproducible data](docs/MATH_AUDIT.md)

## Build and project details

```sh
cargo +stable test --locked --all-targets
cargo +stable run --release --bin preview -- base preview.ppm
```

The host tests use committed converted assets. Firmware builds still require a local ESP toolchain/linker configuration; a clean-clone firmware build is not yet verified. [Build, GitHub and current-release policy](docs/GITHUB.md) · [Release process](RELEASE_PROCESS.md)

Publication starts with the current development source; subsequent milestone releases remain scheduled for v0.2.10, v0.2.20, v0.2.30 and every tenth patch. v0.2.4 is a historical verified rollback baseline, not the latest development image. Use only firmware/assets explicitly matched in the current release record.

Original art, animation, fonts, audio and reference code excerpts come from the official game/demo version 1.75.1. [Attribution and asset scope](docs/ATTRIBUTION.md) · [Official game](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild)

# v0.2.15 startup and autoplay controls

Development update. Publication remains the v0.2.10 checkpoint; the next scheduled GitHub release is v0.2.20. The app-only install passed full envelope readback and two fresh mapped boot proofs. [Install summary](install.json). All 654 Rust tests / 112 executables and 43 Python checks passed. [Host summary](host-checks.json). Native UI acceptance was not collected before the subsequent same-row autoplay layout request.

## Startup

The original 1.75.1 client transitions from its preloader to a bonus overview, then opens the reels after a click. `SplashState.enter` has no funding condition. Casino funding is an operator integration, not an internal Hacksaw credit editor. The supplied [recording at 00:05](https://www.youtube.com/watch?v=3RrbmVQESEg&t=5s) shows the preloader; balance text alone does not establish a real-money session.

The native startup now initializes the panel before copying the large asset banks. The amplifier remains off during that copy. It displays the original embedded logo/backplate and source-positioned orange bar. Progress reflects completed bulk-bank bytes, with no invented five-second duration or extra confirmation. The source 300ms show threshold is retained; panel initialization already exceeds it. Real validation/setup can continue after the copy reaches 100%.

Next comes the original three-card landscape bonus overview. Square viewports follow the original landscape classification. Both normal button taps continue to the reels at zero funds. A large-button hold also continues without starting autoplay. Small-button hold retains direct settings access. A second, separate large tap on unfunded reels opens the local credit editor at four leading zeroes. Continuing never edits the credit draft, debits a wager or starts autoplay.

| Original loading artwork, native conversion | Original bonus overview, host renderer |
|---|---|
| ![Converted original loading screen](loader.png) | ![Host-rendered bonus overview](overview.png) |

## Autoplay status

The HUD gains the genuine `icon-autoplay2` outline, U+E90C from the original icon font. Enabled autoplay uses the genuine U+E90E stop symbol. Base play also shows `AUTO FOREVER`, a remaining finite count, or `END` for an already-started final round. The stop icon persists through enabled feature play. Original full-screen feature introductions still cover the HUD.

The control sits below the reels, within the existing native HUD transfer rectangle. Balance, bet and win positions and sizes remain unchanged. The large-button hold toggles autoplay; the Waveshare remains button-only. The compact placement and infinite-autoplay status wording are device adaptations.

| Infinite autoplay in Base | Infinite autoplay in Duel feature |
|---|---|
| ![Host-rendered Base autoplay control](autoplay.png) | ![Host-rendered Duel autoplay control](autoplay-duel.png) |

These are host UI inspection states, not physical screenshots, natural bonus outcomes or a gameplay recording.

## Fidelity and validation limits

The loader uses the original embedded PNGs. The overview uses the original splash atlas, English translations, Sancreek/Baloo glyph metrics, style configuration, layout anchors and settled camera-fit calculation. One uniform foreground scale of 0.9227947634556609 keeps its cards inside the round aperture. Background composition stays independent, as in the source.

CPU MSDF coverage, outline dilation and image resampling approximate original GPU filters; RGB565 is an explicit device conversion. The original 250ms overview camera-fit approach is not animated yet. No original GPU pixel-identity, full startup animation parity, physical optical acceptance or new 30 FPS result is claimed.

The two images share the existing checked LZ4/CRC codec with distinct `WFLDR001` and `WFOVR001` identities. They are embedded in the app; asset offsets and partitions do not move. The loader borrows the existing first framebuffer only before FramePool claims either allocation. Flash reads use the existing SRAM staging, and panel writes complete between reads. It adds no permanent PSRAM arena.

[Source functions](literal-source.json), [overview glyph geometry](overview-text.json), [camera fit](overview-camera.json), [round fit](round-fit.json), [asset hashes/conversion limits](provenance.json), [original icon-font provenance](autoplay-source.json), [unchanged mathematics gate](math-unchanged.json).

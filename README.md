# Wanted round — Rust Waveshare port

Offline recreation of **Wanted Dead or a Wild**, for the ESP32-S3 Waveshare ESP32-S3-Touch-AMOLED-1.75C (466×466 round AMOLED, 8 MB PSRAM, 32 MB flash). All game logic, rendering, input handling, save records, and audio mixing are Rust. The CO5300 and ES8311 board support is adapted from the user's existing tested Rust board drivers; this is a fresh game engine and application.

## Play

Volume defaults to 10%, startup volume is capped at 10%, and the codec output gain is reduced. USB commands `m` mute immediately, `v` selects 10%, and `-` / `+` adjust by two points.

- Large left tap: spin, stop reels early, skip an award, or continue a bonus screen. In menus it selects.
- Small right tap or hold: open the menu directly on Volume. In menus right tap advances, right hold returns.
- Large left hold in the game: toggle continuous autoplay. Infinite mode clears stop limits and has no run-count limit; finite counts remain available in the menu. Turbo is available in the menu.
- On the Volume row, left taps lower by 1% down to mute; holding left raises by 1%. Your chosen low volume is saved.
- Both buttons held two seconds: restart. Game state resumes from flash.
- Bonus buys use simulated credits: Train 80×, Duel 200×, Dead Man's Hand 400×.
- Autoplay defaults to INFINITE. Finite counts and stake-based loss/single-win limits remain selectable. Hold left on its menu row to change the count; a new infinite run clears old limits. Active autoplay stops on reboot.

The complete original wooden cabinet, logo, and reel backdrop are scaled together and moved upward to fill the round screen. Its 5×5 grid is 305×275 pixels, with 61×55 cells; the original cell ratio is preserved within integer-pixel rounding. All four cabinet variants retain their opaque wooden outlines inside the display. Balance, bet, win/total win, and free spins sit beneath the cabinet in the original interface font, grouped inward to fit the lower cap. See `assets/round-layout.json` and `assets/cabinet-fit-validation.json`.

## Implemented rules

5×5 grid; all 15 reference payline routes; the reference symbol payouts; wild substitution; conditional VS expansion; 2×–100× multipliers that add across winning reels; three matching scatter triggers; 10-spin Duel at Dawn; 10-spin Train with sticky wilds; Dead Man's Hand collection respins resetting to three and then three showdown spins; bonus buys; 12,500× whole-round cap; turbo; autoplay; history; sound/music/volume/brightness controls; versioned CRC-protected wear-levelled resume records.

Reference art, fonts, and 38 mono audio clips are converted from the official public demo assets. All 415 original regular-symbol win frames are retained in a compressed palette/RLE atlas with the original 35 FPS timeline. Static icons use the original 350×350 trim canvas projected through the client's actual texture/world/cell dimensions, with a 64×64 runtime cache. Win effects retain a 96×96 canvas at the same scale, so their authored overflow is not squeezed into individual cells. The lower HUD uses the original HacksawUI regular/bold typefaces and icomoon menu glyph. The renderer and animation choreography are being reconstructed for this hardware. **This is not yet a complete animation-for-animation reproduction. The original proprietary outcome probabilities/reel weights are unavailable, so the simulator's RNG weights are explicitly provisional; its RTP is not the original game's RTP.** Touch control is not yet enabled; both physical buttons work.

Reference: https://www.hacksawgaming.com/games/wanted-dead-or-a-wild and its official demo version 1.75.1. See `assets/manifest.json` for the converted asset inventory.

## Measured device state

v0.2.2 is installed and hash-verified. An extended autoplay test continued from a saved Train intro through all ten free spins and its summary into base spins, then stopped on command. It recorded 1,562 steady reel-display intervals: 27.502 ms average (36.36 FPS), 33.708 ms worst, with zero audio underruns. Full/scene-change transfers are excluded; this is not a guaranteed 30 FPS minimum for every frame. The menu/volume path preserved the user's current 3% setting. See `release/verification.json` and `release/device-timing.log`. User feedback after installation requested larger HUD numbers; that refinement is next.

Normal/turbo reels now use the authored original start, cruise and elastic-stop curves. `assets/reel-motion-offline-policy.json` explicitly identifies the local result-readiness and whole-symbol stop schedule; original network-dependent total-spin timing is not claimed. Full original VS and bonus cinematic playback remain in progress.

## Build and validation

`cargo +stable test` tests the independent no_std engine on the host. `cargo +stable run --release --bin preview -- base preview.ppm` renders the same Rust canvas used on the device; use `duel`, `train`, `dead`, or `menu` for other views.

`python3 tools/build.py` builds the bare-metal Xtensa firmware using the installed `roulette-esp` Rust toolchain and converts its ELF with esptool. The firmware configuration currently points to the user's local offline SDK vendor cache. On another machine install the ESP Rust toolchain, change `rust-toolchain.toml` to its toolchain name, set the linker path, and remove the source replacement in `.cargo/config.toml` to use crates.io. The ESP32-S3 HAL patch is included. `ESP_PYTHON` and `ESPTOOL_PY` override the local build helpers.

The asset builder expects the original source assets downloaded into the recorded browser bundle plus `work/reference`; the generated `wanted-assets.bin` is included, so rebuilding firmware does not require downloading or repacking assets.

## Flash layout and recovery

The added app lives at `0xef0000`, assets at `0x800000`, and save records at `0xd60000`. The old Phoenix app slot is replaced by the asset/save partitions with the user’s authorization; the other existing entries retain their offsets. The ROM flash driver has a 24-bit address limit, so all active application data remains below 16 MB. Initial installation adds those entries and boots the new OTA slot. Update only the app for code-only changes; update the asset image whenever generated asset offsets change. Never erase the entire chip for an update.

The full 32 MB pre-install backup is retained in the project's `work/device-before-wanted.bin`; SHA256 `480ce9c08481c7edfafbbe3b081c11f4a13d338950abe33f2e95bcdf1b5f75e7`. `release/boot-casino.bin` selects the existing factory casino launcher when written at `0x10d000`. `release/boot-wanted.bin` selects Wanted using the new two-OTA partition table. These selection files are specific to this verified device layout.

This is a private recreation; no public deployment or release has been made.

## Development and releases

The first 25 planned updates are in [ROADMAP.md](ROADMAP.md); they are an initial planning window, not a limit. The full-fidelity goal remains open beyond v0.2.26. GitHub uploads begin at v0.2.10 and repeat every tenth patch version. Local Git history, host CI, and a validation/release process are prepared; no GitHub upload has been made. See [RELEASE_PROCESS.md](RELEASE_PROCESS.md).

[assets/fidelity.json](assets/fidelity.json) distinguishes reference-derived material, hardware adaptations, and known gaps. The frame rate and flash verification for an installed build do not establish visual or mathematical equivalence with the original game.

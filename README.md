# Wanted round — Rust Waveshare port

Offline recreation of **Wanted Dead or a Wild**, for the ESP32-S3 Waveshare ESP32-S3-Touch-AMOLED-1.75C (466×466 round AMOLED, 8 MB PSRAM, 32 MB flash). All game logic, rendering, input handling, save records, and audio mixing are Rust. The CO5300 and ES8311 board support is adapted from the user's existing tested Rust board drivers; this is a fresh game engine and application.

## Play

**v0.2.5 remains unfinished development.** It adds the original animated sticky WILD art and sound, compatible visual-clock saves, the observed $8/$25 stakes, and the full round WIN after bonus exit. Current source corrects Train’s separate sticky/moving backing, settled-tile and sticky camera-depth order, stencil behavior and effect transfers. Quiet regular-game and heavy Train c4 checks pass; heavy performance remains below target and reference graphics acceptance remains open. Full green-payline/countup sequencing, bonus cinematics and background lighting are still being connected. The [graphics checkpoint](release/development-source-layers-v0.2.5.json) records that correction; [earlier development evidence](release/development-v0.2.5.json) remains historical. The last completed, frozen verification milestone is [v0.2.4](release/verification-v0.2.4.json); the full-fidelity goal remains active.

The earlier audio-service development checkpoint serviced audio between sticky draws. It passes 254 host checks and the repeated four-case muted diagnostic with zero audio underruns, versus two before, without changing pixels, clocks or saved settings. Regular quiet Train checks and four full framebuffer CRC captures also pass. Heavy 25-glow playback remains about 16.6 FPS. See [latest audio-update evidence](release/development-audio-poll-v0.2.5.json).

Volume defaults to 10%, startup volume is capped at 10%, and the codec output gain is reduced. USB commands `m` mute immediately, `v` selects 10%, and `-` / `+` adjust by two points.

- Large left tap in the game: spin, stop reels early, skip an award, or continue a bonus screen. In the Menu, left selects the highlighted item.
- Small right tap or hold in the game: open the Menu directly on Volume. In the Menu, right tap advances and right hold returns to the game.
- Large left hold in the game: toggle continuous autoplay. Infinite mode clears stop limits and has no run-count limit; finite counts remain available in the menu. Turbo is available in the menu.
- During a VS duel, left tap accelerates the current animation while preserving its progress; it does not skip the whole sequence. Each subsequent duel selects its own starting speed. Five-duel sequences initially run at normal speed even when Turbo is enabled.
- Select the Volume row with left to open its editor; entering does not change the saved level. In the editor, left tap or hold lowers by 1% down to mute, right tap raises by 1%, and right hold returns to the Menu without changing the level. The editor shows a large percentage and the button directions. Your chosen low volume is saved.
- Both buttons held two seconds: restart. Game state resumes from flash.
- Bonus buys use simulated credits: Train 80×, Duel 200×, Dead Man's Hand 400×.
- Autoplay defaults to INFINITE. Finite counts and stake-based loss/single-win limits remain selectable. Hold left on its menu row to change the count; a new infinite run clears old limits. Active autoplay stops on reboot.

The original Base wooden cabinet and logo are fitted to the round screen. Its 5×5 grid is 305×275 pixels, with 61×55 cells; the original cell ratio is preserved within integer rounding. Train uses its blue scene and a separate carriage/rails assembly rather than the Base wooden border. That assembly is still missing from the installed build. See `assets/round-layout.json` and `assets/cabinet-fit-validation.json`.

The v0.2.3 footer keeps the original HacksawUI typefaces and colors, with larger 16px bold amounts and 9px regular labels. Adaptive field widths keep all selectable bet amounts and ordinary balances/wins at full size; longer monetary values fit within their own field. FREE SPINS moves to a separate centered badge below the amounts. These size and position changes are intentional, user-authorized adaptations for readability on the round display; the cabinet and reels stay unchanged.

## Implemented rules

5×5 grid; 15 implemented payline routes; the implemented symbol payout table (full numeric parity remains unverified); wild substitution; conditional VS expansion; 2×–100× multipliers that add across winning reels; three matching scatter triggers; 10-spin Duel at Dawn; 10-spin Train with sticky wilds; Dead Man's Hand collection respins resetting to three and then three showdown spins; bonus buys; 12,500× whole-round cap; turbo; autoplay; history; sound/music/volume/brightness controls; versioned CRC-protected wear-levelled resume records.

Reference art, fonts, and 38 mono audio clips are converted from the official public demo assets. All 415 original regular-symbol win frames are retained in a compressed palette/RLE atlas with the original 35 FPS timeline. Static icons use the original 350×350 trim canvas projected through the client's actual texture/world/cell dimensions, with a 64×64 runtime cache. Win effects retain a 96×96 canvas at the same scale, so their authored overflow is not squeezed into individual cells. The lower HUD uses the original HacksawUI regular/bold typefaces and icomoon menu glyph. The renderer and animation choreography are being reconstructed for this hardware. **This is not yet a complete animation-for-animation reproduction. The original proprietary outcome probabilities/reel weights are unavailable, so the simulator's RNG weights are explicitly provisional; its RTP is not the original game's RTP.** Touch control is not yet enabled; both physical buttons work.

The verified v0.2.4 baseline integrates all ten original VS row/winner-side variants, full-grid body overscan, genuine multiplier textures and attachment transforms, source draw order/blending, sequential choreography, held final poses, cleanup fades, and VS audio events. It keeps landed symbols beneath transparent animation pixels and evaluates expanded wilds separately for payouts. Body animation uses 35 FPS samples with palette/RGB565 color and binary alpha; numeric layers use RGB565+A8 textures and quantized affine metadata. These conversions preserve source material and behavior, but do not reproduce the original GPU pixels exactly. The offline generator still uses provisional outcome weights and one action per VS column in local left-to-right order; the original server's action ordering is not known. Train, Duel, and Dead Man bonus presentation beyond the integrated VS/sticky effects remains incomplete. Train also needs its persistent animated car body and rails; the source Train overlay deliberately does not use the Base wooden frame.

Reference: https://www.hacksawgaming.com/games/wanted-dead-or-a-wild and its official demo version 1.75.1. See `assets/manifest.json` for the converted asset inventory.

The [23-million-transaction math audit](docs/MATH_AUDIT.md) measures the actual
unchanged Rust engine, including complete bonuses and buy costs. Base returns
104.7073%; the three buys return 14.3139%, 56.5300%, and 202.0446% respectively.
These are material gaps from the original probability model. The report includes
batch confidence intervals, reproducible tooling, accounting checks, primary
research and unavailable original inputs. No probability retuning was performed.

The latest installed development app corrects the original Reel translation and adds the genuine white/green bonus-buy card with live bet controls and separate confirmation. Full app and icon-bank readbacks pass. Three real spinning captures preserve all 942 original green-letter pixels on both exchange buffers; all three icon crops match independent source-PNG goldens. Quiet menu open/arm/cancel checks leave credits unchanged, with volume 1%, music/sound enabled and zero software audio/VS/FX/clock errors. The short 279-interval Base sample averages 29,010 µs (34.471 FPS), worst 54.105 ms; this does not establish a frame minimum, heavy Train performance or optical tear-free output. See [installed title/card verification](release/development-title-card-v0.2.5.json).

The static Duel introductory draft uses genuine resources, but its oversized VS emblem and independently placed text failed proportion review. Its art was deliberately withheld from the device; the old placeholder remains. Correct source-relative fitting, mascot motion and fades are unfinished. The [earlier candidate record](release/development-feature-screens-v0.2.5.json) preserves its pre-install status and source checks; it is not a claim that the draft splash was installed.

## Measured device state

The earlier c4 checkpoint passes 253 host checks, 33 standalone checks and compare-only source probes. Quiet regular-game QA passes normal/Turbo/five-VS playback, tap acceleration, infinite autoplay/manual stop and Volume 1%→0%→1%. Expanded-effect motion averages 33.68 FPS over 1,919 intervals; the cumulative VS sample averages 28.91 FPS over 846 intervals, with a 102.013 ms worst interval.

The earlier c4 Train cases average 36.066 FPS for one glow (183 intervals) and 16.486 FPS for 25 synchronized glows (85 intervals); the 103.156 ms heavy-run worst interval includes a case transition. Four complete frame captures match the converted-source CRCs, and 4,044 changed pixels outside the old grid confirm expanded effect output. A short two-free-spin run reaches Summary then Base, with QA exit, infinite autoplay and manual stop working. The device checks report zero software audio underruns, FX/clock errors and animation-only save writes. Heavy Train remains below the 30 FPS target; original GPU and optical/reference acceptance remain open. Earlier [development diagnostics](release/development-v0.2.5.json) are historical, and the slower native SIMD trial remains excluded from the regular game.

The completed v0.2.4 baseline passed full app SHA-256 readback. All 167 host/standalone checks passed. Normal/Turbo/five-VS panel-completion averages were 31.74 / 31.58 / 31.38 FPS; the Turbo sample contains only 25 intervals. The broader motion run averaged 35.54 FPS over 1,981 intervals with zero audio underruns, zero VS decoder errors, music enabled and the user's 1% volume preserved. The worst recorded interval was 100.382 ms: heavy numeric poses and cache/phase boundaries still need work. Full/scene transfers and USB snapshots are excluded. See [release/verification.json](release/verification.json) and [release/device-checks-v0.2.4.json](release/device-checks-v0.2.4.json).

Controlled USB hard resets exercised saved sequence entry, a later settings checkpoint, and award recovery without a second stake or duplicate payout. This is not brownout/power-loss endurance coverage. Optical tearing and physical/reference audio acceptance remain open.

The startup display probe recorded 32 TE cycles: 16.876 ms average period (about 59.26 Hz), 0.627 ms average blank pulse, and 15 µs maximum polling gap. It ran on a black frame with the amplifier muted, then disabled TE again. This measurement does not establish tear-free playback. The previous Train-intro→10-free-spins→summary→base autoplay test remains in `release/verification-v0.2.2.json`.

The HUD has 16px bold values, 9px labels, adaptive amount fields, and a centered FREE SPINS badge. Original Dead counter glyphs and source-derived labels/positions replace the temporary banner that overlapped the logo. These readability and control adaptations were explicitly requested.

Normal/turbo reels now use the authored original start, cruise and elastic-stop curves. `assets/reel-motion-offline-policy.json` explicitly identifies the local result-readiness and whole-symbol stop schedule; original network-dependent total-spin timing is not claimed.

Independent checks cover all 1,300 VS body blocks, 1,640 timeline samples, 26 numeral textures and 80 source-derived numeric composites, plus 1,390 frozen full-composite checks and 360 complete underlay/occlusion comparisons. These checks establish the declared target conversions; they do not establish original GPU pixel identity or complete presentation parity.

## Build and validation

`cargo +stable test` tests the independent no_std engine on the host. Host CI is also configured to use Node 24 to compare the portable scene/lifecycle, native backing/sticky order and WinGroups source fixtures without rewriting their baselines. WinGroups matches 250 original-function replay cases, but its native outcome adapter and gameplay countup connection remain unfinished. `cargo +stable run --release --bin preview -- base preview.ppm` renders the same Rust canvas used on the device; use `duel`, `train`, `dead`, or `menu` for other views.

`python3 tools/build.py` builds the bare-metal Xtensa firmware using the installed `roulette-esp` Rust toolchain and converts its ELF with esptool. The firmware configuration currently points to the user's local offline SDK vendor cache. On another machine install the ESP Rust toolchain, change `rust-toolchain.toml` to its toolchain name, set the linker path, and remove the source replacement in `.cargo/config.toml` to use crates.io. The ESP32-S3 HAL patch is included. `ESP_PYTHON` and `ESPTOOL_PY` override the local build helpers.

The asset builder expects the original source assets downloaded into the recorded browser bundle plus `work/reference`; the generated `wanted-assets.bin` and `assets/vs` packs are included, so rebuilding firmware does not require downloading or repacking assets.

The v0.2.4 panel path keeps one native address window and streams whole-row RAMWRC strips through two 4 KB SRAM DMA buffers. Host checks verify packing, bounds, and ownership; measured device cadence is above. Exact background-copy, native-sprite, circle-mask and completed-overlay optimizations retain frozen pixel comparisons. Optical tearing is still unverified.

## Flash layout and recovery

The added app lives at `0xef0000`, base assets at `0x800000`, and save records at `0xd60000`. The old Phoenix app slot is replaced by the asset/save partitions with the user’s authorization; the other existing entries retain their offsets. The ordinary ROM flash path has a 24-bit address limit. The v0.2.4 source adds a separate four-byte cached reader with SRAM staging for VS data above 16 MB: its header is at `0x1000000`, body at `0x1001000`, metadata at `0x1c89000`, and numeral textures at `0x1c9b000`. See [assets/vs/manifest.json](assets/vs/manifest.json). The installed layout has matching partition, VS data, and application images; all changed regions were independently read back and verified. Subsequent code-only updates can replace just the app when their asset layout is unchanged. Never erase the entire chip for an update.

The full 32 MB pre-install backup is retained in the project's `work/device-before-wanted.bin`; SHA256 `480ce9c08481c7edfafbbe3b081c11f4a13d338950abe33f2e95bcdf1b5f75e7`. `release/boot-casino.bin` selects the existing factory casino launcher when written at `0x10d000`. `release/boot-wanted.bin` selects Wanted using the new two-OTA partition table. These selection files are specific to this verified device layout.

This is a private recreation; no public deployment or release has been made.

## Development and releases

The first 25 planned updates are in [ROADMAP.md](ROADMAP.md); they are an initial planning window, not a limit. The full-fidelity goal remains open beyond v0.2.26. GitHub uploads begin at v0.2.10 and repeat every tenth patch version. Local Git history, host CI, and a validation/release process are prepared; no GitHub upload has been made. See [RELEASE_PROCESS.md](RELEASE_PROCESS.md).

[assets/fidelity.json](assets/fidelity.json) distinguishes reference-derived material, hardware adaptations, and known gaps. The frame rate and flash verification for an installed build do not establish visual or mathematical equivalence with the original game.

The [full-screen reference inventory](docs/screens/MATRIX.md) covers 54 surfaces across all 17 original state classes. It separates the installed title/card fixes, incomplete native screens, withheld splash draft and source-only prototypes.

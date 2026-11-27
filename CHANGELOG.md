# Changelog

Completed versions record verified work. An explicitly marked in-progress entry may describe implemented source changes while identifying outstanding validation. Planned versions are in [ROADMAP.md](ROADMAP.md).

## v0.2.5 — development, incomplete

Latest title/card update installed; splash work remains unfinished:

The candidate passed 287 host checks, 33 standalone checks and 16 appendix-guard checks. The 1,066,256-byte app and 71,531-byte bonus-icon bank are now installed/readback verified. Three real spin captures preserve 942 green-letter pixels on both exchange buffers; all three icon crops match their source-PNG goldens. Menu open/arm/cancel does not debit credits; volume 1%, sound/music and zero software error counters are preserved. The static Duel draft is deliberately NOT installed after its proportions failed review. See [current device evidence](release/development-title-card-v0.2.5.json).

- Correct the omitted original Reel translation, including its followed moving stencil, source-body/cache placement and effect transfer bounds. Preserve the original cabinet placement and repaint the adapted HUD foreground where effect restoration overlaps it.
- Add the original bonus-buy icons and white/green card, live bet/pricing controls, explicit single-debit confirmation and cancellation/reboot safeguards. Keep the art in a checked external appendix rather than exceeding the app slot.
- Prepared a static Duel introductory draft from the original background, correct mascot pose, VS emblem, font atlases, wording and palette. Independent review found an oversized VS emblem and arbitrary spacing; the draft remains uninstalled while source-relative fitting, mascot animation and transition choreography are corrected.
- Audit 23 million complete paid transactions through the actual public Rust engine. Measured Base RTP 104.7073%; Train/Duel/Dead buys 14.3139%/56.5300%/202.0446%. Publish reproducible results, 95% batch intervals and original-math gaps in [the math audit](docs/MATH_AUDIT.md). No odds were retuned.

- Integrated the genuine 25-frame, 30 FPS sticky WILD glow with its source delay, per-cell clocks and original sound cue. Corrected Train to retain a separate stationary sticky over the still-moving visible backing, including its static foreground during the animation delay. Removed the unmatched gold sticky-cell border.
- Service streaming audio after each sticky draw or static fallback. In the repeated four-case, 8.16-second muted device diagnostic, software audio underruns dropped from two to zero while preserving the real game state and settings. Host checks verify identical pixels, saved clocks and draw order with 25 staggered/pending cells and an absent optional pack.
- Applied the source camera/alpha-pass order: audited equal-stage cells draw bottom-right first, top-left last. Settled tiles and retained Train stickies follow the source null-stencil path; moving backings retain their spin window. Expanded background restoration and panel effect transfers to preserve the authored overflow and prevent trails. Quiet regular-game and heavy Train device checks pass for the c4 candidate; original GPU/optical acceptance and the heavy-effects performance target remain open.
- Added the client-side WinGroups presentation transform with 250 cases replayed through the literal original grouping function. Grouping preserves source masks, amounts, first-event metadata and multiplier-array semantics; the native outcome adapter and gameplay countup connection remain unfinished.
- Added Node 24 compare-only CI checks for scene order, native backing/sticky order and original WinGroups fixtures. These fail on mismatches without regenerating the source baselines.
- Added compatible compact visual-clock persistence without animation-only flash writes. Full original win sequencing, green paylines and countups are still being integrated.
- Added the observed $8/$25 stakes with amount-based save migration, preserving legacy bet indices. Returning from a bonus now retains the full round WIN without settling credits twice.
- Added exact cached RGBA compositing and an internal-memory staging pass. Earlier performance diagnostics are retained in the development evidence; they predate the corrected scene composition and do not establish its frame rate. The slower native eight-pixel SIMD trial remains excluded from the regular game. A consistent 30 FPS heavy-effects rate is not established.
- Freed434,304 usable PSRAM bytes by pinning a completed display frame for USB captures; the other frame continues rendering. Device captures matched full source CRCs while music/animation continued. Fixed USB header framing through the same bounded nonblocking stream.
- Verified the original two countup fonts, source formatting/geometry and controller traces; installed and read back their lossless flash payload separately. Full gameplay countups are not active yet.

Current c4 validation passes 253 host checks, 33 standalone checks and the compare-only source probes. Quiet regular-game QA covers normal/Turbo/five-VS playback, tap acceleration, infinite autoplay/manual stop and Volume 1%→0%→1%. With expanded effect transfers, 1,919 motion intervals average 29,690 µs (33.68 FPS); the cumulative 846-interval VS sample averages 34,592 µs (28.91 FPS), with a 102.013 ms worst interval.

The current one-glow Train case averages 36.066 FPS over 183 intervals; 25 synchronized glows average 16.486 FPS over 85 intervals. The heavy run’s 103.156 ms worst interval includes a case transition. Four full 434,312-byte captures match the converted-source frame CRCs; 4,044 changed pixels outside the old grid confirm expanded effect output. The short two-free-spin path reaches Summary then Base, and hold-left exits QA into infinite autoplay with manual stop working. The device checks report zero software audio underruns, FX/clock errors and animation-only save writes. Heavy Train remains below the 30 FPS target. Earlier controlled restarts preserve pending/active sticky snapshots and engine delta without a second bonus debit. Original GPU pixel identity, physical tearing/reference audio acceptance and the full game presentation remain open.

The latest regular build includes the audio service change and passes 254 host checks. Its quiet Train/autoplay/Summary→Base checks pass with four complete CRC-matched captures and zero audio/FX/clock errors. One glow averages 36.561 FPS over 190 intervals; 25 synchronized glows average 16.579 FPS over 84 intervals. These short measurements do not establish a speed improvement or the 30 FPS heavy target. The temporary diagnostic is removed; normal firmware is installed with full app readback. See [latest audio-update evidence](release/development-audio-poll-v0.2.5.json).

The source and device work remain in progress. The older [source-only checkpoint](release/source-checkpoint-v0.2.5.json) records an earlier172-test state, not the current installed development build.

## v0.2.4 — installed and device-tested

- Integrated all ten original VS body variants, 1,300 unique body blocks with 1,640 timeline samples, and 26 genuine multiplier textures. Retained authored full-grid overscan, row/side selection, numeric transforms, color, blend modes, and draw order.
- Added sequential duel choreography, source normal/Turbo/click-acceleration behavior, held final poses through award/idle, and cleanup fading during the next spin. Landed visual symbols remain beneath transparent overlays; expanded-wild evaluation remains separate.
- Integrated source VS audio events, delays, cancellation, and cleanup. Preserved the user's saved 1% volume, reduced codec gain, sound and music settings.
- Added compatible `VSDUEL01` resume state for source rows, cosmetic winner sides, action progress, speed, and presentation RNG. Animation-only progress does not write flash; restart replays the saved entry or a later settings checkpoint. Startup clocks are rebased after asset initialization, and failed journal writes remain pending for retry.
- Installed and independently read back the upper-flash VS header/body/metadata/glyphs and matching partition table. Added checked four-byte cached reads with SRAM staging and bounded body/glyph caches.
- Streamed each panel rectangle through one native address window and two 4 KB SRAM DMA buffers using RAMWRC. Optimized native sprite reads, RGB565 background copying, circle masking, and completed-VS compositing. Background/symbol work is omitted only where cached original artwork provably covers it.
- Added 1,390 frozen pre-optimization full-composite comparisons, 360 complete underlay/occlusion comparisons, all-color/alignment sprite checks, and panel-stream ownership/packing coverage. Recorded vendored HAL/storage licenses and patch provenance.

All **167 checks** passed (141 host and 26 standalone). The final 980,320-byte app was flashed and independently read back. Actual panel-completion averages were **31.74 FPS** for one normal VS, **31.58 FPS** for one Turbo VS (25 intervals), and **31.38 FPS** over 724 intervals in the five-VS sequence. The broader motion run averaged **35.54 FPS** over 1,981 intervals, with zero audio underruns or VS decoder errors. The worst interval was **100.382 ms**; heavy numeric poses and cache/phase boundaries still require work. Full/scene transfers and USB snapshots are excluded from these rates.

Controlled hard-reset tests verify entry/settings checkpoints, no second stake, and no duplicate payout; they are not brownout/power-loss endurance tests. Optical tearing, physical audio acceptance, other bonus cinematics, lighting and original win presentation remain open. Body samples use 35 FPS palette/RGB565 and binary alpha; numeric textures use RGB565+A8 and quantized affine metadata. Original GPU pixel identity and proprietary outcome probabilities are not established. See [release/verification-v0.2.4.json](release/verification-v0.2.4.json).

## v0.2.3 — installed and device-tested

- Enlarged footer amounts to 16px bold and labels to 9px regular while retaining the original HacksawUI faces, colors, dollar formatting, and menu glyph. Adaptive widths preserve native-size ordinary amounts and all selectable bets; larger values remain confined to their own field.
- Moved FREE SPINS to a separate inward badge, leaving more space for WIN/TOTAL WIN. These readability changes were explicitly requested by the user; cabinet/reel geometry is unchanged.
- Added a dedicated Volume editor with a 32px percentage. Selecting Volume preserves the saved level; left tap/hold lowers 1%, right tap raises 1%, and right hold returns to the Menu without also raising the level. Quiet startup/default handling and save format remain unchanged.
- Integrated button-chord consumption so releasing both buttons cannot leak a tap or hold across screens; the existing debounce/hold/reset timing is retained and covered by 12 host tests.
- Measured 32 display TE cycles at startup: 16.876 ms average period, 0.627 ms average high pulse, and 15 µs maximum polling gap. The amplifier stayed muted during measurement; TE was disabled before gameplay. Synchronization and refresh settings are unchanged.
- Removed the temporary bonus banner that overlapped the original logo. Restored authentic Dead Man counter labels, digits, and source-derived positions, checked against independently generated source-pixel goldens.

All 122 host and standalone checks passed. Both flash images passed device hash verification. Device Volume controls preserved the current 1% setting; an autoplay run with music enabled averaged 37.35 FPS over 654 steady reel intervals, with a 30.952 ms worst interval and zero audio underruns. User readability and optical tearing feedback remain open. See `release/verification-v0.2.3.json`.

## v0.2.2 — installed and device-tested

- Replaced the placeholder gold frame and checkerboard with the original cabinet, logo, and mode-specific reel backdrop.
- Fitted the entire cabinet outline to the circle, moving it upward and enlarging the grid to 305×275 with reference-derived 61×55 cell proportions.
- Corrected static and winning-symbol scale using the original client's texture/world/cell dimensions. Retained all 415 original win frames and expanded their effect canvas.
- Fixed independently reproduced horizontal cuts through rolling symbols by drawing continuous strips, including proper sticky-wild protection.
- Reconstructed the compact footer using the original HacksawUI typefaces, menu glyph, labels, colors, and feature counters.
- Added 20 original audio effects and a bounded multi-voice mixer, with phase cleanup and complete cue-queue delivery. Preserved reduced hardware gain and quiet volume controls.
- Added continuous autoplay, cleared legacy run limits for infinite sessions, corrected the reference ready delay, and removed bonus-screen waits for manual input during autoplay. Active autoplay remains stopped after reboot.
- Prepared local Git history, host CI, a fidelity record, and the release process. First GitHub upload remains v0.2.10, then every tenth patch.

Both flash images passed device hash verification. All 94 host/panel checks passed. The extended Train-to-base autoplay run averaged 36.36 FPS over 1,562 steady reel intervals, with zero audio underruns; the worst interval was 33.708 ms. User feedback requested larger HUD values for the next update. Full VS/bonus cinematic playback, background lighting/transitions, and the original outcome probabilities are not established by this update.

## v0.2.1 — previous installed baseline

- Added the original normal/turbo reel start, cruise, stagger, and bounce curves, with explicit local offline stop scheduling.
- Recorded 338 steady base-game panel-completion intervals: 37.31 FPS average, 27.652 ms worst, with zero audio underruns. Scene changes were excluded.
- Verified the physical volume-menu path down to mute and restored the user's 2% setting.

# Roadmap

## Break checkpoint — v0.2.17

Published at the user’s explicit request before a pause, outside the usual tenth-patch schedule. Normal firmware and all showcase media are refreshed. See [current record](release/current.json), [changelog](CHANGELOG.md) and [resume handoff](docs/HANDOFF.md). The full-fidelity goal is incomplete. Resume with source-scene ownership/memory admission, measured native integration, remaining win/bonus/scenery/audio presentation, then optical/performance acceptance. Do not treat the scoped renderer benchmarks as live Game FPS.

GitHub checkpoints are **v0.2.10, v0.2.20, v0.2.30 and every tenth patch thereafter**. The initial v0.2.5 preview was an authorized exception. Each checkpoint updates source/firmware, README, feature/control guides, screenshots, animation previews, hashes, checks and known gaps. Preserve the repository's existing visibility. [Current record](release/current.json) · [Release process](RELEASE_PROCESS.md).

## Historical v0.2.10 checkpoint

The published checkpoint **v0.2.10** was installed:1,220,016 bytes, app SHA256`f3279996e21a3e4ce8970b0ea80168a9cc82272685d385f8901e3e070527877d`, OTA0 at`0x200000`. Full staged readback, two mapped boot proofs,478 host tests and40 standalone module checks pass. Native checks cover immediate first-press credit editing, a cryptographic paid spin, disabled diagnostics, visible Menu version, large-up/small-down and a fresh-zero reboot retaining the requested10%.

The checkpoint includes four genuine host gameplay GIFs totaling75 seconds and32 versioned native captures. Earlier v0.2.9/QA2 performance results keep their own identities. QA2 continued all three purchased bonuses into the next paid Base spin; its VS subset averaged27.86FPS and Duel/Dead used the unsupported ownership fallback. The final normal menu/volume image has not repeated a complete gameplay-cadence run. [Published checkpoint native evidence](release/development-v0.2.10.json) · [QA2 bonus conditions](docs/evidence/v0.2.10-bonus-continuation/README.md).

**Latest normal device build: v0.2.16**, 1,912,432 bytes, app SHA256 `70973fc220f9131158c8b7916b3e9a2b307ba17df0c5e1bbb32253b7dc45abed`. The original loader and three-card overview precede zero-credit reels; the original autoplay/stop icon sits beside WIN on the main HUD row. Saved preferences retain the 10% factory default. The v0.2.15 foundation passed 654 Rust tests/112 executables and 43 Python checks; v0.2.16 passed 73 focused Rust checks and native startup/HUD/real credit-entry/autoplay checks. These are not a sustained full-game 30 FPS or original-GPU fidelity proof. [Startup evidence](docs/evidence/v0.2.15-startup/README.md) · [Current normal HUD evidence](docs/evidence/v0.2.16-hud-row/README.md). Intermediate versions stay local; the next GitHub/media checkpoint is v0.2.20.

The experimental [artwork profile](docs/evidence/v0.2.16-artwork-profile/README.md) now matches all 25 original-shader preblend float frames and every pixel of the final decoded-RGBA8 symbol pass. The previous 20 one-channel errors are closed by measured triangle assembly/Y sorting and separately rounded LINEAR filtering. All 359 encoded-atlas frames remain exact on the host, and both corrected native symbol passes match every pixel. The latest [same-image blend comparison](docs/evidence/v0.2.16-artwork-composition/README.md) averages 441.85 ms versus 511.49 ms (13.62% less CPU time), preserving all original pixels across six runs. Exact alpha endpoints and conversion are adopted; the combined sampler remains diagnostic after only 0.43% extra savings. The earlier [page/normalization comparison](docs/evidence/v0.2.16-artwork-speed/README.md) retains its own 55.74% result and baseline. Runtime loading/eviction and asset admission remain open, and current CPU work is still above the 33.3 ms frame budget. Full scene/Game ownership, other compressed texture formats, eye-plane/rotation support, moving animation and complete-game native performance remain open. The earlier [native row experiment](docs/evidence/v0.2.16-native-rows/README.md) reduced an encoded-pass mean from 408.3 ms to 287.3 ms; it predates these corrections and is neither current artwork timing nor installed Game performance. The normal device build remains v0.2.16; this renderer is experimental.

Original countup/native win orchestration remains unfinished. Its earlier tentative v0.2.10 allocation moved while RNG integration, source ownership, startup controls and requested UI fixes were completed. Version numbers do not establish that a planned feature shipped.

The later [gather experiment](docs/evidence/v0.2.16-artwork-gather/README.md) stays diagnostic: grouping alone is slower; grouped reads with a last-page cache save only 0.57% against the same-image baseline. All six full frames and 21,715,600 separately checked native Float32 words match the original. The later row-output experiment is described below; full-game integration and 30 FPS are still open.

The [row-output prototype](docs/evidence/v0.2.16-row-output/README.md) measures 487.73 → 451.10 ms including RGB565 output (7.51% less time in one image). All four full outputs and both separate RGBA8 frames match. The row primitive API is adopted after 38 focused checks in each configuration; the fixed-scene compositor is not live Game. Exact normal v0.2.16 and saved 10% volume are restored. Next, address shader/sample cost and general row/asset ownership without changing original output.

The latest [narrowed-weight texture-over API](docs/evidence/v0.2.16-certified-filter32/README.md) uses 4.93% less CPU time in its own native image (444.64 → 422.74 ms including RGB565), with all eight outputs and four separate RGBA8 frames exact. The optional API is adopted after 39 focused checks in each configuration and a no_std S3 compile check; the original Float32 sampler remains unchanged. Exact normal v0.2.16 is restored at saved 10% volume. Next, measure remaining raster/mapping/source-read costs and connect general scene/asset ownership; live Game and 30 FPS remain open.

## Work order through v0.2.35

This is a provisional work order, not a promise of completion in a specific patch. Source findings, dependencies and actual device results may split or move tasks. Performance work continues throughout. All evidenced screens/transitions remain in scope; unavailable server configuration stays explicit.

| Version | Planned work |
|---|---|
|v0.2.11 — shipped locally|Retained reel/VS ownership through the checked feature transitions. This is historical; v0.2.16 is the latest normal build.|
|v0.2.12 — shipped locally|Balanced local probabilities with the 115M complete-paid-round audit. Original win-line/countup actor ports remain source-only integration.|
|v0.2.13 — shipped locally|Move the menu version to its upper-right corner. Complete original win presentation and source quick-stop remain open.|
|v0.2.14 — shipped locally|Add authentic WILD/free-spin tile sequences. Further world/camera/UV/shader/art/raster ports and performance trials remain experimental.|
|v0.2.15 — shipped locally|Original loader/progress and bonus overview, one tap to zero-credit reels, then direct custom-credit entry. Source camera-fit animation remains incomplete.|
|v0.2.16 — latest normal build|Original autoplay/stop icon beside WIN on the existing HUD row; retain readable money values and controls. Complete Duel choreography remains open.|
|v0.2.17|Continue the measured source renderer and Train carriage/rails/fog/focus integration; split work when native limits require.|
|v0.2.18|Complete Train introduction, scene entry and source animation/audio.|
|v0.2.19|Complete Train sticky gameplay/exit choreography and profile heavy glow loads.|
|**v0.2.20**|**Publish the regular checkpoint with matching README, firmware, guides, native captures and genuine animation previews; unfinished items remain labelled.**|
|v0.2.21|Implement the original Dead Man's Hand introduction and collection actors.|
|v0.2.22|Complete collection/respins/cards/counters presentation from source.|
|v0.2.23|Complete Showdown transition/gameplay/exit presentation.|
|v0.2.24|Complete feature totals/results and return-to-Base while retaining infinite autoplay policy.|
|v0.2.25|Implement original big-win tiers and their effects.|
|v0.2.26|Complete music/SFX layers, ducking and timing with reference listening.|
|v0.2.27|Match source background lighting, anticipation and focus effects.|
|v0.2.28|Improve remaining info/paytable/history presentation and round-screen readability without inventing unavailable source details.|
|v0.2.29|Extend original-source rules/math/accounting research; never present a local probability retune as the original model.|
|**v0.2.30**|**Publish the next regular source/firmware/documentation/media checkpoint and its actual evidence.**|
|v0.2.31|Run extended autoplay/control/fresh-reset/audio checks over complete feature loads.|
|v0.2.32|Optimize the measured slow phases toward30FPS+ while retaining worst-interval and audio evidence.|
|v0.2.33|Audit the full54-surface inventory against the reference, including transitions and visible gaps.|
|v0.2.34|Correct audit findings and verify reference listening/optical behavior on hardware.|
|v0.2.35|Broaden soak/regression coverage and update the remaining fidelity/portability work order.|

## Evidence and completion

Keep original-reference material, host renders, native framebuffers and forced diagnostics distinct. A forced stress case does not establish natural frequency, ordinary-play performance or complete fidelity. GIF source clock is not native FPS. Preserve historical media labels.

The current local model's measured returns are **97.2698% Base, 96.3030% Train buy, 96.6962% Duel buy and 96.7241% Dead buy**, from the independent 115M complete-paid-transaction audit. All four 99% batch upper confidence limits are below 100%. These are estimates for the disclosed local model, not original server probabilities, certified returns or an exact bound. Original weighted strips and joint distributions remain unavailable. [Current model and confidence limits](docs/MATH_BALANCE.md) · [Historical unbalanced audit](docs/MATH_AUDIT.md).

Source proofs and prototypes are starting points, not proof that a whole screen or transition is installed. Completion requires implemented behavior, relevant checks, device observations and reference comparison. Neither a tenth-version checkpoint nor v0.2.35 completes the full-fidelity goal by itself. Work continues for as many substantive updates as required, without a fixed completion version or date.

# v0.2.5 — development preview

Offline Rust port for the Waveshare ESP32-S3-Touch-AMOLED-1.75C. This is an unfinished development release.

- Fresh game and zero credits every boot; sound, music, volume, brightness and play preferences remain.
- One press opens custom-credit entry. Right moves focus; left edits/selects. Insert adds credits once without spinning; cancel leaves the balance unchanged.
- Startup and credit entry show zero as `$0,000.00` from the first screen, including the balance readouts. Funded balance formatting is unchanged. Credit entry keeps at least four integer digits visible. Selected Insert/Cancel has a green fill, slim dark outline, bold text and an action hint, without side arrows.
- Removed the noninteractive menu icon on the button-only HUD. Balance and win fields reclaim its width while retaining the original 16px typeface and the existing round-screen bounds. The right button still opens the menu.
- Volume uses 1% steps from 0–10%, then 10% steps above 10%. Startup is capped at 10%; device checks used 1%, sound on and music off.
- Infinite autoplay continues through bonus introductions, all free spins, results and the next paid spin. Manual stop remains available.
- Original cabinet/symbol/HUD resources, source-derived reel movement, original VS animations/audio, sticky Wilds, original bonus-buy cards and corrected static Duel introduction are included. The spinning reels no longer overwrite the audited green title pixels.

## Animated previews

Three silent GIFs show actual seeded play in the unchanged Rust engine: paid spins (12s), purchased Duel at Dawn (22s) and Train sticky Wilds (20s). They preserve the source clock and are encoded at 352×352 with a 255-color palette. These are host recordings, separate from native frame-rate evidence. [Watch the previews and feature guide](https://github.com/xberenguer/wanted-dead-or-a-wild/blob/v0.2.5/docs/GAMEPLAY.md).

## Verification

345 host tests and 33 standalone checks pass, alongside source-replay and cleanup checks. The firmware passed full SHA-256 readback. Native checks cover zero rejection/cancellation, additive insertion without a wager, quiet 1%→0%→1% controls, a complete Duel autoplay run of 10 free spins, and controlled USB reset to zero with preferences retained. 9 complete captures match their pinned transport CRCs; 5 UI frames match all 217,156 pixels of their host-rendered references. These funding screens are adaptations, not original casino forms.

Normal Duel QA panel-motion counters: 1507 intervals, 28246µs average, 78605µs worst. VS subset: 254 intervals, 35423µs average, 78605µs worst. Averages do not establish a 30 FPS minimum or optical tear-free output. Music was disabled; four pre-existing host warning categories remain.

App: **1,076,544 bytes**, SHA-256 `c4d5866babf401951c98cd4167b519e358a56f7ba7d8251f8cbf1880a0a28707`. Source/build/asset hashes and detailed conditions are in `current.json`.

## Limits and installation

Original probabilities are unavailable. The measured provisional engine returns 104.7073% for Base and 14.3139% / 56.5300% / 202.0446% for Train/Duel/Dead buys; these are simulator measurements, not original odds. Full ordinary-win countups, Train scenery, feature cinematics, lighting and broader sound choreography remain unfinished. Earlier heavy Train tests averaged about 16.6 FPS.

The attached app is for the already prepared 32 MB Waveshare layout at `0xef0000`, with the asset banks listed in `current.json`. It is not a clean-device installer; do not erase the whole chip. The generic local `wanted-waveshare.bin` remains the historical v0.2.4 rollback and is not this release's attachment.

The repository includes the gameplay guide, actual versioned framebuffer gallery, changelog, reference coverage and reproducible math audit.

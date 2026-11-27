# Changelog

Completed versions record verified work. An explicitly marked in-progress entry may describe implemented source changes while identifying outstanding validation. Planned versions are in [ROADMAP.md](ROADMAP.md).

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

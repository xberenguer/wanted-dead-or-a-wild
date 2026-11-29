# Break checkpoint — v0.2.18 corrections

The user requested menu/result corrections and a polished wrap-up before a break. The broader full-fidelity goal remains **incomplete and paused**. Do not resume experiments or flash another app without the user resuming work.

## Installed build

Normal 0.2.18 for Waveshare ESP32-S3-Touch-AMOLED-1.75C, 466×466, 32 MB flash/8 MB PSRAM. App 2,368,144 bytes at OTA0 `0x200000`, SHA256 `3befa08da6faf8c4ddfa0186bba5959b1abf78beb17149e0869bcee7af7d4b8f`; ELF SHA256 `0389a92b347ddf9f51b40665574fb22f0659c921e2b615bad444d7268512d56a`. Exact production source `9f3b9ac70282c2d2b605a705cc7183d3c742d26e`. Diagnostics off; primitive self-test on. Complete programming-envelope readback and protected-region checks passed. [Current facts](../release/current.json) · [Correction evidence](evidence/v0.2.18-menu-results/README.md).

Menu has the three bonus games plus Settings, always opening on the first game. Settings starts on Volume; child screens retain return context. All three feature results use the shared source-derived typography/digits, complete settled round countup and actual free-spin count. Original random flicker, complete fades/audio timing and CPU font/filter conversion remain gaps.

Startup remains genuine loader → original overview → zero-credit reels. Separate input opens `$0,000.00` credit entry. Version sits in the Menu corner. Large raises/small lowers volume, 1% steps through 10%, then 10%. Factory default 10%; saved mute/levels retained. Gameplay resets each boot; preferences remain.

## Checks and unresolved device run

686 host Rust tests/120 executables, 40 standalone firmware tests and 27 source/crypto/math/tool steps passed. The earlier unbounded host build ran out of disk; it is not counted as a pass. Final bounded retry completed, was archived and its cache removed.

Native public-button Menu/Settings, startup/credits and Train result/continuation passed. All217,156 Train result pixels matched the parameterized host renderer, and infinite auto resumed a paid Base spin. **The full native suite did not pass.** During the next Duel Ready→Spin transition autoplay changed from 65535 to 0; cause unresolved. Duel/Dead result/continuation still need a clean native check. The device disappeared from USB before retry. Preserve the failed raw run, not only the successful prefix.

The finally block restored saved 100% volume, sound on/music off, zero-credit Game and auto off. This was the observed saved preference, not a new default. A pending user question asks whether to leave10%, 1% or the saved level. If the user answers while disconnected, record it and apply it when hardware returns; do not claim an unapplied setting.

Twelve fresh native framebuffer captures show the completed prefix. Duel/Dead result images are explicitly host previews. Four regenerated silent continuous host GIFs total 73 seconds; Dead uses27–48seconds, Train22.5–40.5seconds. Recorder snapshot `5873ef471a84bcd6049c118ec5ab2c7c801eda00`. Host source-clock FPS is not device performance.

## Resume priorities

1. Reidentify the actual Waveshare and run the remaining clean native result/continuation checks. Keep physical buttons untouched during automated checks; investigate any reproduced autoplay stop before claiming all-mode native acceptance.
2. Integrate original scene/material/animation owners into live Game with explicit lifetimes, ordering and memory admission. Experimental source-renderer comparisons remain outside live Game.
3. Profile complete native motion, full/partial panel transfers, stack/PSRAM and audio together. Sustained 30 FPS and optical/audio acceptance remain unproved.
4. Finish ordinary win lines/countups, big-win tiers, mascot/fades, Train carriage/rails/focus, collection/Showdown cinematics, background transitions and audio timing.
5. Retain the balanced local weights and entropy unless deliberately revising them. Probability changes require new complete-paid-round calibration/validation audits. Original server odds remain unavailable; no certification claim.
6. Make native builds portable and verify a clean-device installer before broader hardware support. This release is app-only for an already prepared layout.

## Recovery and disk

Keep the exact current18 binary/ELF/build receipt and normal17 rollback pair. Generic `wanted-waveshare.bin` remains historical4 recovery. Preserve flash/journal backups, original assets and the pinned journal inspector. An ordinary update must extend the verified normal v0.2.18 programming envelope; the18 installation adapter expects17 and must not be rerun blindly.

Private work is in `work/menu-fix/`: firmware pair, install/QA scripts, failed native raw attempt, bounded test logs, source replays, media logs and the latest complete host executable archive. Its archive SHA256 is `0806076da1a1c5c5c8c52f1d3499fd19513d16f35cc51dc5e46549003e4aa022`. SDK and full host build caches have been removed after preserving artifacts. Do not rebuild unnecessarily. Retain at least10GiB free when safe cache cleanup can achieve it; the last reading was approximately6.9GiB. Leave no task-scoped build or device trial running during the break.

Normal upload cadence remains 0.2.20, 0.2.30 and every tenth patch;17/18 are explicit extra checkpoints. Update source, firmware facts, README, controls, native captures and genuine GIFs together, with pending checks clearly recorded.

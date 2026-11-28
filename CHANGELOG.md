# Changelog

## v0.2.10 — development candidate compiled, not released or installed

- Connect the pinned, privately namespaced Mbed TLS 3.6.7 AES-256 CTR-DRBG to Rust and the development firmware. Refresh entropy per drawing action and before feature-buy debits; wipe bounded action buffers and latch faults without a replay fallback. Keep settings/volume accessible when play stops after a fault. Review and correct S3 SAR activation, configuration readbacks and the RNG reader interval against Espressif's reference. Forced USB outcome diagnostics are off by default. Host primitive/bridge sanitizer tests and target linking pass; real-device qualification/installation remain pending. The installed device is still v0.2.9. [RNG scope](docs/RANDOMNESS.md)
- Route outcome selection through fallible injected-word APIs with whole-action Game/App commit on success. Fault injection preserves stakes, free-spin counts, pickups, bonus confirmations and autoplay state. Preserve deterministic host replay: 400 complete paid rounds match the retained pre-change library byte-for-byte. Twenty-one imported upstream C/header/license files match the official Mbed TLS tag after mechanical private-namespace/include changes; two local configuration headers have separate hashes. This does not establish physical entropy quality or original math parity.
- Calculate legacy reel travel only for visible moving fallback columns. Retained backings and stationary phases no longer calculate five unused trajectories per canvas draw. All 18 targeted tests pass, and 60 full host diagnostic frames match the pre-change library byte-for-byte. Native timing benefit remains unmeasured.
- Add a reproducible original-glyph host workload and record two rejected sampler experiments. Both preserved checked pixels, but neither improved host timing. The installed v0.2.9 firmware and production sampler remain unchanged. [Measurements and scope](docs/RENDER_PERFORMANCE.md)
- Original countup/native win orchestration and the GitHub checkpoint remain pending.
- Add all eleven original outer text scale/color recipes and literal queue/future behavior; 6,006 source-replayed states and event order pass. Add float RGBA font modulation preserving the authored bright pulse; twenty independent original-PNG CPU cases pass. Fourteen focused tests pass and the library typechecks for Xtensa. The live text actor and native win orchestration remain pending. [Scope](docs/TEXT_PRESENTATION.md)

## v0.2.9 — installed, native Base/VS continuation checked

- Integrate source-backed VS activation, callbacks, reset/disposal and same-registry next-spin ownership. Reject fresh seeding when prior VS ownership history is missing.
- Add coherent body/numeric translation and detached-child suppression, preserving default compositor pixels and cache boundaries.
- Twelve focused tests pass, including17 literal VS snapshots,12 quick-stop cases/49 snapshots,1390 frozen compositor cases and360 coverage cases. The actual firmware owner integration test passes; the complete suite passes444 host tests and40 standalone tests. [Scope](docs/VS_OWNERSHIP.md)
- Install the1,192,016-byte SDK image in existing OTA0 at0x200000, retaining v0.2.8 at0xef0000. Full staged readback and two fresh mapped-slot/ELF nonce proofs pass; no partition-table or host journal writes.
- Check29 genuine paid spins across two quiet runs, including a natural VS duel and next paid spin without owner faults. Both captured rolling frames preserve all942 checked green-title pixels. No reported audio underruns or rendering/store errors; saved volume1%, sound on, music off retained.
- The extended run averages35.56FPS for steady partial panel transfers; the126-interval VS subset averages27.58FPS, with77.649ms worst partial interval. VS remains below30FPS. Full-frame/scene-entry cadence, optical/audio acceptance, original fast-stop motion and feature-scene ownership remain open.

## v0.2.8 — installed and UI-tested

- Clearly mark the selected +/- control, BUY/CONFIRM and all main-menu rows. Retain original card art, flat colors and typefaces; Startup, Credits and Volume remain pixel-identical.
- Cap startup volume at 1% before speaker initialization and amplifier enable; preserve mute and other preferences. The ordinary native preference gate can persist the lower level.
- Keep the installed v0.2.7 runtime and existing app slot. The image is **1,111,040 bytes**, with **3,072 bytes spare**. No partition migration or host journal write is required.
- Pass 23 focused existing tests and review 33 host UI states; all 54 full/compact diagnostic surfaces match pixel-for-pixel. Full app readback and quiet fresh reboot pass. All 34 public-input UI states were checked; eight native frames matched all 217,156 current host-renderer pixels each. No wagers or feature purchases were made during this UI check. [Candidate evidence](release/development-v0.2.8.json)
- Preserve the earlier, uninstalled retained-reel/boot-identity candidates and their separate source/build/check records for future integration. They are not active in this UI firmware.

## v0.2.7 — installed and smoke-tested

- Compact original image/font/audio residency and retain one checked active background cache. Enable immutable caches for all 25 original sticky frames, preserving pixels, clocks and cell order.
- Keep the existing app/asset/partition layout; cold initialization/save-loading size optimization produces a 1,110,944-byte app with 3,168 bytes spare. Reported spare PSRAM after full cache allocation is 969,272 bytes.
- Apply explicit saved audio settings before loader polling, add background/resident/error counters, and preserve shifted native-background opacity.
- All 410 host tests, 40 standalone tests, three source replays and five cleanup-safety checks pass. Fix cleanup reporting when its root cache itself is removed.
- Full app readback and controlled quiet reboot pass: volume 1%, sound on, music off, credits 0 and no boot preference write. Native startup matches all 217,156 reference pixels. Gameplay FPS/audio/optical acceptance remains pending.

## v0.2.6 — local development, unflashed

- Admit journal writes only for nine retained preferences; session outcomes, credits, RNG and animation updates no longer trigger persistence.
- Preserve the current journal format and old-record migration. Build a separate deterministic compatible record only for settings commits; fresh boot and the live game remain independent.
- Preserve uncertain-write retries at both admission and Store, including a reverted setting after a valid-but-unacknowledged record.
- Add 17 portable host tests using production Store, including 257 interrupted-program prefixes and 12,000 game updates without mock flash writes.
- Publish coherent display diagnostics through one bounded snapshot, retain raw cumulative totals, and align producer interval admission with consecutive partial frames.
- Add disjoint save-gate/drain/Store/pump accounting and bounded periodic error reporting. Preserve all existing status names and append new fields.
- All 362 host tests, 40 standalone tests, three source replays and four cleanup checks pass. The SDK image is 1,086,624 bytes; physical/native acceptance is pending while the device is unplugged. Published/installed v0.2.5 evidence remains historical to this branch.

Entries describe the behavior and evidence of their own checkpoint. Older restart tests do not override the current user-requested fresh-zero boot policy. The exact source, firmware, installation, native checks and publication state are recorded in [release/current.json](release/current.json). Future work is in [ROADMAP.md](ROADMAP.md).

## v0.2.5 — development checkpoint; full fidelity remains incomplete

This is the user-requested first publication version for the device-neutral repository `xberenguer/wanted-dead-or-a-wild`, private by default. Subsequent milestones remain v0.2.10, v0.2.20 and every tenth patch. Source publication, release artifacts, device installation and reference acceptance are separate facts in the [current release record](release/current.json).

The current firmware source checkpoint is `24846fe290e51cf61ba9c1637d883697c50e0bab`; app SHA256 is `c4d5866babf401951c98cd4167b519e358a56f7ba7d8251f8cbf1880a0a28707` (1,076,544 bytes). SDK compilation and complete app readback passed. **345 host tests and 33 unchanged standalone checks pass.** The required full host suite retains four pre-existing warning categories; it is not reported as warning-clean. The final native [credit-start checks](release/development-credit-start-v0.2.5.json) passed: fresh-zero startup, credit insert/cancel without an extra wager, quiet 1%→0%→1% controls, all ten Duel free spins through Summary into the next paid Base spin, and controlled USB reset with preferences retained. Nine complete captures matched source CRCs; five UI frames matched all 217,156 host pixels each, including the four-zero Startup/header readouts and 9,797 exact HUD pixels, and the real paid spin preserved all 942 green title pixels. These are converted-target and workflow checks, not original GPU or physical audio acceptance.

- Start each device boot with zero credits, a fresh game and clean history, discarding active/owed features as explicitly requested. Retain user preferences, including quiet volume and music choice. The legacy fixture constructor and save decoder remain compatible; they do not restore the old game into the device's new session.
- Add direct startup/unfunded-game credit entry and an INSERT CREDITS menu route. The Phoenix-derived editor uses the existing game balance, checked additive funding and a single consumed confirmation input. Editing/cancelling cannot charge a wager or change outcome RNG. The initial Startup and Credits BALANCE readouts show `$0,000.00`, matching the editable amount; funded balance formatting is unchanged. The editable amount retains at least four integer digits on every focus row, expands for larger values/earlier digits, and marks Insert/Cancel with selected green fill, a slim dark outline, bold text and an action hint. The final selection style has no side arrows. This is an explicit device UI adaptation, not an original casino funding form.
- Remove the rendered burger glyph beside BALANCE and reclaim its width for equal, wider balance/WIN fields. Preserve the original fonts, labels, native-size bets, FREE SPINS badge, round bounds, partial-update region and physical right-button Menu action.
- Keep 1% volume steps through 10%, then use 10% steps through 100%, with directional grid rounding and clamped endpoints. Preserve saved intermediate levels until adjustment, right-hold back/release consumption, codec gain and quiet default/startup cap. The current saved preference is 1% with music off; settings remain user choices.
- Default to infinite autoplay when enabled. Continue through bonus/result screens without the extra 25-second click-idle timeout, while retaining the existing presentation, reel, VS and award gates. Manual stop and insufficient-credit admission still work; active autoplay starts off after boot. This continuation policy intentionally overrides the original idle timeout.
- Install the **corrected source-fitted static Duel introduction** using the original square-camera fit, background, correct mascot pose, VS/text geometry and source fonts. A complete native frame matched the independent converted source-fit reference. It replaces the rejected earlier draft; the four-second mascot loop, fades/flicker and complete transition choreography remain unfinished.
- Correct the original Reel translation and its moving stencil/body/effect placement. Preserve all 942 green title pixels during rolling captures on both exchange buffers. Add original bonus-buy icons, white/green focused cards, live stake/price controls and explicit single-debit confirmation/cancellation.
- Integrate the genuine sticky WILD glow, source delay/per-cell clocks and cue. Retain Train's separate stationary sticky over its moving backing, source static/dynamic draw order and null-stencil path. Expand effect restoration/transfers to preserve overflow. Train's blue overlay is genuine; the missing surrounding presentation is the original carriage/rails/fog/focus scene, not Base wood.
- Poll streaming audio between sticky draws and fallbacks, preserve source clocks/order and support live CRC-checked USB snapshots by pinning a display buffer. The slower SIMD trial remains excluded. Exact compositing/staging work does not establish a consistent 30 FPS heavy-effects rate.
- Add original countup font payloads and source-derived formatting/controller/grouping proofs, including 250 literal WinGroups cases. Full native ordinary-win sequencing, green paylines and countups remain unconnected. Add observed $8/$25 stakes with amount-based save migration; bonus exit retains whole-round WIN without a second settlement.
- Audit 23 million complete paid transactions through the actual unchanged Rust engine. Measured RTP is **104.7073% Base**, **14.3139% Train buy**, **56.5300% Duel buy** and **202.0446% Dead buy**. These material discrepancies remain; no odds were retuned. See [MATH_AUDIT.md](docs/MATH_AUDIT.md) for denominators, confidence intervals, source hashes and missing original probabilities.

Historical v0.2.5 checkpoints retain their own scope and hashes: [source layers](release/development-source-layers-v0.2.5.json), [audio polling](release/development-audio-poll-v0.2.5.json), [title/cards](release/development-title-card-v0.2.5.json), [corrected Duel fit](release/development-duel-source-fit-v0.2.5.json), [continuous autoplay](release/development-continuous-auto-v0.2.5.json), [fresh credits/reset](release/development-fresh-credits-v0.2.5.json), [earlier credit focus](release/development-credits-focus-v0.2.5.json), [calm interface](release/development-interface-v0.2.5.json), and the earlier [source-only checkpoint](release/source-checkpoint-v0.2.5.json). Earlier credit builds passed full native startup/funding/cancel/quiet-volume/ten-free-spin/infinite-return/reset checks. Their UI and hashes are historical, not substitutes for the final interface build's acceptance.

The final normal-mode instrumented Duel QA recorded 1,507 panel-motion intervals averaging 28,246 µs; its 254-interval VS subset averaged 35,423 µs (about 28.23 FPS), with a 78,605 µs worst interval. Summary→Base took 1.352 seconds. These scoped counters do not establish a minimum rate, heavy Train performance or optical acceptance. The historical 396abab normal-mode instrumented Duel QA recorded 1,682 panel-motion intervals averaging 28,772 µs; its 380-interval VS subset averaged 35,589 µs (about 28.10 FPS), with a 77,151 µs worst interval. This scoped sample establishes neither a minimum rate nor heavy Train or optical acceptance. The historical corrected Train/audio-poll build averaged **16.579 FPS for 25 synchronized glows** (84 intervals), below the 30 FPS target. Its one-glow sample averaged 36.561 FPS; these measurements were not repeated by the latest UI check. Other historical samples contain roughly 100 ms frame intervals. Original GPU pixels, optical tearing, full reference audio/mixing, ordinary wins, startup/bonus movies, lighting and complete game-presentation parity remain open. This release does not complete the full-fidelity goal.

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
- Prepared local Git history, host CI, a fidelity record, and the release process. The user later brought first publication forward to v0.2.5; subsequent tenth-version milestones remain.

Both flash images passed device hash verification. All 94 host/panel checks passed. The extended Train-to-base autoplay run averaged 36.36 FPS over 1,562 steady reel intervals, with zero audio underruns; the worst interval was 33.708 ms. User feedback requested larger HUD values for the next update. Full VS/bonus cinematic playback, background lighting/transitions, and the original outcome probabilities are not established by this update.

## v0.2.1 — previous installed baseline

- Added the original normal/turbo reel start, cruise, stagger, and bounce curves, with explicit local offline stop scheduling.
- Recorded 338 steady base-game panel-completion intervals: 37.31 FPS average, 27.652 ms worst, with zero audio underruns. Scene changes were excluded.
- Verified the physical volume-menu path down to mute and restored the user's 2% setting.

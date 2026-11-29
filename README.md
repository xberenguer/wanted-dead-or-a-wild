# Wanted Dead or a Wild

A Rust, offline, play-money recreation of **Wanted Dead or a Wild** for the **Waveshare ESP32-S3-Touch-AMOLED-1.75C**: 466×466 round display, physical buttons, sound and saved preferences.

**v0.2.10 development preview.** [Firmware and release assets](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.10) · [Current build and verification](release/current.json). The full-fidelity goal remains unfinished.

**Latest local device build: v0.2.16.** Uses the genuine loading artwork and three-card bonus overview, then one tap opens zero-credit reels. The original autoplay/stop icon sits beside WIN on the balance/bet/WIN row, with no extra autoplay text or row. Common money values and all 17 bets retain their native 16px font. [Startup source and conversion limits](docs/evidence/v0.2.15-startup/README.md) · [Same-row HUD and native checks](docs/evidence/v0.2.16-hud-row/README.md). The v0.2.15 foundation passed 654 Rust tests/112 executables and 43 Python checks; the UI-only v0.2.16 change passed 73 targeted Rust checks. The balanced local RTP model is unchanged. Full source-timed renderer integration and sustained 30 FPS remain open.

The original-source renderer remains **experimental and outside live Game**. Its latest [native narrowed-weight comparison](docs/evidence/v0.2.16-certified-filter32/README.md) lowers the symbol-plus-RGB565 pass from **444.64 ms to 422.74 ms** in one image: **4.93% less CPU time**, with every original output pixel unchanged in all eight runs. The new optional texture-over API uses exact integer weights only when a bounded certificate guarantees the same final byte; near ties retain Float32. Both build configurations pass 39 focused checks each, and the adopted API compiles for no_std S3. This remains above the 33.3 ms budget for 30 FPS and excludes complete Game/HUD/panel work. Exact normal v0.2.16 was restored at saved 10% volume. Earlier [blend](docs/evidence/v0.2.16-artwork-composition/README.md) and [source-page](docs/evidence/v0.2.16-artwork-speed/README.md) comparisons keep their own 13.62% and 55.74% gains; different-image timings are not combined.

A later [source-page gather experiment](docs/evidence/v0.2.16-artwork-gather/README.md) was not adopted: grouping alone was slower, and a last-page cache saved only 0.57% in its own native comparison. All six frames still match every original pixel, and a separate on-device check now matches all 21,715,600 original preblend Float32 words. That candidate stays diagnostic; no full-game speed gain is claimed.

The preceding [row-output prototype](docs/evidence/v0.2.16-row-output/README.md) lowers the same-image symbol-plus-RGB565 pass from **487.73 ms to 451.10 ms** (**7.51% less CPU time**), with every output pixel unchanged and both pre-conversion RGBA8 frames independently checked. Its single-row primitive API is adopted; the fixed-scene compositor remains outside live Game. Both default and S3-FMA builds pass 38 focused checks each. Full scene ownership, memory admission and sustained 30 FPS remain open.

The [measured GPU profile](docs/evidence/v0.2.16-gpu-profile/README.md) matches all 12,420 captured original vertex words. Its latest [artwork profile](docs/evidence/v0.2.16-artwork-profile/README.md) corrects triangle assembly, clip-Y sorting and RGBA8 LINEAR filtering: all 25 unmodified-shader preblend float frames match bit for bit, and the final 466² symbol-art pass matches every RGBA8 pixel. Both corrected native passes also match all 217,156 output pixels; the previous path reproduces its 20 errors in the same image. This closes that artwork difference without changing the oracle. That preceding sparse-texel diagnostic took about 1.24 seconds per render; the latest same-image optimisation comparison is described above. All 359 existing encoded-atlas frames remain pixel-exact on the host; the preceding [fragment-stage diagnostic](docs/evidence/v0.2.16-fragment-precision/README.md) also matched their native framebuffer hashes. These are scoped shader/pass checks. Full Game integration, other compressed texture formats, eye-plane crossings, UV rotation, complete scene ownership and sustained 30+ FPS remain open.

Earlier measurements retain their own scopes: [native arithmetic](docs/evidence/v0.2.16-native-arithmetic/README.md) reduced a 345-case vertex batch from 77.5 ms to 15.2 ms; the [full-size encoded pass](docs/evidence/v0.2.16-native-raster/README.md) measured 458.0 ms with hardware FMA; [reciprocal reuse](docs/evidence/v0.2.16-native-raster-cache/README.md) lowered 451.6 ms to 407.2 ms in a separate same-image comparison. The older [edge-search renderer](docs/evidence/v0.2.14-verified-edges/README.md) and [bulk-row compositor](docs/evidence/v0.2.14-row-compositor/README.md) use different workloads. Their absolute timings do not establish a cross-renderer ranking or gameplay FPS. The [certificate-identity proposal](docs/evidence/v0.2.14-interval-identities/README.md) was rejected after measuring slower. [Earlier stages](docs/evidence/v0.2.14-native-stages/README.md), [region](docs/evidence/v0.2.14-native-regions/README.md), [sampler](docs/evidence/v0.2.14-native-sampler/README.md) and [row-staging](docs/evidence/v0.2.14-train-row-staging/README.md) evidence remains historical.

Source components include the [compact tile scene](docs/SYMBOL_SCENE.md), [original transforms/camera](docs/SYMBOL_SAMPLER.md), [629 atlas regions and material UV mapping](docs/SYMBOL_UV.md), [original uniform-storage trace](tests/fixtures/gpu_uniforms/README.md), [decoded tile shader](docs/TILE_SHADER.md), [real packed artwork](docs/NATIVE_ART.md), [triangle composition](docs/TILE_PAINTER.md) and [whole-region mapping](docs/REGION_MAPPING.md). Complete stack/memory admission, live scene/Game/linked-shader integration, moving animation fidelity and sustained 30+ FPS remain unfinished.

Gameplay, controls, feature descriptions, recordings, device galleries and RTP results are collected below.

[Gameplay recordings](#animated-gameplay) · [Controls](#controls) · [Credits](#start-and-add-simulated-credits) · [Reels and VS](#reels-stakes-and-vs) · [Bonuses](#bonus-features) · [Autoplay and settings](#autoplay-menus-and-saves) · [RTP](#mathematics) · [Build](#build-and-installation)

## What works

- Five reels/five rows, 15 implemented paylines, 17 selectable stakes, Wild substitution and VS multiplier reels.
- Original VS body/numeral animation, sequential duels, click acceleration and source-derived audio.
- Train's 10 free spins/sticky Wilds; Duel's 10 free spins; Dead Man's Hand collection, respins and Showdown rules.
- Original bonus-buy cards: Train **80×**, Duel **200×**, Dead Man's Hand **400×**; purchases use simulated credits and confirmation.
- Fresh-zero startup, custom credit entry, Normal/Turbo play, finite/infinite autoplay, history, brightness, sound/music and saved preferences.
- Native AES-256 CTR-DRBG outcome service, fresh per-action entropy, fault handling and default primitive self-test. [RNG evidence and limits](docs/RANDOMNESS.md).

## Animated gameplay

The device screenshots below are native framebuffers, not camera photographs.

These **silent v0.2.10 host recordings** run the same Rust engine and native rendering adapters at 30 source frames/second. Each starts with fresh-zero boot and real credit-entry buttons; feature purchases deduct their full price. They are seeded, continuous excerpts of the current simulator, not recorded physical-device performance or original casino footage. GIF output uses 352×352 downscaling and a 255-color palette.

| Normal paid spins — 12 s | Purchased Duel at Dawn — 22 s |
|---|---|
| ![Normal paid spins recorded from the running host port](docs/media/host-paid-spins.gif) | ![Real purchased Duel feature and VS recorded from the running host port](docs/media/host-duel-at-dawn.gif) |

| Train sticky Wilds — 20 s | Dead Man's Hand → Showdown — 21 s |
|---|---|
| ![Naturally generated sticky Wilds during purchased Train play](docs/media/host-train-sticky-wilds.gif) | ![Collection finale, complete Showdown and automatic Base continuation](docs/media/host-dead-mans-hand.gif) |

The Train clip is an unretimed 20-second window, 20–40 seconds after its 80× purchase. Three sticky cells appear naturally under the disclosed seed. The Duel clip includes its 200× debit, current static intro, reels and a genuine VS action. All use a $2 stake after actual $5,000 funding. The original Train carriage/rails and full bonus cinematics remain unfinished; these clips show what the port currently renders.

The Dead clip is a continuous 25–46 second source window: the collection finale, complete Showdown, Summary and automatic return into the next paid Base spin. It does not compress the full feature into 21 seconds. GIF 30/40 ms delays preserve the exact 12/22/20/21 second durations. [Seed, full action/frame traces, hashes and conversion settings](docs/media/animations.json) · [Reproduction tool](docs/media/recorder/README.md). The local outcome model remains provisional.

## Controls

| Screen | Large left button | Small right button |
|---|---|---|
| Startup (local v0.2.15+) | Tap: continue to zero-credit reels. | Tap: continue. Hold: settings. |
| Boot credit editor (published v0.2.10) | Tap: increase the highlighted digit immediately. Hold: previous digit. | Tap: next digit/action. Hold: settings. |
| Credit entry | Tap: increase selected digit, or select INSERT/CANCEL. Hold: previous digit. | Tap: next digit/action. Hold: cancel. |
| Game | Tap: spin/advance; during a duel, accelerate while preserving progress. Hold: toggle continuous autoplay. | Tap or hold: stop autoplay and open Menu on Volume. |
| Menu | Select highlighted item. | Tap: next item. Hold: return to game. |
| Volume | Raise volume. | Tap: lower volume. Hold: return to Menu. |
| Bonus-buy card | Tap: select Buy/−/+; Buy arms confirmation, then a second tap confirms. Holds do not purchase. | Tap: next action, or cancel an armed purchase. Hold: back to Menu. |

Hold both buttons for two seconds to restart. Every boot starts at zero credits and clears the current round/history. Preferences are saved; active autoplay stops after reboot. The default volume is 10%; a saved level, including mute, is retained without a startup cap. Quiet values below 10% remain available. Local builds from v0.2.13 place a small version label in the Menu’s upper-right corner, alongside the heading; the published v0.2.10 preview uses a footer label.

The installed volume grid uses 1% steps through 10%, then 10% steps above it. Native quiet checks cover 1% → mute → 1% with sound/music choices preserved.

## Start and add simulated credits

Local **v0.2.15+** shows the original loading artwork during real asset copying,
then the original bonus overview. Tap either button once to reach the reels at
zero balance. A separate large-button tap opens **INSERT CREDITS**, already at
**$0,000.00**; the next large tap increases the selected digit. Credit entry is
also available through Menu. Continuing the overview does not fund or spin.
The local editor is an offline simulator adaptation; casino deposits sit outside
the Hacksaw game. On **v0.2.16**, the original autoplay/stop icon appears beside
WIN; hold the large button to toggle continuous autoplay. The square remains
throughout the active session; there is no timer-based arrow/square alternation.
[Original desktop UI state check and limits](docs/evidence/v0.2.16-autoplay-state/README.md).

The following paragraph and native images describe the published **v0.2.10**
preview's older direct-credit boot:

The v0.2.10 development build opens the full **INSERT CREDITS** editor immediately,
with **$0,000.00** and the first digit highlighted. The first left-button press
changes that zero to 1; there is no extra opening press or card enlargement.
Right moves the highlighted digit/action; left increments the selected digit.
Hold left to move to the previous digit. Move to **INSERT** and press left to add
the displayed amount once. Until then, the game balance stays at zero. Cancel or
hold right while editing to discard the draft and enter the unfunded game;
holding right directly from boot opens settings. The amount keeps at least four
integer digits visible, including on INSERT/CANCEL. Selected actions retain the
green fill, slim border, bold text and action hint. Wider balance/WIN fields
retain 16 px values. On the verified **v0.2.10** installation, boot and first-tap captures each
match all 217,156 checked host pixels. Actual balance stays zero until Insert;
one insertion is not a wager. [Native check](docs/evidence/v0.2.10-menu-volume/native-checks.json)

| Boot — editor ready | After one large-button press |
|---|---|
| ![v0.2.10 native zero-credit boot](docs/media/v0.2.10/boot-zero.png) | ![v0.2.10 native first increment](docs/media/v0.2.10/first-press.png) |

The following screenshots retain their published **v0.2.5** appearance; they
do not show the new development boot layout.

| Fresh-zero startup | Amount editor | Zero amount rejected |
|---|---|---|
| ![Historical v0.2.5 fresh-zero startup](docs/media/interface-startup.png) | ![Historical v0.2.5 four-digit credit editor](docs/media/interface-credit-entry.png) | ![Zero insertion rejected](docs/media/interface-zero-rejected.png) |

Funding does not spin or spend a wager. The checked sequence inserted **$1,000**, then opened **Menu → INSERT CREDITS** and added **$4,000**, reaching **$5,000** exactly once. The first later spin deducted its separate $2 stake once. These are simulated credits.

| $1,000 ready to insert | Additional $4,000 ready to insert | $5,000 funded Base game |
|---|---|---|
| ![Amount1000 ready to insert](docs/media/interface-credit-1000-confirm.png) | ![Additional amount 4000 ready to insert](docs/media/interface-credit-4000-confirm.png) | ![Funded game after both additions](docs/media/interface-funded-base.png) |

These six pictures come from the selected **c4d5866b** build. All nine captures from that historical interface check have verified raw CRC/SHA and exact PNG-to-RGB565 round trips; five UI frames match all 217,156 host-reference pixels each. [Capture manifest](docs/media/manifest.json) · [Native interface checks](release/credit-start-v0.2.5/device-checks.json)

| Insert selected at zero | Cancel selected at zero |
|---|---|
| ![Calm selected Insert action with four integer zeros](docs/media/interface-insert-zero-focused.png) | ![Calm selected Cancel action with four integer zeros](docs/media/interface-cancel-focused.png) |

Selection uses the requested green fill, slim border, bold text and action hint. Startup BALANCE, credit-header BALANCE and amount retain their four-integer-digit zero format while either action is focused.

This is a custom Phoenix-derived startup/funding interface. The original Wanted startup mascot and preloader remain unfinished; this screen is not presented as a reproduction of those original screens.

## Reels, stakes and VS

The game uses five reels and five rows with 15 implemented line routes. The simulator offers 17 stakes from $0.20 to $100, including $8 and $25; this is a local supported ladder, not a verified complete copy of the server-configured original ladder. Wilds substitute in ordinary line evaluation. The whole paid round is capped at 12,500× stake.

VS symbols can produce an expanded multiplier-Wild reel. The port uses genuine original body frames and numeral art, sequential duel playback, held final poses and source-derived sound events. A tap accelerates the current animation without jumping to its end. Winning reel multipliers add in the implemented payout calculation. Original outcome weights and server action order remain unverified.

| Real spin 1 | Real spin 2 | Real spin 3 |
|---|---|---|
| ![Real Base spin capture 0](docs/media/base-spin-0.png) | ![Real Base spin capture 1](docs/media/base-spin-1.png) | ![Real Base spin capture 2](docs/media/base-spin-2.png) |

![Real paid spin in the selected interface build](docs/media/interface-paid-base-spin.png)

The larger image is a real paid spin from **c4d5866b**, with the wider HUD and all 942 original green title pixels preserved. The three earlier images above retain their title/card checkpoint identities.

The three earlier frames are separate captures from actual spinning at the v0.2.5 title/card checkpoint. They are not a stitched animation or a frame-rate minimum. [Native capture evidence](release/development-title-card-v0.2.5.json)

## Bonus features

| Feature | Implemented play | Presentation status |
|---|---|---|
| Train Robbery | 10 free spins with sticky Wilds retained during the feature. | Original sticky art/audio are active. The authentic separate carriage, rails and focus scenery are not yet installed. |
| Duel at Dawn | 10 free spins with VS multiplier-reel play. | Original static introduction and VS effects are installed; mascot motion, entry fades and complete cinematic choreography remain unfinished. |
| Dead Man's Hand | Collection respins reset to three, followed by three showdown spins using collected Wild/multiplier state. | Rules are implemented; original collection/showdown/entry/exit presentation remains incomplete. |

The normal trigger uses three matching feature scatters. Buying a feature uses the displayed stake and the following cost multiples. These prices are verified against the user's original-game reference; they do not establish matching bonus RTP.

| Train — 80× | Duel — 200× | Dead Man's Hand — 400× |
|---|---|---|
| ![Train bonus-buy card](docs/media/buy-train.png) | ![Duel bonus-buy card](docs/media/buy-duel.png) | ![Dead Man's Hand bonus-buy card](docs/media/buy-dead.png) |

All three cards are real native menu captures. Open/arm/cancel checks preserve credits; confirmation is the charging action. These images retain the verified earlier title/card checkpoint identity; the startup/credit images above come from c4d5866b.

![Verified native static Duel introduction](docs/media/duel-intro.png)

The selected original CameraFit layout is installed, with 217,156 matching reference pixels. This is a **static** native capture. Its four-second mascot loop and source entry/exit fades are not yet active on the device. [Verification](release/development-duel-source-fit-v0.2.5.json)

## Autoplay, menus and saves

Hold the large left button to start or stop infinite autoplay. Finite run counts and stake-based loss/single-win limits are available in Menu. Starting a new infinite run clears those stop limits. Manual activation or opening Menu stops autoplay; insufficient balance also stops it. Turbo remains selectable.

The earlier QA2 native check completed Train, Duel and Dead Man's Hand/Showdown into the next paid Base spin without stopping infinite autoplay. It used volume 1%, sound on/music off. Its 127-interval VS subset averaged 27.86 FPS and the worst partial interval observed by the end of that case was 70.201 ms. Duel/Dead invalidated source-backed ownership with an unsupported fallback. These are QA2 observations, not complete timing measurements of the final menu/volume image. [Exact bonus evidence](docs/evidence/v0.2.10-bonus-continuation/README.md) · [Historical v0.2.5 stop/restart coverage](release/development-continuous-auto-v0.2.5.json) · [Source timing and offline policy](assets/autoplay-policy.json).

Menu also provides stakes, bonus purchases, history, information, brightness, INSERT CREDITS and sound/music/volume. The small version label follows the built version. Preference storage uses versioning/CRC. The final v0.2.10 native check verifies small-down, large-up, hold-back without a second step and a fresh-zero reboot retaining the requested 10%, sound on/music off. It is not brownout endurance or every interrupted-round flow. [Current menu/volume evidence](docs/evidence/v0.2.10-menu-volume/README.md).

| v0.2.10 Menu | v0.2.10 Volume |
|---|---|
| ![v0.2.10 native menu version](docs/media/v0.2.10/menu-version-ten.png) | ![v0.2.10 native large-up small-down volume](docs/media/v0.2.10/volume-ten.png) |

## Earlier diagnostic effects captures

These show actual device effects, but their setups are diagnostic. They are **not evidence of naturally occurring outcomes or their frequency**, and their captured build/layout is older than the current development app.

| Historical VS diagnostic — v0.2.4 | Forced 25-sticky stress state — v0.2.5 development |
|---|---|
| ![Historical native VS diagnostic](docs/media/vs-diagnostic-v0.2.4.png) | ![Forced native 25-sticky diagnostic](docs/media/train-25-wilds-diagnostic.png) |

The historical forced 25-sticky Train case was below 30 FPS; heavy-effect timing has not been remeasured in the final image. Current captures cannot establish optical tearing, original GPU pixels or full animation/sound parity. Every gallery file records its source, conversion, version and checksum in [the capture manifest](docs/media/manifest.json).

## Remaining fidelity work

Original ordinary-win green lines/countups, big-win tiers, full bonus cinematics, Train scenery, background transitions/lighting and wider audio synchronization are still being connected. The [54-surface inventory](docs/screens/MATRIX.md) records known and unverified screens; it is a reference inventory, not a completion certificate. [Math differences](docs/MATH_AUDIT.md) remain substantial and separate from the graphics work.

## Verification

The latest **local installed build is v0.2.12**. All **529 Rust tests across
82 executables**, 40 standalone firmware-helper tests and 10 Python balance
checks pass. Full app-envelope readback and two fresh boot proofs passed.
Native purchases of all three features continued into paid Base play with
infinite autoplay retained, zero reel-owner faults and no reported audio
underruns. QA restored 10% volume and fresh-zero Startup afterward.
[v0.2.12 evidence](docs/evidence/v0.2.12-math-balance/README.md).
The latest published firmware remains v0.2.10; the next scheduled firmware
publication checkpoint is v0.2.20.

The published v0.2.10 normal image is **1,220,016 bytes**, app SHA256 starts `f3279996e21a`. Full staged-envelope readback and two fresh mapped-slot/ELF nonce proofs pass. Forced-outcome/fault diagnostics are disabled. **478 host tests across 70 executables** pass, alongside 40 standalone firmware-module checks and separate tool/source checks. Both initial credit frames match 217,156 host pixels each; five menu/volume panels match 92,480 pixels each. Native checks cover a real cryptographic paid spin, volume directions, hold-back and fresh-zero reboot retaining 10%. [Exact build/native evidence](release/development-v0.2.10.json).

Framebuffer checks do not establish optical tearing, original GPU pixels or physical audio acceptance. [Reference coverage](docs/REFERENCE_COVERAGE.md) · [Roadmap](ROADMAP.md).

## Mathematics

The installed **v0.2.14** retains the balanced model introduced in **v0.2.12**: **97.27% normal play,
96.30% Train, 96.70% Duel and 96.72% Dead**, measured over 115 million complete
paid transactions. Every policy's 99% batch-confidence upper bound is below
100%. These are host estimates of local weights; original-math parity remains
unverified. The installed-image receipt matches the audited payout sources. [Installed-source verification](docs/evidence/v0.2.14-rtp-entropy-status/checks.json) · [Results, confidence intervals, parameter changes and reproduction](docs/MATH_BALANCE.md).

| v0.2.12 local policy | Paid transactions | Estimated RTP | Approximate 95% batch interval |
|---|---:|---:|---:|
| Normal rounds, including triggered features | 100,000,000 | **97.2698%** | 96.0145–98.5251% |
| Train buy, return divided by its 80× cost | 5,000,000 | **96.3030%** | 96.2186–96.3875% |
| Duel buy, return divided by its 200× cost | 5,000,000 | **96.6962%** | 96.4636–96.9288% |
| Dead buy, return divided by its 400× cost | 5,000,000 | **96.7241%** | 96.3413–97.1069% |

Prices, paytable, feature lengths and the 12,500× paid-round cap are unchanged.
Train has a separate exact local-model expectation of **96.3501890474%**.
Individual sessions can still return more than 100%.

The table below retains the **published v0.2.10 / earlier v0.2.11 model's** audit;
it does not describe the new v0.2.12 weights.

**The simulator does not reproduce the original game's odds or RTP.** Original proprietary reel strips and probabilities are unavailable. The earlier weights audited below were substantially unbalanced.

A host audit of **23 million complete paid transactions** produced the following estimates. Normal paid rounds include all naturally triggered free spins and features before returning to Base. Bonus-buy returns are divided by the **full purchase cost**, not just the base stake.

| Simulator policy | Complete paid transactions | Cost in base stakes | Estimated RTP | Approximate 95% batch interval |
|---|---:|---:|---:|---:|
| Normal paid rounds, including triggered features | 20,000,000 | 1× | **104.7073%** | 102.5012–106.9133% |
| The Great Train Robbery buy | 1,000,000 | 80× | **14.3139%** | 14.2728–14.3550% |
| Duel at Dawn buy | 1,000,000 | 200× | **56.5300%** | 56.1975–56.8625% |
| Dead Man's Hand buy | 1,000,000 | 400× | **202.0446%** | 200.7181–203.3711% |

RTP means total credits returned divided by total credits wagered. For example, 104.7073% is an estimated $104.71 returned per $100 wagered over the audited model's long run; individual sessions can differ greatly. The intervals estimate sampling uncertainty across 20 seeded batches per policy. They do not cover model error, prove an exact theoretical RTP or measure an on-device long run.

Normal rounds paid something in **19.001105%** of cases, but **95.759125%** returned less than the wager. Features triggered in **0.211275%** of normal rounds, approximately **1 in 473.32**. These are simulator frequencies, not verified original-game odds. Every audited transaction checked one debit, balanced payouts/history and the 12,500× base-stake cap.

The audit used the deterministic host RNG backend. Device play uses the separately documented AES-256 CTR-DRBG outcome service; stronger entropy does not fix the provisional payout probabilities or establish certification. In that earlier model, the normal-round estimate exceeded 100% and the three buys had widely differing returns. Matching artwork, feature names and buy prices does not establish matching mathematics.

[Full audit, probability policy and reproduction commands](docs/MATH_AUDIT.md) · [Raw results](docs/math-audit-2026-11-27.json) · [Independent accounting/statistical checks](docs/math-audit-verification-2026-11-27.json) · [Device randomness and limits](docs/RANDOMNESS.md)

## Build and installation

```sh
cargo +stable test --locked --all-targets --features rng-self-test
```

Host checks use committed converted assets. Firmware builds still depend on a local ESP toolchain/linker/vendor setup; a clean-clone firmware build is not verified. The attached app requires the documented 32 MB layout, matching asset banks and the enlarged **OTA0 app at 0x200000**. It is **not a clean-device installer**, and does not fit the old OTA1 app slot. [Build/install details](docs/GITHUB.md) · [Release notes](release/notes-v0.2.10.md).

GitHub checkpoints update source, firmware, README release information, feature/control guides, screenshots, graphics and recorded gameplay GIFs at **v0.2.10, v0.2.20, v0.2.30 and every tenth patch**. Media matches the published version and demonstrated features. Earlier captures keep their actual build identities; a release does not establish full fidelity.

Original art, animations, fonts, audio and reference excerpts come from the official game/demo version 1.75.1. [Attribution and asset scope](docs/ATTRIBUTION.md) · [Official game](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild).

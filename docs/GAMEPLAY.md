# Gameplay and device gallery

This guide describes the current Rust simulator. Original artwork is retained where ported; the outcome model is local and provisional. Current installation, tests and pending changes are identified in [the current record](../release/current.json).

## Animated gameplay

These **silent host recordings** run the same Rust engine and native rendering adapters at 30 source frames/second. Each starts with fresh-zero boot and real credit-entry buttons; feature purchases deduct their full price. They are seeded, continuous excerpts of the current simulator, not recorded physical-device performance or original casino footage. GIF output uses352×352 downscaling and a 255-color palette.

| Normal paid spins — 12s | Purchased Duel at Dawn — 22s |
|---|---|
| ![Normal paid spins recorded from the running host port](media/host-paid-spins.gif) | ![Real purchased Duel feature and VS recorded from the running host port](media/host-duel-at-dawn.gif) |

![Naturally generated sticky Wilds during purchased Train play](media/host-train-sticky-wilds.gif)

The Train clip is an unretimed 20-second window,20–40 seconds after its 80× purchase. Three sticky cells appear naturally under the disclosed seed. The Duel clip includes its 200× debit, current static intro, reels and a genuine VS action. All use a $2 stake after actual $5,000 funding. The original Train carriage/rails and full bonus cinematics remain unfinished; these clips show what the port currently renders.

GIF 30/40ms frame delays preserve exact 12/22/20 second durations. [Seed, full action/frame traces, hashes and conversion settings](media/animations.json) · [Reproduction tool](media/recorder/README.md). The local outcome model remains provisional.

## Controls

| Screen | Large left button | Small right button |
|---|---|---|
| Boot credit editor | Tap: increase the highlighted digit immediately. Hold: previous digit. | Tap: next digit/action. Hold: settings. |
| Credit entry | Tap: increase selected digit, or select INSERT/CANCEL. Hold: previous digit. | Tap: next digit/action. Hold: cancel. |
| Game | Tap: spin/advance; during a duel, accelerate while preserving progress. Hold: toggle continuous autoplay. | Tap or hold: stop autoplay and open Menu on Volume. |
| Menu | Select highlighted item. | Tap: next item. Hold: return to game. |
| Volume | Raise volume. | Tap: lower volume. Hold: return to Menu. |
| Bonus-buy card | Tap: select Buy/−/+; Buy arms confirmation, then a second tap confirms. Holds do not purchase. | Tap: next action, or cancel an armed purchase. Hold: back to Menu. |

Hold both buttons for two seconds to restart. Every boot starts at zero credits and clears the current round/history. Preferences are saved; active autoplay stops after reboot. The default volume is10%; a saved level, including mute, is retained without a startup cap. Quiet values below10% remain available. A small version label appears at the bottom of the Menu and follows the built Cargo version.

The installed volume grid uses 1% steps through 10%, then 10% steps above it. Native quiet checks cover 1% → mute → 1% with sound/music choices preserved.

## Start and add simulated credits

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
retain 16px values. On installed **0.2.10-qa.2**, boot and first-tap captures each
match all 217,156 checked host pixels. Actual balance stays zero until Insert;
one insertion is not a wager. [Native check](evidence/v0.2.10-credit-direct/native-checks.json)

| Boot — editor ready | After one large-button press |
|---|---|
| ![QA2 native zero-credit boot](evidence/v0.2.10-credit-direct/native-boot-zero.png) | ![QA2 native first increment](evidence/v0.2.10-credit-direct/native-first-press.png) |

The following screenshots retain their published **v0.2.5** appearance; they
do not show the new development boot layout.

| Fresh-zero startup | Amount editor | Zero amount rejected |
|---|---|---|
| ![Current fresh-zero startup](media/interface-startup.png) | ![Current four-digit credit editor](media/interface-credit-entry.png) | ![Zero insertion rejected](media/interface-zero-rejected.png) |

Funding does not spin or spend a wager. The checked sequence inserted **$1,000**, then opened **Menu → INSERT CREDITS** and added **$4,000**, reaching **$5,000** exactly once. The first later spin deducted its separate $2 stake once. These are simulated credits.

| $1,000 ready to insert | Additional $4,000 ready to insert | $5,000 funded Base game |
|---|---|---|
| ![Amount1000 ready to insert](media/interface-credit-1000-confirm.png) | ![Additional amount4000 ready to insert](media/interface-credit-4000-confirm.png) | ![Funded game after both additions](media/interface-funded-base.png) |

These six pictures come from the selected **c4d5866b** build. All nine current captures have verified raw CRC/SHA and exact PNG-to-RGB565 round trips; five UI frames match all 217,156 host-reference pixels each. [Capture manifest](media/manifest.json) · [Native interface checks](../release/credit-start-v0.2.5/device-checks.json)

| Insert selected at zero | Cancel selected at zero |
|---|---|
| ![Calm selected Insert action with four integer zeros](media/interface-insert-zero-focused.png) | ![Calm selected Cancel action with four integer zeros](media/interface-cancel-focused.png) |

Selection uses the requested green fill, slim border, bold text and action hint. Startup BALANCE, credit-header BALANCE and amount retain their four-integer-digit zero format while either action is focused.

This is a custom Phoenix-derived startup/funding interface. The original Wanted startup mascot and preloader remain unfinished; this screen is not presented as a reproduction of those original screens.

## Reels, stakes and VS

The game uses five reels and five rows with 15 implemented line routes. The simulator offers 17 stakes from $0.20 to $100, including $8 and $25; this is a local supported ladder, not a verified complete copy of the server-configured original ladder. Wilds substitute in ordinary line evaluation. The whole paid round is capped at 12,500× stake.

VS symbols can produce an expanded multiplier-Wild reel. The port uses genuine original body frames and numeral art, sequential duel playback, held final poses and source-derived sound events. A tap accelerates the current animation without jumping to its end. Winning reel multipliers add in the implemented payout calculation. Original outcome weights and server action order remain unverified.

| Real spin 1 | Real spin 2 | Real spin 3 |
|---|---|---|
| ![Real Base spin capture 0](media/base-spin-0.png) | ![Real Base spin capture 1](media/base-spin-1.png) | ![Real Base spin capture 2](media/base-spin-2.png) |

![Real paid spin in the selected interface build](media/interface-paid-base-spin.png)

The larger image is a real paid spin from **c4d5866b**, with the wider HUD and all 942 original green title pixels preserved. The three earlier images above retain their title/card checkpoint identities.

The three earlier frames are separate captures from actual spinning at the v0.2.5 title/card checkpoint. They are not a stitched animation or a frame-rate minimum. [Native capture evidence](../release/development-title-card-v0.2.5.json)

## Bonus features

| Feature | Implemented play | Presentation status |
|---|---|---|
| Train Robbery | 10 free spins with sticky Wilds retained during the feature. | Original sticky art/audio are active. The authentic separate carriage, rails and focus scenery are not yet installed. |
| Duel at Dawn | 10 free spins with VS multiplier-reel play. | Original static introduction and VS effects are installed; mascot motion, entry fades and complete cinematic choreography remain unfinished. |
| Dead Man's Hand | Collection respins reset to three, followed by three showdown spins using collected Wild/multiplier state. | Rules are implemented; original collection/showdown/entry/exit presentation remains incomplete. |

The normal trigger uses three matching feature scatters. Buying a feature uses the displayed stake and the following cost multiples. These prices are verified against the user's original-game reference; they do not establish matching bonus RTP.

| Train — 80× | Duel — 200× | Dead Man's Hand — 400× |
|---|---|---|
| ![Train bonus-buy card](media/buy-train.png) | ![Duel bonus-buy card](media/buy-duel.png) | ![Dead Man's Hand bonus-buy card](media/buy-dead.png) |

All three cards are real native menu captures. Open/arm/cancel checks preserve credits; confirmation is the charging action. These images retain the verified earlier title/card checkpoint identity; the startup/credit images above come from c4d5866b.

![Verified native static Duel introduction](media/duel-intro.png)

The selected original CameraFit layout is installed, with 217,156 matching reference pixels. This is a **static** native capture. Its four-second mascot loop and source entry/exit fades are not yet active on the device. [Verification](../release/development-duel-source-fit-v0.2.5.json)

## Autoplay, menus and saves

Hold the large left button to start or stop infinite autoplay. Finite run counts and stake-based loss/single-win limits are available in Menu. Starting a new infinite run clears those stop limits. Manual activation or opening Menu stops autoplay; insufficient balance also stops it. Turbo remains selectable.

The current device check covers Duel introduction, all 10 free spins, Summary and the next paid Base spin; Summary-to-Base took 1.352 seconds. It used sound on, music off and volume 1%. The VS subset averaged 28.23 FPS over 254 intervals, worst 78.605 ms. The full panel-motion sample averaged 35.40 FPS over 1,507 intervals; neither result is a minimum or heavy-Train measurement. [Current evidence](../release/development-credit-start-v0.2.5.json) · [Earlier manual stop/restart coverage](../release/development-continuous-auto-v0.2.5.json) · [Reference timing and current offline policy](../assets/autoplay-policy.json). Infinite continuation removes the original extra idle-click wait; full cinematic layers are unfinished.

Menu also provides stakes, bonus purchases, session history, information, brightness, INSERT CREDITS and sound/music/volume settings. Preference storage uses versioning/CRC. The current controlled USB reset clears credits, current round and history, and preserves the tested 1% volume/sound-on/music-off preferences. Older round-resume records describe historical builds. This check is not complete brownout endurance or every original interrupted-round flow.

## Earlier diagnostic effects captures

These show actual device effects, but their setups are diagnostic. They are **not evidence of naturally occurring outcomes or their frequency**, and their captured build/layout is older than the current development app.

| Historical VS diagnostic — v0.2.4 | Forced 25-sticky stress state — v0.2.5 development |
|---|---|
| ![Historical native VS diagnostic](media/vs-diagnostic-v0.2.4.png) | ![Forced native 25-sticky diagnostic](media/train-25-wilds-diagnostic.png) |

The heavy Train scene remains below the 30 FPS target. Current captures cannot establish optical tearing, original GPU pixels or full animation/sound parity. Every gallery file records its source, conversion, version and checksum in [the capture manifest](media/manifest.json).

## What remains

Original ordinary-win green lines/countups, big-win tiers, full bonus cinematics, Train scenery, background transitions/lighting and wider audio synchronization are still being connected. The [54-surface inventory](screens/MATRIX.md) records known and unverified screens; it is a reference inventory, not a completion certificate. [Math differences](MATH_AUDIT.md) remain substantial and separate from the graphics work.

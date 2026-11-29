# Wanted Dead or a Wild

Offline Rust, play-money recreation for the **Waveshare ESP32-S3-Touch-AMOLED-1.75C**: 466×466 round display, two physical buttons, sound and saved preferences.

**v0.2.17 development checkpoint.** [Firmware and release assets](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.17) · [Exact build and checks](release/current.json) · [Changelog](CHANGELOG.md) · [Resume handoff](docs/HANDOFF.md).

This checkpoint includes original loading artwork and bonus overview, fresh-zero reels, four-digit credit entry, readable money values, the original autoplay/stop icon beside WIN, clearer feature selection and a corner Menu version. Volume defaults to 10%, retains saved settings including mute, and supports 1% steps through 10%. All three bonuses and continuous autoplay are playable. Original-source renderer work is included as experimental source; it is **outside live Game**. Full visual/audio/animation parity and sustained 30 FPS remain unfinished.

[Recordings](#animated-gameplay) · [Controls](#controls) · [Credits](#start-and-add-simulated-credits) · [Reels](#reels-stakes-and-vs) · [Bonuses](#bonus-features) · [Settings](#autoplay-menus-and-saves) · [RTP](#mathematics) · [Build](#build-and-installation)

## Animated gameplay

These four **silent v0.2.17 host recordings** use the actual Rust engine and native rendering adapters, with real button actions, a disclosed deterministic seed and full feature purchase debits. They are continuous excerpts at 30 source frames/second, downscaled to 352×352 with a 255-color GIF palette. They do not measure physical-device FPS or record original casino gameplay.

| Normal paid spins — 12 s | Purchased Duel at Dawn — 22 s |
|---|---|
| ![Normal spins and original autoplay icon](docs/media/host-paid-spins.gif) | ![Duel intro, reels and naturally generated VS](docs/media/host-duel-at-dawn.gif) |

| Purchased Train — 18 s | Dead Man’s Hand — 21 s |
|---|---|
| ![Naturally generated Train sticky Wilds](docs/media/host-train-sticky-wilds.gif) | ![Dead collection finale, Showdown and Base continuation](docs/media/host-dead-mans-hand.gif) |

Every recording starts with fresh-zero boot, continues to reels, opens credit entry and inserts $5,000 through the button APIs. Stake is $2. Train shows a continuous 20–38 second window after its 80× purchase; Duel includes its 200× debit, static intro and VS action. Dead shows the 25–46 second source window, including Showdown and automatic Base continuation. Nothing is sped up or assembled from separate outcomes. [Exact timings, seed, hashes and traces](docs/media/animations.json) · [Reproduce](docs/media/recorder/README.md).

## Controls

| Screen | Large left button | Small right button |
|---|---|---|
| Original bonus overview | Tap: continue to zero-credit reels. | Tap: continue. Hold: settings. |
| Game | Tap: spin/advance, or open credits at zero. During a duel, accelerate without skipping progress. Hold: toggle infinite autoplay. | Tap or hold: stop autoplay and open Menu, initially on Volume. |
| Credits | Tap: increment digit or select INSERT/CANCEL. Hold: previous digit. | Tap: next digit/action. Hold: cancel. |
| Menu | Select highlighted item. | Tap: next item. Hold: return to game. |
| Volume | Raise volume. | Tap: lower. Hold: back without another step. |
| Bonus-buy card | Select Buy/−/+. Buy arms confirmation; a second tap confirms. Holds do not purchase. | Tap: next action, or cancel an armed purchase. Hold: Menu. |

Hold both buttons for two seconds to restart. Every boot resets gameplay, balance, active autoplay and history; preferences remain. This is an offline simulator, with no real deposits, wagers or payouts.

## Start and add simulated credits

The genuine loading artwork appears during asset copying, then the original three-card bonus overview. One tap reaches the unfunded reels. A separate large-button tap opens **INSERT CREDITS** at **$0,000.00**. The next tap increments the highlighted digit. Right moves between digits and INSERT/CANCEL; left edits or selects. Funding adds the amount once without spinning. Zero is rejected; cancel discards the draft. Menu also provides INSERT CREDITS.

| Original overview | Zero-credit reels |
|---|---|
| ![v0.2.17 native overview](docs/media/v0.2.17/overview.png) | ![v0.2.17 native unfunded reels](docs/media/v0.2.17/reels-zero.png) |

| Four-digit editor | First increment |
|---|---|
| ![v0.2.17 native four leading zeros](docs/media/v0.2.17/credits-zero.png) | ![v0.2.17 native first digit increment](docs/media/v0.2.17/credits-first-increment.png) |

These are actual native framebuffer captures, not camera photographs. The funding form is an offline adaptation; casino deposits occur outside the original game. Original startup art uses a uniform circular fit; CPU filtering/RGB565 conversion and missing source entry animation remain limitations. [Startup evidence](docs/evidence/v0.2.15-startup/README.md).

## Original game, paylines and paytable

Hacksaw’s [official game page](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild) explains DuelReels and all three bonuses, and offers **Try it**. Open the original game’s information/paytable view there for its rules and payouts at the selected stake.

The original is a five-reel, five-row game with **15 fixed paylines** and a **12,500×** maximum win. Matching symbols must start on the leftmost reel and continue on adjacent reels. Wild substitutes for ordinary symbols, excluding bonus and VS symbols. Expanded VS reels become Wild; multipliers on the same winning line add before multiplying that line’s payout. Hacksaw lists RTP configurations of **96.38%, 94.55%, 92.33% and 88.42%**; the operator/configuration determines which applies. These are not the simulator’s local RTP figures. [Official source](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild).

### The 15 paylines

![All 15 original payline routes](docs/media/paylines.svg)

These coordinates were extracted from the original 1.75.1 help page’s active row/column markers. All 15 match the implemented routes. Rows run from top to bottom; the diagrams show the path across the five reels. [Extracted coordinates and source hash](docs/reference/paylines-1.75.1.json).

### Current simulator paytable

Amounts below are **multiples of the whole spin stake**, before VS/feature multipliers. They are the current local engine values. The cached original help contains unfilled payout placeholders, so these numbers are **not presented as a verified original numeric paytable**. Use the original game’s live paytable for that comparison.

| Symbol |3 matching|4 matching|5 matching|
|---|---:|---:|---:|
| <img alt="Wild" src="assets/static-sprites/wild.png" width="44" height="44"> |—|—|20×|
| Card symbols: <img alt="Low1" src="assets/static-sprites/low_1.png" width="44" height="44"> <img alt="Low2" src="assets/static-sprites/low_2.png" width="44" height="44"> <img alt="Low3" src="assets/static-sprites/low_3.png" width="44" height="44"> <img alt="Low4" src="assets/static-sprites/low_4.png" width="44" height="44"> <img alt="Low5" src="assets/static-sprites/low_5.png" width="44" height="44"> |0.1×|0.5×|1×|
| <img alt="High1" src="assets/static-sprites/high_1.png" width="44" height="44"> <img alt="High2" src="assets/static-sprites/high_2.png" width="44" height="44"> |0.5×|2.5×|5×|
| <img alt="High3" src="assets/static-sprites/high_3.png" width="44" height="44"> <img alt="High4" src="assets/static-sprites/high_4.png" width="44" height="44"> |1×|5×|10×|
| <img alt="High5" src="assets/static-sprites/high_5.png" width="44" height="44"> |2×|10×|20×|

For example, a local 5× line at a $2 stake returns $10 before reel/feature multipliers. All 15 routes are included in each wager; the stake is not divided by 15 for this table. Bonus scatters trigger features rather than paying through these ordinary symbol rows. [Exact evaluator and PAY data](src/game.rs) · [Local RTP audit](#mathematics).

## Reels, stakes and VS

Five reels/five rows, 15 implemented paylines and 17 stakes from $0.20 to $100, including $8 and$25. The stake ladder is locally supported; a complete server-configured original ladder is unverified. Wilds substitute on ordinary lines. The full paid round is capped at 12,500× stake.

VS can expand into a multiplier-Wild reel. Original body/numeral frames, sequential duels, held final poses and source-derived sound events are active. A tap accelerates without jumping to the end. Winning reel multipliers add in the local calculation. Original server probabilities and action order are unverified.

| Autoplay active | Autoplay stopped |
|---|---|
| ![v0.2.17 native active autoplay](docs/media/v0.2.17/autoplay-base.png) | ![v0.2.17 native stopped autoplay](docs/media/v0.2.17/autoplay-stopped.png) |

The original icon sits beside WIN on the same money row. Its square remains throughout an active autoplay session, including free spins; it does not alternate on a timer. [Original desktop state check](docs/evidence/v0.2.16-autoplay-state/README.md).

## Bonus features

| Feature | Cost | Implemented play | Presentation still unfinished |
|---|---:|---|---|
| The Great Train Robbery |80× stake|10 free spins; sticky Wilds retained.|Authentic separate carriage, rails and focus scenery.|
| Duel at Dawn |200× stake|10 free spins with VS multiplier reels.|Mascot motion, fades and complete entry/exit choreography.|
| Dead Man’s Hand |400× stake|Collection respins reset to three, then three Showdown spins using collected Wild/multiplier state.|Original collection, Showdown and full cinematic presentation.|

The normal trigger uses three matching feature scatters. Purchases use simulated credits at the displayed stake. Opening, arming or cancelling a card does not debit; confirmation charges once. Buy prices do not establish original bonus RTP.

| Train | Duel | Dead |
|---|---|---|
| ![v0.2.17 native Train card](docs/media/v0.2.17/buy-train.png) | ![v0.2.17 native Duel card](docs/media/v0.2.17/buy-duel.png) | ![v0.2.17 native Dead card](docs/media/v0.2.17/buy-dead.png) |

![v0.2.17 native static Duel introduction](docs/media/v0.2.17/duel-intro.png)

The selected original CameraFit introduction is static. Its original four-second mascot loop and entry/exit fades are not active. Backgrounds change by mode; complete animated lighting/transitions remain unfinished.

## Autoplay, menus and saves

Large-button hold toggles infinite autoplay. It continues through bonus introductions, free spins, results and into paid Base play. Menu also offers finite counts and stake-based loss/single-win limits; starting a new infinite run clears those limits. Manual stop, opening Menu or insufficient balance stops autoplay. Normal/Turbo are selectable.

Menu includes stakes, the three buys, history, information, brightness, INSERT CREDITS, sound/music and volume. The version is in its upper-right corner. Default volume is 10%; saved levels, including mute, are retained without a startup cap. Steps are 1% from 0–10%, then 10% above that. Large raises, small lowers, small hold returns. Settings use versioned/CRC-protected storage; active rounds are reset at boot.

| Menu and corner version | Volume |
|---|---|
| ![v0.2.17 native Menu](docs/media/v0.2.17/menu-version.png) | ![v0.2.17 native Volume](docs/media/v0.2.17/volume-ten.png) |

## Mathematics

The current build retains the balanced local model introduced in v0.2.12. An audit of **115 million complete paid transactions** measured:

| Policy | Paid transactions | Estimated RTP | Approximate 95% batch interval |
|---|---:|---:|---:|
| Normal, including triggered features |100,000,000|**97.2698%**|96.0145–98.5251%|
| Train buy, return divided by80× cost |5,000,000|**96.3030%**|96.2186–96.3875%|
| Duel buy, return divided by200× cost |5,000,000|**96.6962%**|96.4636–96.9288%|
| Dead buy, return divided by400× cost |5,000,000|**96.7241%**|96.3413–97.1069%|

Every policy’s 99% batch-confidence upper bound is below 100%. Train’s separate exact local expectation is 96.3501890474%. Individual sessions can return more than 100%. These estimates describe local weights, not a measured device long run or the original game’s theoretical RTP. Proprietary reel strips and probabilities are unavailable. [Parameters, confidence limits and reproduction](docs/MATH_BALANCE.md) · [Historical superseded audit](docs/MATH_AUDIT.md).

Device outcomes use **AES-256 CTR-DRBG**, fresh per-action entropy, fault handling and the default native primitive self-test. Deterministic seeds are for host tests/recordings. Better entropy does not establish correct payout weights or casino certification. The simulator is not certified. [Randomness implementation, checks and limits](docs/RANDOMNESS.md).

## Verification and remaining work

[The release record](release/current.json) identifies the exact source, normal firmware, readback, native checks, host checks, asset hashes and media provenance. [Checkpoint evidence](docs/evidence/v0.2.17-checkpoint/README.md) distinguishes host replay, native framebuffer validation and physical acceptance.

The original-source shader/scene components match extensive captured fixtures and selected complete render passes. They remain experimental and outside live Game; their CPU benchmark improvements are not gameplay-FPS measurements. [Latest accepted renderer evidence](docs/evidence/v0.2.16-certified-filter32/README.md) · [Shader profile](docs/evidence/v0.2.16-gpu-profile/README.md).

Remaining work includes full source-timed scene integration and memory ownership, ordinary green win lines/countups, big-win tiers, feature cinematics, Train scenery, background lighting/transitions and wider audio synchronization. Other texture formats, eye-plane crossings and UV rotation need work. Sustained30+ FPS, optical tearing and complete original-reference visual/audio acceptance are unproven. [54-surface inventory](docs/screens/MATRIX.md) · [Reference coverage](docs/REFERENCE_COVERAGE.md) · [Roadmap](ROADMAP.md) · [Pause/resume handoff](docs/HANDOFF.md).

## Build and installation

```sh
cargo +stable test --locked --all-targets --features rng-self-test
```

Host checks use committed converted assets. Native firmware still depends on the local ESP toolchain/linker/vendor setup; a clean-clone firmware build is unverified. The attached **1,912,432-byte** normal app requires the documented 32 MB layout, matching asset banks and enlarged **OTA0 at 0x200000**. It is not a clean-device installer and does not fit the old OTA1 slot. Do not erase the chip. The generic local `wanted-waveshare.bin` remains historical recovery. [Build/install details](docs/GITHUB.md) · [Release notes](release/notes-v0.2.17.md).

The normal publication schedule is every tenth patch:0.2.20,0.2.30 and onward. This 0.2.17 checkpoint was explicitly requested before a break. Each publication updates source, firmware, README, controls, screenshots, GIFs and verification records. Older evidence retains its actual version.

Original art, animations, fonts, audio and reference excerpts come from official game/demo version 1.75.1. [Attribution and asset scope](docs/ATTRIBUTION.md) · [Official game](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild).

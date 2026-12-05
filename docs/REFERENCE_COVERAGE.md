# Reference coverage

Current local source is **v0.2.19 development**; published and last verified Wanted device build is **v0.2.18**. [Published build and installation facts](../release/current.json) remain authoritative for that release. v0.2.19 compiles but is not flashed or published. The goal is active and incomplete. The historical per-area notes below are not blanket acceptance of current code.

Result entry now uses the original 500 ms text entrance/flicker,250ms background dim and independent numeric view. Zero-win results skip the original countTo's zero-duration count, while retaining presentation/scene budgets. [Executed original timing/curve fixture](../tests/fixtures/feature_result/source.json) · [Current local changelog](../CHANGELOG.md). The cosmetic sample sequence is a deterministic host/native clock hash, not the unavailable original browser sequence; GPU filtering, reel-actor fades, complete exits/audio and hardware acceptance remain open.

Reference material comes from the official [Wanted Dead or a Wild](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild) demo, version1.75.1. The recorded client SHA256 is `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`. [Attribution and resource records](ATTRIBUTION.md)

| Area | Reference-derived material or implemented behavior | Remaining gap |
|---|---|---|
| Rules and mathematics | 5×5 grid, 15 local line routes, Wilds, VS expansion, three feature modes, buy costs and whole-round cap implemented. | Original reel strips, probabilities, multiplier distributions and server action order are unavailable. Local weights are provisional; original RTP is not reproduced. Full numeric paytable parity remains unverified. |
| Cabinet and layout | Original Base cabinet/logo, original mode textures, source Reel translation and near-tangent round fit;61×55cells. | Round HUD/control layout is intentionally adapted. Moving-object pool/UID/depth history is not yet the original complete runtime bridge. |
| Regular symbols | Original static symbols and 415 original win frames with source 35 FPS material. | Full source ordinary-win actor lifecycle, green lines and countup orchestration remain unconnected; existing effects are not claimed to match the complete original sequence. |
| VS duel | All 10 row/winner variants, source body/numeral art, sequential actions, acceleration, held poses, cleanup and audio routes. | Palette/RGB565/binary-alpha body conversion and quantized numeric transforms differ from original GPU output. Offline action generation/order remains local. Native VS performance still misses30 FPS in a tested subset. |
| Train sticky Wilds | Original glow art, clocks/audio, source-backed separate backing/foreground composition and expanded effect bounds. | Heavy effects remain below target; complete moving-object lifecycle/order and physical/reference acceptance remain open. |
| Train scenery | Original blue reel overlay is used; it deliberately has no Base wood. Source carriage/rails/fog geometry is audited and prototyped offline. | The persistent animated carriage, rails and focus shader are not installed. A prototype is not complete scene parity or a30 FPS proof. |
| Duel introduction | Correct static original pose, original fonts/wording/relative layout and literal CameraFit are installed. All 217,156 native pixels match its CPU RGB565 reference. | Four-second mascot animation, original fades/flicker and full continuation choreography remain unfinished on device. |
| Other bonus presentation | Train/Duel free spins and Dead collection/showdown rules are implemented. | Original Train/Dead introductions, collection/showdown/exit cinematics and complete scene/audio choreography remain incomplete. |
| Backgrounds and lighting | Genuine four-mode backgrounds/cabinets are converted and used. Original pulse/dim/transition source is audited. | Original persistent brightness cycle, scene tint/focus effects and complete fades are not connected. |
| Audio |38 original mono clips, source-derived VS/sticky event routes, quiet gain, mute and saved volume settings. | Wider music/event synchronization and physical reference/loudness acceptance remain open. Music-enabled results cannot be inferred from a music-off test. |
| HUD, buys and controls | Original typefaces/colors and buy-card art; source-relative static Duel dialog; physical-button menu/volume/autoplay controls. | HUD sizes, circular placement and two-button navigation are authorized device adaptations, not original HTML UI identity. Custom Phoenix-derived startup/credit entry and revised volume grid are installed and checked. Original Wanted startup mascot/preloader remain unfinished. |
| Autoplay and boot policy | Current continuous-autoplay check completes Duel introduction,10free spins,Summary and the next paid Base spin; manual stop/restart works. | Infinite continuation and fresh-zero boot are explicit user-selected simulator policies. Current checks clear credits/round/history and preserve quiet preferences; historical full-round saves describe older builds. Original cinematic and interrupted-session parity remains open. |
| Full screen coverage | A 54-surface inventory records source states and native gaps. | [The inventory](screens/MATRIX.md) is a labelled historical audit, not a statement that all 54 screens or 17 state classes are finished. |

## Current evidence

- [Selected interface native check](../release/development-credit-start-v0.2.5.json): **c4d5866b**, full app readback verified; consistent four-zero startup/header/amount formatting and calmer credit controls, fresh-zero boot, zero/cancel no addition,1,000+4,000 exactly once, separate first wager, quiet preferences and full Duel10FS→Summary→paidBase. Five UI frames match 217,156 host pixels each; 9,797 HUD/badge pixels and 942 green title pixels match their references. All 9 capture CRCs pass. VS subset 254 intervals averages 35.423 ms, worst 78.605 ms; no 30 FPS minimum/heavy/optical claim.
- [Corrected static Duel fit](../release/development-duel-source-fit-v0.2.5.json): complete native capture matches the independent source-fit565reference. Mascot motion/fades remain absent.
- [Actual device gallery](GAMEPLAY.md) and [capture provenance](media/manifest.json): selected c4d5866b startup/credit UI and paid spin, earlier real spins, buy menus and the static intro; historical/forced diagnostic captures are labelled.
- [Math audit](MATH_AUDIT.md):23million unchanged-engine paid transactions with substantial local RTP discrepancies. No original probability model or retuning is claimed.

The current record may identify a newer installed candidate than these named checks. Each result applies to its own hash/settings/phase; do not silently transfer acceptance to changed code.

## Historical evidence

[v0.2.4 verification](../release/verification-v0.2.4.json), [earlier title/card verification](../release/development-title-card-v0.2.5.json), and earlier diagnostics remain useful snapshots. The rejected first Duel draft was superseded by the installed corrected static fit; old “uninstalled” statements describe that draft only. The generic v0.2.4 rollback binary is not the latest development image.

Framebuffer/CPU oracle matches establish declared target conversions, not original GPU pixel identity, physical panel appearance, complete sound parity or original mathematics. [Release policy](../RELEASE_PROCESS.md) requires keeping these distinctions current.

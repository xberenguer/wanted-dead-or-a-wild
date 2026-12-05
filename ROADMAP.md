# Development roadmap

Latest local build: **v0.2.19**, compiled without flashing. It adds original result-entry text/flicker and background timing, shorter zero-result continuation and bounded redraws. The published and last verified installed build remains **v0.2.18**, with complete app readback verified. The Menu now has the three games plus Settings and always opens on the first game. Shared original-source result screens replace the three generic bonus-complete panels. The main README contains original-game links, the15-payline diagram and a clearly identified local paytable.

Current v0.2.19: 689 host tests/121 executables, 14 worker/metrics tests and 113 original-source observations pass; normal native compilation succeeds. Historical18 completed 40 standalone tests and 27 source/tool steps. Its native menu and Train result/continuation checks passed. The following Duel run stopped after autoplay became inactive; its cause is unresolved, and Duel/Dead results still need a clean native check. Full optical/audio acceptance and sustained 30 FPS remain open. [Correction evidence](docs/evidence/v0.2.18-menu-results/README.md) · [Break handoff](docs/HANDOFF.md).

The user resumed the full-fidelity goal on December4 and requested progress without the device, plus bullet-point changelogs for each update. Version numbers do not establish feature completion; the remaining work can extend well beyond 0.2.35. The source renderer remains experimental and outside live Game. Retained historical comparisons are linked from the README and changelog, not current gameplay-FPS claims.

## Work order through v0.2.35

This is a provisional work order, not a promise of completion in a specific patch. Source findings, dependencies and actual device results may split or move tasks. Performance work continues throughout. All evidenced screens/transitions remain in scope; unavailable server configuration stays explicit.

| Version | Planned work |
|---|---|
|v0.2.11 — shipped locally|Retained reel/VS ownership through the checked feature transitions. Historical ownership integration; see current evidence above.|
|v0.2.12 — shipped locally|Balanced local probabilities with the 115M complete-paid-round audit. Original win-line/countup actor ports remain source-only integration.|
|v0.2.13 — shipped locally|Move the menu version to its upper-right corner. Complete original win presentation and source quick-stop remain open.|
|v0.2.14 — shipped locally|Add authentic WILD/free-spin tile sequences. Further world/camera/UV/shader/art/raster ports and performance trials remain experimental.|
|v0.2.15 — shipped locally|Original loader/progress and bonus overview, one tap to zero-credit reels, then direct custom-credit entry. Source camera-fit animation remains incomplete.|
|v0.2.16 — historical|Original autoplay/stop icon beside WIN on the existing HUD row; retain readable money values and controls. Complete Duel choreography remains open.|
|v0.2.17 — published break checkpoint|Source/firmware/showcase checkpoint; source renderer remains experimental.|
|v0.2.18 — corrections|Four-item Menu with first selection; shared source-derived bonus results; original-game/payline/paytable documentation.|
|v0.2.19 — local development|Original result-entry text/flicker and background timing; shorter zero-result autoplay; bounded entry/number redraws. Native acceptance remains pending.|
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

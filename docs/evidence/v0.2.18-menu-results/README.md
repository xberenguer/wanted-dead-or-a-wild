# v0.2.18 menu and result corrections

Production source: `9f3b9ac70282c2d2b605a705cc7183d3c742d26e`.
Normal app SHA256: `3befa08da6faf8c4ddfa0186bba5959b1abf78beb17149e0869bcee7af7d4b8f`.

## Completed checks

- 686 host Rust tests in 120 executables, 40 standalone firmware tests and 27 source/crypto/math/tool workflow steps passed. Warnings remain. The bounded retry is the complete passing host run; an earlier unbounded build ran out of disk and is not a test pass.
- Complete programmed-envelope readback, twelve protected spans and fresh mapped-app proofs passed. Installation is app-only; no partition, selector or external asset writes.
- Actual public-button navigation on normal v0.2.18 captured startup, zero credits, first increment, the four-item menu, Settings starting on Volume, reopened Menu selecting the first feature, and Train/Duel buy cards.
- A genuinely purchased Train completed ten free spins, displayed the complete $50.80 result at $1 stake, matched all 217,156 pixels of a separately parameterized host result frame, and resumed the next paid Base spin with infinite autoplay retained.

## Incomplete native suite

[The raw attempt](interrupted-native-attempt/checks.json) remains **passed:false**. During the following Duel run, autoplay changed from 65535 to 0 at a Ready→Spin transition. The assertion stopped the run. Cause is unresolved; physical input is one possibility, not an established explanation. Duel and Dead result/continuation checks for18 remain pending. USB disappeared before a clean retry. Do not interpret the completed prefix as a complete three-mode native pass.

The finally block restored saved audio preferences and fresh-zero Game: volume 100%, sound on, music off, credits 0, autoplay 0. That is the user's saved level, not the factory default, which remains 10%. Physical audio quality is not established by counters.

## Result source and scope

The shared result renderer uses original1.75.1 source anchors, Sancreek text/font atlas and colored numeric atlas, a two-second countup, actual free-spin count and complete settled round return. CPU font/alpha/RGB565 conversion is an approximation. Random source flicker, fades and complete sound timing remain unfinished. Host/native agreement proves implementation consistency, not original GPU/optical identity.

[Host previews](../../media/v0.2.18-host) use real public feature purchases with a disclosed deterministic seed, not physical captures. The local preview harness and its trace are retained here; its reference option supplies the observed native mode/amount/count to the same host renderer, not an independent original-game oracle.

Four silent host GIFs use continuous public-input recordings at 30 source FPS, totaling 73 seconds. The Dead window is 27–48 seconds and includes the longer original-style result countup. This clock is not hardware FPS. Exact source, recorder snapshot, encoder logs and actions are in [animations.json](../../media/animations.json).

Payout weights, outcome service and save format are unchanged. The existing115M-transaction audit remains a local-model result, not original server RTP or certification.

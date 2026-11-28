# QA2 native bonus continuation

Actual installed **0.2.10-qa.2**, app SHA256 `7f99ded2617323b0113957fbe7301561ccb6aec6477b5a4cb680b20dc22de1de`. Fresh mapped-slot/ELF nonce proof precedes every case. These are generated outcomes from the native cryptographic service, purchased through ordinary button-equivalent USB controls; no forced grids or feature commands. Each case boots fresh, inserts $5,000, retains the displayed $1 stake and confirms exactly one purchase. Sound is on, music off, volume 1%.

| Purchase | Cost | Autoplay reaches next paid Base spin | Partial-motion intervals | Average | Worst partial interval at end |
|---|---:|---|---:|---:|---:|
|Train|$80|Yes|1,092|30.51 FPS|50.427ms|
|Duel|$200|Yes|1,220|36.30 FPS|70.201ms|
|Dead Man's Hand → Showdown|$400|Yes|654|36.58 FPS|35.664ms|

The Duel VS subset contains127 intervals totaling4,558,317µs: **27.86 FPS**, below target. Averages use cumulative panel-completion counter deltas between consecutive samples in the same non-Base mode. Mode transitions, full frames and scene entry are excluded. Worst intervals are the cumulative partial-motion worst observed by the end of each fresh-boot case; they are not limited to a particular subphase. Sampling includes status-query overhead. This is neither optical footage nor a minimum-frame-rate claim, and does not cover the heaviest Train glow arrangement.

All cases keep infinite autoplay active throughout the feature, include a new entropy capture before purchase debit, and continue into a genuine paid Base spin. There are no reported RNG faults, audio underruns, background/compact/effect/VS/store errors or preference-accounting errors. The controlled final reboot returns to zero credits with autoplay off.

**Open ownership gap:** Train retains the source-backed reel owner without faults. Duel and Dead each invalidate it with `Some(Unsupported)` and use the existing fallback thereafter, including the next Base spin. Successful financial/autoplay continuation does not establish source-backed reel ownership across all feature transitions. No attempt was made to hide or reseed that missing identity history.

[Machine-readable states, costs and counters](native-checks.json). These checks apply to QA2, not a later normal release image.

# Original feature-return transition

`source.json` retains the unchanged1.75.1 `Uc` body and TweenConfig, bound to the official-client SHA256. `node tests/fixtures/feature_exit/probe.cjs` executes them against an instrumented scene/future boundary and checks12 events plus9 opacity samples.

The source removes featureSplash immediately, starts a500ms fade from the settled0.65 scene opacity to black, and schedules its callback at500ms. That callback restores Base mode, reel/background art and full actor opacity, starts a separate500ms scene fade to1, and resolves continuation immediately. It does not wait for the second fade to finish. Current-grid identity is preserved by the observed setReel call.

The Rust checks compare the source callback and curve with actual application transitions, manual/automatic continuation, repeated presses, clock wrap, no-wager boundaries and transactional outcome faults. Full/compact frame comparisons and the external-overlay boundary verify that the final fade includes late VS graphics while preserving the adapted HUD. These are source/timing/composition checks, not original GPU or optical acceptance.

`--write` was used only to establish this new fixture. Normal runs and CI compare without regenerating expectations. Earlier result-entry source fixtures remain unchanged. Original reel-actor pre-result fading, full feature cinematics and audio synchronization are still separate unfinished work.

# Original mask-relative cell delays

The probe executes literal ReelGridConf construction and the no-pattern branch
of getCellDelays. Controlled 5×5 grid/map leaves and visual samples are explicit.
Every captured Wanted symbol-animation registration uses this branch, with
row/base/random delays zero and column delay either 0 or .05. The source counts
distinct occupied rows/columns **including the current selected coordinate**.
Thus the first selected column gets .05, and sparse physical reel positions do
not imply the same delay as their zero-based indices.

6,546 cases / 48,108 visual sample calls cover rectangular occupied-coordinate
combinations, every single cell and irregular masks across six timing profiles.
All selected delay f64 bits and sample-call counts match. Profiles with row,
base and random delay are structural inputs, not claims about original outcomes.
The original still calls Math.random for each selected cell when its multiplier
is zero. The native helper takes a supplied visual sampler and consumes no game
outcome RNG. Distance-pattern branches are not asserted by this fixture.

```sh
node tests/fixtures/presentation_grid/probe.cjs
cargo +stable test --locked --offline --test presentation_grid
```

CI compares frozen goldens; --write refuses an existing file. Source hashes and
UTF-8 offsets bind client 1.75.1. Tests also bind the corrected sparse-mask clock
helper to the source-derived delays. The full-width regular helper assumes all
five columns are selected. Neither helper replaces the retained SymbolAnimator
or the still-pending complete presentation/activity/render integration.

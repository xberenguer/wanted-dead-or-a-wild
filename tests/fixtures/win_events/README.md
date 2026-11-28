# Unchanged local evaluation baseline

`evaluate-v011.rs` retains the exact local payline/paytable definitions,
line/evaluation structs and evaluation function from the v0.2.11 production
source commit recorded in `provenance.json`. `check.py` verifies the original
Git blob, literal fragments and fixture hash without regenerating anything.

The Rust test compares all existing payout/mask/order fields in 16,065 cases:
11 symbols × 32 multiplier-column masks × 17 admitted stakes × two feature
factors, 4,096 deterministic mixed grids and one out-of-ladder rounding case.
The new base-amount metadata must not change any old monetary result. Separate
cases exercise every VS-column mask/stake, native grouping/text conversion,
invalid input admission and ledger/RNG isolation.

This is a regression against the simulator's previous local model. It does
not recover original server event ordering, reel strips, probabilities or RTP.

```sh
python3 tests/fixtures/win_events/check.py
cargo +stable test --locked --test win_events
```

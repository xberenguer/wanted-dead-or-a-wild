# Balanced local mathematics — v0.2.12 model

Retained unchanged in the v0.2.17 checkpoint. Its source-fingerprint gate passes; see [current checks](evidence/v0.2.17-checkpoint/source-checks.json).

Normal paid play and all three bonus buys now have measured returns below 100%.
This is an explicitly **local simulator rebalance**, not recovered original
Hacksaw mathematics. Original reel strips, outcome weights and joint
distributions remain unavailable.

## Final independent audit

The final production Rust source completed **115 million paid transactions**:
100 million normal rounds and five million purchases of each feature. Each
policy used 20 separately seeded batches, distinct from the calibration pilots.
All triggered free spins, collection resets and Showdown spins completed before
a paid round was counted. Buy returns use the full 80×/200×/400× purchase cost.

| Local policy | Estimated RTP | Approximate 95% batch interval | 99% batch upper bound |
|---|---:|---:|---:|
| Normal paid rounds, including triggered features | **97.2698%** | 96.0145–98.5251% | 98.9857% |
| The Great Train Robbery buy | **96.3030%** | 96.2186–96.3875% | 96.4185% |
| Duel at Dawn buy | **96.6962%** | 96.4636–96.9288% | 97.0141% |
| Dead Man's Hand buy | **96.7241%** | 96.3413–97.1069% | 97.2474% |

These intervals describe Monte Carlo uncertainty under the deterministic host
backend. They are not exact theoretical bounds or on-device long-run
measurements. An individual session can return more than 100%. Device entropy
remains AES-256 CTR-DRBG; payouts are not adjusted against a player's balance,
losses, history, seed, run length or audit status.

Train also has an independently derived exact expectation of **96.3501890474%**
for this local independent-cell model. The rational calculation accounts for
sticky retention, all 15 lines, the best eligible Wild substitution and all ten
spins. Shared lines need not be independent for linearity of expectation.

## Changes

All chances below are per 10,000 eligible draws. Existing regular-symbol and
multiplier-value weights, line paytable, 15 routes, feature durations, buy
prices, stake ladder and 12,500× whole-round cap remain unchanged.

| Parameter | Old local model | Balanced local model |
|---|---:|---:|
| Train new sticky Wild | 250 | 602 |
| Duel VS | 220 | 281 |
| Dead collection Wild | 140 | 122 |
| Dead collection multiplier | 100 | 90 |
| Each matching Base feature scatter | 70 | 75 |
| Base VS | 28 | 28 |

These values were selected to balance this simulator. Footage and official
rules establish observable mechanics; they did not supply these probabilities.
The official free demo loaded, but the direct configuration request returned
HTTP 403. No demo outcome sample or original bonus-specific RTP was obtained.
Historical footage observations remain structural/visual evidence, not a
statistical original-game sample. No replacement server or access workaround
was used.

## Accounting and regression checks

The engine asserted one exact debit, complete payout/history reconciliation,
the cap, bounded operations and no cue overflow for every transaction. An
independent Python checker recomputed turnover, award sums, batch/aggregate
counts, exact rational sample variance, both confidence limits and all six
compile-time source fingerprints. It refuses incomplete policy coverage,
reused batch seeds, small pilots and a 99% upper bound at or above 100%.

All **529 Rust tests in 82 executables** pass. Ten Python balance-admission
tests cover the audit and rejection paths. The natural-trigger autoplay test
uses a newly identified Duel seed for the changed scatter distribution; it
still requires all ten spins, one paid debit and automatic paid continuation.

[Raw final audit](math-balance-2026-11-28.json) ·
[Independent verification](math-balance-verification-2026-11-28.json) ·
[Original unbalanced-model audit, retained historically](MATH_AUDIT.md)

```sh
cargo +stable run --release --locked --offline --bin math-audit -- \
  --batches 20 --base-rounds-per-batch 5000000 \
  --buy-rounds-per-batch 250000 --threads 4 --bet-cents 200 \
  --seed 0x66696e616c303031 --output audit.json
python3 tools/check_math_balance.py audit.json
python3 tools/train_expectation.py
python3 tools/test_check_math_balance.py
```

Changes to the probability model require a fresh complete-round audit. Matching
an average return does not verify original hit rates, tails or certification.

# Native mathematics audit — 27 November 2026

**Historical model:** the figures below describe the original unbalanced local
parameters, including published v0.2.10 and installed v0.2.11. Development
v0.2.12 replaces those weights with the [balanced local model and new
115-million-transaction audit](MATH_BALANCE.md). This report and its raw results
remain unchanged historical evidence; they do not describe the rebalanced model.

**The current simulator's mathematics does not reproduce the original game's mathematics.** Across 20 million complete paid Base rounds, measured RTP was **104.7073%**. Across one million purchases each, Train returned **14.3139%**, Duel **56.5300%**, and Dead Man's Hand **202.0446%** of their native purchase costs. These are results of the unchanged local Rust parameters. This audit did not retune those parameters.

## Measured model versus verified original figures

| Policy | Complete paid transactions | Native cost in base stakes | Measured native RTP | Approximate 95% batch interval | Original primary evidence |
| --- | ---: | ---: | ---: | ---: | --- |
| Base, including every triggered feature | 20,000,000 | 1× | 104.7073% | 102.5012–106.9133% | Published RTP variants: 96.38%, 94.55%, 92.33%, 88.42% |
| The Great Train Robbery buy | 1,000,000 | 80× | 14.3139% | 14.2728–14.3550% | Feature-specific RTP not established in this audit |
| Duel at Dawn buy | 1,000,000 | 200× | 56.5300% | 56.1975–56.8625% | Feature-specific RTP not established in this audit |
| Dead Man's Hand buy | 1,000,000 | 400× | 202.0446% | 200.7181–203.3711% | Feature-specific RTP not established in this audit |

The [official Wanted page](https://www.hacksawgaming.com/games/wanted-dead-or-a-wild) publishes those Base RTP variants, 15 paylines, a 5×5 grid, 12,500× maximum win and its own 4/5 volatility rating. It does not identify a selected demo configuration or disclose the weighted outcome model. Separately, the user's original-menu screenshot confirms prices of $80/$200/$400 at a $1 stake, matching the 80×/200×/400× native purchase costs. Original bonus-specific RTPs remain unverified; the visible purchase prices do not establish those RTPs. Secondary RTP numbers are not substituted for missing original configuration.

The native Base interval excludes every published RTP variant. Dead's mean return exceeds twice its purchase cost; Train's return is very low relative to its 80× cost. These are material fidelity gaps. Original artwork, structural mechanics and a matching maximum-win ceiling do not establish probability parity.

## Frequencies and variability

“Hit” means any positive payout. “Small payout” means a positive payout below the **whole paid transaction cost**. “Net losing” includes zero returns and small payouts. For buys, returning some credits can therefore count as both a hit and a net loss.

| Native policy | Positive payout | Zero payout | Small payout | Net losing | Reached 12,500× base-stake cap |
| --- | ---: | ---: | ---: | ---: | ---: |
| Base | 19.001105% | 80.998895% | 14.760230% | 95.759125% | 405 / 20,000,000 |
| Train buy | 98.990200% | 1.009800% | 97.933100% | 98.942900% | 0 / 1,000,000 |
| Duel buy | 98.386800% | 1.613200% | 86.060400% | 87.673600% | 79 / 1,000,000 |
| Dead buy | 78.735100% | 21.264900% | 60.225300% | 81.490200% | 29,880 / 1,000,000 |

Base triggered a feature in 42,255 rounds: **0.211275%, approximately 1 in 473.32**. Counts were 13,946 Train, 14,122 Duel and 14,187 Dead. The measured cap frequency in Base was approximately 1 in 49,382.72. These are native-model estimates. Original hit, trigger and maximum-win probabilities remain unverified; a conditional Germany-only display value in the cached client is not used as global odds.

Sample variance of `payout / paid cost` was 4,860.633117 for Base, 0.043218 for Train, 3.453394 for Duel and 38.766877 for Dead. Their standard deviations were respectively 69.718241, 0.207890, 1.858331 and 6.226305 paid costs. These numerical measures are not the original developer's ordinal volatility scale.

Base RTP contributions were 40.601400 percentage points from Base awards, 0.791932 from Train, 7.913473 from Duel and 55.400448 from Dead's Showdown. The large Showdown contribution identifies an important area for future model review; it is not proof of a particular original replacement probability.

## Accounting and verification

The tool calls the actual public `Game::spin`, `buy`, `tick` and `activate` methods. It uses no replacement outcome generator. Each paid transaction ends only at Base/Ready after all triggered free spins, Collect resets, Showdown, Intro and Summary transitions complete. Intro/Summary are continued through their public activation; rendering and art waits are unnecessary for this ledger audit. Native VS presentation is ticked to completion.

For **every one of the 23 million transactions**, assertions checked:

- Exactly one debit: one Base stake or one 80/200/400-stake purchase. Free spins add no wager.
- `credits_after − credits_before + paid_cost = round_win = sum of credited award components = recorded history return`.
- A single completed history entry, retained Base WIN, no payout over 12,500× the base stake, and zero cue-queue overflows. Cues are drained after every public operation.

Each batch began with 10¹⁵ cents and a 200-cent base stake. Default turbo/quick-stop actions were not enabled. A 100,000-operation per-round guard fails the audit rather than discarding a long outcome; the largest observed round needed 522 operations.

Seven tool tests cover manual zero/small payouts, a triggered feature inside one paid Base round, all three purchase costs, partial remaining-cap settlement, statistical denominators, standard SHA256 vectors and timing independence. Independent Python checks recomputed exact aggregate sums and rational sample variance, checked all 80 batch checkpoints and distinct seeds, and reproduced the confidence intervals. A separate 26,000-transaction smoke run at 1,000 ms and 100,000 ms steps produced identical cash results, outcome counts and final RNG states. All checks passed.

## Current local probability policy

These parameters are source observations, not recovered original probabilities:

- `Game::random` uses unchanged rejection-sampled xorshift64*. The regular-symbol helper chooses groups with weights 65/20/12/3, then uniformly within groups: each low symbol 13%, each middle symbol 10%, each upper symbol 6%, and the top symbol 3%. These are conditional helper probabilities, not unconditional visible-cell frequencies.
- Base tests VS at 28/10,000, each scatter at 70/10,000, and Wild at 30/10,000. VS is limited to one per column, so cell outcomes should not be treated as unrestricted independent VS placements. Pending scatters are determined before VS expansion.
- Train retains existing sticky Wilds and tests new eligible cells for Wild at 250/10,000. Duel tests VS at 220/10,000, retaining the same per-column limit. A VS expansion must participate in a win to trigger.
- Collect generates Wild at 140/10,000, multiplier at 100/10,000, otherwise Blank. Pickups reset its three-spin counter. Showdown samples the collected Wild positions without replacement.
- Multiplier selection allocates 85% uniformly to 2–10, then 10% to 20, 3.5% to 25, 1.3% to 50 and 0.2% to 100. The multiplier values alone do not verify those weights against the original.

## Uncertainty and original-math gap

Each policy uses 20 distinctly seeded batch replicates. Base has one million paid rounds per batch; buys have 50,000 each. The reported interval is the mean of equal-size batch RTPs ± `t(19,0.975) × sample_sd(batch_RTP) / sqrt(20)`, with critical value 2.093024054. It estimates Monte Carlo uncertainty under this deterministic PRNG sampling policy. It does not cover model error, missing original configuration, certification or future behavior after parameter changes. Short runs can differ substantially because the return distribution has rare large payouts.

Hacksaw describes keeping backend game logic and mathematical configuration in its RGS. Its stated internal process includes at least ten billion rounds **per mode**, followed by external testing covering RNG behavior, advertised payouts, rules and software behavior. This is company process evidence, not a released Wanted probability sheet or a universal minimum sample requirement. Our local audit is much smaller and measures another model. [Hacksaw prospectus, pp.36 and44](https://www.hacksawgroup.com/en/wp-content/uploads/sites/2/2025/05/Hacksaw-AB-Prospectus-16-June-2025.pdf#page=44)

Unobtained inputs include the selected original configuration, full numeric paytable, weighted reel/stops model, multiplier joint distributions, feature/collection/placement probabilities, buy initialization and complete rounding/currency rules. Cached official help contains unpopulated RTP/hit/feature-buy placeholders. Matching one advertised RTP through local tuning would still leave hit rates, tails and feature behavior unproved. No such tuning was performed.

## Industry-quality benchmark

The [UK Gambling Commission RTP guide](https://www.gamblingcommission.gov.uk/licensees-and-businesses/guide/page/how-to-calculate-return-to-player-rtp) calculates actual RTP from winnings divided by turnover and explains why volatility and sample size affect its uncertainty. Our whole-paid-round denominator and variance checks address that measurement problem; they do not identify the original theoretical model.

[UKGC RTS7](https://www.gamblingcommission.gov.uk/strategy/remote-gambling-and-software-technical-standards/rts-7-generation-of-random-outcomes) addresses statistical randomness, unpredictability, seeding/scaling, faithful outcome mapping and rules. The native public deterministic xorshift implementation and reproducible seeds are **not proof of unpredictability or certification**. Rejection sampling addresses scaling bias, not those other properties. This audit verifies accounting and empirical RTP, without establishing original math identity, a full RNG test suite or laboratory certification. These regulated-gambling documents are quality benchmarks here; this report makes no licensing-requirement claim about the private offline simulator.

## Reproduce and provenance

Run from the repository root with stable Rust and the existing offline cache:

```sh
cargo +stable test --release --locked --offline --bin math-audit
cargo +stable run --release --locked --offline --bin math-audit -- \
  --batches 20 --base-rounds-per-batch 1000000 \
  --buy-rounds-per-batch 50000 --threads 4 --step-ms 100000 \
  --seed 0x57414e5445442026 --bet-cents 200 --output audit.json
```

`audit.batches/` contains independently reviewable checkpoints. Output ordering is deterministic; wall time is not. `--policy base|buy_train|buy_duel|buy_dead` isolates a policy. SHA256 values are computed from **compile-time source bytes**, so a later checkout edit cannot silently relabel the measured model. The three model files matched baseline commit `0feed40`, associated with the regular audio-fixed app; no device flashing was part of this audit.

| Compiled file | SHA256 |
| --- | --- |
| `src/game.rs` | `f0d739bce490231555b9b3d6450512050c4c03ae2f80d20426ae4bb3e721ed05` |
| `src/duel.rs` | `6b49520a38510a5fe8beeb4b8f3a7e4bc705cf87307da24d78003cbfd333657b` |
| `src/reel_motion.rs` | `910ec4af1ad0a9b27c76622cdf9bcf1b64399da98db5887eacf6f6e7634485e2` |
| `tools/math_audit.rs` | `a15bc209caf3d54fa6ccc2a26ab35533452d4be534e6288e64c9029275f956b7` |

The [complete run and all80 batch results](math-audit-2026-11-27.json) have SHA256 `d2582793d2870240c4a1b28f8d5981d0026c18f4fed7e69f46d8e05eaa5f795f`. [Independent verification](math-audit-verification-2026-11-27.json) records exact checks and the separate timing smoke run. Local work evidence remains in `work/math-audit/`; primary-source retrieval/cached-client uncertainties are recorded in `work/math-primary-research/` at the workspace root. External primary URLs were checked27November2026. Pilot estimates are excluded from the reported results.

# Original ordinary summary inputs

This compare-only fixture executes literal client 1.75.1 `summarizeWins` and
`Za`, plus the literal `sequenceWins` currency/factor prefix ending before its
financial mutation. `source.json` records the source SHA256, snippets and
offsets. Grid methods come from the already pinned original `Pc` fixture.

There are 243 controlled semantic-input cases, including empty input,
asymmetric masks, mixed counts, large Int64 cent amounts, and per-win floating
point factors whose sum differs from dividing the total once. The genuine
constructor supplies null symbol/multipliers and **baseWinAmount="0"**. Ordinary
center=true initializes all 25 mask bits; counts and amounts sum in input order.

Int64 parsing/string conversion, plain-object copy and tier lookup are explicit
leaves. Tier thresholds `[0,1,10,100,1000]` are controlled harness inputs; tier
results are not used to assert the native adapter. The deterministic case
generator is not the game's entropy source. These are not original server
outcomes, probabilities, a payout simulation or a full renderer.

The binary was frozen solely from JavaScript before Rust assertions. The full
readable export is reproducible; its SHA256 is in `provenance.json`. No Rust
output determines a source baseline.

```sh
python3 tests/fixtures/win_run/replay.py target/win-run-source
cargo +stable test --locked --test win_run --test text_layer
```

Replay validates hashes, uses the shared fresh-export guard, and compares bytes
without modifying the frozen fixture. Exports belong inside repository
`target/` or workspace `work/`, never fixtures or assets.

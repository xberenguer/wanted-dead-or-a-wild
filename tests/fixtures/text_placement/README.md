# Original win-text placement

This compare-only corpus executes literal original `el.getValArea`,
`el.position` and the `gd.start` prefix from client 1.75.1, SHA256
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
The prefix stops at the actual CountupConfig constructor argument, recording
its position before any rendering. Array iteration, signals, resource creation
and positive currency parsing are declared leaves. Timing, eligibility,
futures, camera fitting and GPU behavior are not tested by this fixture.

There are 5,280 cases: 160 nonempty row-major masks, three explicitly supplied
symbol sizes and all eleven registrations. Singleton, full, row and asymmetric
sparse masks distinguish a bounding-area midpoint from a centroid. Original
offset assignments are retained with their UTF-8 source positions and hashes;
all eleven are `(0, 0, 0.1)`. The separate `gd.start` Z addition produces 0.2.
The port takes actual cell size as an input; it does not choose a camera scale.

The binary was frozen from JavaScript, never from Rust. Empty/invalid masks
are rejected by the native port rather than producing a guessed anchor.

```sh
python3 tests/fixtures/text_placement/replay.py target/text-placement-source
cargo +stable test --locked --test text_placement
```

Replay verifies hashes and exports only to a fresh directory outside fixtures
and assets. It compares bytes and cannot overwrite the frozen corpus.

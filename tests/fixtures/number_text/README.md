# Retained original NumberElement glyphs

The corpus executes literal original `eu.set_value`, `eu.update` and
`Wu.showChars` from client 1.75.1, SHA256
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
`source.json` records exact UTF-8 offsets, sizes and fragment hashes. The pinned
`text_presentation` harness executes the original gd start/end, entity systems,
controller and vector code. Only its numerical resource stand-in is replaced.

All 42 cases / 2,319 frames record both actual glyph strings and the original
retained centering, left/right bounds, height and width. Atlas canvas dimensions
come from the source-verified countup metadata. Amounts use an explicitly
supplied two-decimal period configuration with no grouping separator;
multipliers use the original `x` prefix and no decimals. This corpus tests that
configuration, not every possible runtime money format. Other formatting cases
remain covered by the separate literal NumberElement formatting tests.

`number-source.bin` was frozen from original JavaScript execution. Rust never
generates it. The test applies actual controller number callbacks to retained
font owners and compares every frame. Reproduce with a fresh external directory:

`number-order-source.bin` separately retains the chronological publications and
live forced Set calls from those same original executions. Hidden measurement
clone calls are excluded by their actual names. The Rust check compares every
callback and its frame across all 42 cases, including the transition from the
controller queue through its retained Actor boundary.

```sh
python3 tests/fixtures/number_text/replay.py target/number-resource-source
cargo +stable test --locked --test number_text --test countup
```

Replay checks manifests first and only compares; it cannot rewrite the frozen
fixture. The engine still uses declared 0.14-unit controller geometry and
disabled fitting. Glyph layout executes the real font planes independently.
These checks do not establish live native transforms, camera fitting, GPU
pixels, physical frame rate or a completed gameplay presentation path.

# Original presentation lookup keys

`source.json` pins literal `rl.id` and `sr.reduce`, their byte offsets and SHA256
values in the cached official 1.75.1 client. `probe.cjs` executes those functions
to produce all 808 expected keys. Rust output is never used to create a golden.

Coverage includes null/string symbols, retained lexemes, row-major masks,
counts, amounts, supplied position components, null/empty multiplier arrays,
reversed multiplier lists, reversed concatenated payline IDs and their
intentional collisions. Inputs stay in the declared native integer-array
domain. Arbitrary JavaScript numeric formatting or proprietary server metadata
is not reconstructed.

The binary has `WKEYSC01`, a little-endian case count, then input fields and the
literal expected UTF-8 key. Strings have u16 byte lengths; a symbol length of
65535 means null. Position has a presence byte and two strings. Arrays have a
presence byte, u8 length and u16 elements. The final string is the source key.

Run compare-only replay into a fresh task-owned directory:

```sh
python3 tests/fixtures/win_keys/replay.py target/win-key-source
```

Both the replay and direct probe reject symlinked or out-of-scope exports and
refuse existing output files. Frozen fixtures are not overwritten. Native tests
also exercise key leases through replacement, actual Removed callbacks,
resource teardown and a genuine captured paid-win text sequence.

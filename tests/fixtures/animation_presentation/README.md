# Original per-symbol presentation flow

`probe.cjs` executes literal `SymbolAnimation.presentSymbol`, `G.or`, `G.first`,
Kc instance methods and Component timer methods from cached client 1.75.1.
All pinned functions have SHA-256 hashes. The cached client hash is
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.

Two calls share one registration and its instance dictionary. Twenty-four
input modes and ten callback policies yield 240 cases / 6,244 snapshots.
They cover undefined/null/finite/zero override duration, unset animator duration,
ready and pending symbol futures, zero/delayed publication, missing current
instances, replacement during activation/play/publication, changed shared loop
state, nested component update and repeated future signals. Source finite values
are compared by f64 bits; NaN is compared as NaN without a payload assertion.

Model activity, animator playback and publication leaves are controlled and
logged. One-shot and lazy future leaves expose status, cancellation and immediate
ready callbacks, so the literal first/or methods execute. They do not reproduce
the complete original future classes, callback trampoline, or arbitrary subscriber
insertion order. The fixture attaches the cell continuation after both calls
return, rather than pretending it was attached during playback.

`timer_edges.cjs` independently executes literal Component.after/update for NaN,
positive/negative infinity, negative delay and signed zero. Its nine snapshots
verify callback-time array length, removal skips and timers that remain queued.

```sh
node tests/fixtures/animation_presentation/probe.cjs
node tests/fixtures/animation_presentation/timer_edges.cjs
cargo +stable test --locked --offline --test animation_presentation --test symbol_animation
```

Both probes compare frozen files. `--write` refuses existing output. The Rust
integration test also uses the actual retained SymbolAnimator, pooled-object
activity ledger, common instance owner and shared timer queue, with real clip
metadata and opposite requested/effective loop flags.

Kc.start cell selection, presented markers, parent gate/show joins, full-scene
rendering, original odds and device frame rate are outside this fixture.

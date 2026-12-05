# Original animation registrations and descriptor isolation

`compare.cjs` executes the captured Wanted setup and literal dd constructor
against declared Kc/grid storage. It compares all68 named-animation registrations,
17 requested names, original undefined/0.8 durations, bring-to-front and the
constructor's actual hasEndDuration=false. The native input catalog includes
BLANK; the original named catalog has no BLANK animation. Its explicit missing
request must never be relabelled as DEAD_1 or another card.

The source SHA/constructor byte offset and reused catalog/owner hashes are in
`source.json`. A second check executes original getAnimations twice and actual
setSpeed against controlled mapped-entry insertion/removal. Its seven snapshots
prove per-object and per-alias speed isolation, no-op unmapped speed changes,
retention of descriptor speeds after map removal, and independent sticky defaults.
Mapped insert/removal is a declared leaf; this is not original full playback or
GPU/whole-scene/native-FPS evidence. Existing full SymbolAnimator and source
catalog fixtures remain unchanged.

```sh
node tests/fixtures/symbol_registrations/compare.cjs
cargo +stable test --test symbol_registrations --test actor_catalogs --test tween_runtime
```

Default scripts compare only. The first independent-catalog source export and
its one-off export script are retained privately in work/win-actors. No old
source golden was regenerated. Rust's windowed descriptor store is additionally
compared against two separate full Catalog objects through real retained plays,
aliases, delays, speeds, overrides, cancellation and repeated scope resumptions.
The snapshot test also compares the seven literal original speed observations.

The immutable native frame/config domain is captured by symbol_catalog. Only
original play's first-tile/name assignment and mapped setSpeed FPS edits are
persisted by the bounded store. Unsupported foreign descriptor-shape edits are
rejected rather than silently discarded. Sparse speed capacity never evicts
another object; complete native scene/lifetime admission remains separate.

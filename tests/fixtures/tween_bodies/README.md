# Original tween body and ending callbacks

`probe.cjs` runs literal original xd.presentSymbol/end/calculateTweenData,
the actual xd constructor, Kc dictionary/instance methods, G maps/joins, target
accessor, phase grid selection, grid each/resize/map and mask delays. Five newly
captured functions have exact UTF-8 offsets/hashes in `source.json`; reused
source fixture files have pinned hashes. Templates come from the original
registration capture. All native inputs are row-major 5×5 grids.

The 600 cases / 22,063 ordered events cover ten distinct recipes, missing
instances/targets, null/ready/pending tween returns, raw false cancellation,
unobserved mapped futures, silent publication timers, omitted/null durations,
NaN metrics, target aliases and grid mutation/replacement during traversal.
They include reentrant instance replacement, end, component update and caller
completion. Original Win argument IDs differ from replacement instance IDs.
Active references, dictionary/signals, metrics, timers, random draw counts and
returned readiness, including mapped status during raw deactivation, are compared at every recorded boundary.

Run from the repository root:

```sh
node tests/fixtures/tween_bodies/probe.cjs
cargo +stable test --test tween_bodies --test tween_runtime \
  --test animation_starts --test presentation_instances
```

The replay is compare-only by default. An optional new export filename directly
under private `work/tween-bodies/` records a separate source run; existing files
and other paths are rejected. Older 300-case and expanded identity-free runs
remain private historical development evidence. Existing older goldens were
not replaced.

Target objects and raw tween futures are controlled leaves here. Futures use
declared ready/trigger/lazy callback adapters; full tink handler queues, NT
properties, GPU transforms/materials and native scene traversal are not this
corpus's scope. The real All-target accessor returns each asset's retained
wrapper, including null targets. No replacement target object is fabricated
on each lookup. All 58 captured recipes use this target kind.

`tests/tween_runtime.rs` separately connects actual Rust property Objects to
the common typed start controller, tween bodies, timers and custom end join.
It uses the actual registration selector and shares two targets across aliased
cells and concurrent full-Duel classes. All seven global recipes traverse the
actual speed predicates/selection and join real property futures; their null
ends skip cell traversal, including the zero-duration recipe. It verifies early override gates retain
their natural tails and empty ends wait for real later object updates. It is
a diagnostic host traversal, not normal Game activation, original combined
NT/scene-clock replay, native performance or physical acceptance.

Native bindings must retain the selected center-resized grid for the complete
end traversal and read that grid's cells live. A model property replacement
must not redirect later reads; edits to the selected grid remain visible.
Compute all masked delays first, including visual sample consumption, before
asset/null filtering. Ending does not apply start filters or deduplication.
Null end skips the grid; empty end still activates and joins actual cell futures.

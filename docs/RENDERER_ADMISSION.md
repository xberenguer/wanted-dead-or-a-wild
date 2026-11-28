# Original renderer selection

`renderer_admission` supplies the original phase-list dispatch and selection
rules for the native 17-name projection. `Catalog` explicitly supplies wild and
scatter flags. `bound_cells` resolves actual retained object handles and kinds;
`Win::native` copies already-paid amounts/masks/counts without paying or
advancing the Game. Positions remain explicit event metadata.

Create one `Dispatcher` per original renderer. `begin` sorts that phase's live
list with the original asymmetric comparator and exact Haxe sort. It applies the
original all-grid/null-symbol override only to nonempty grid phases. A `Cursor`
belongs to that dispatcher; nested cursors observe changes to the same list.
`next` returns registrations in actual call order. Supply current `Context` and
`Grids` to each `admit` call, rather than freezing scene flags for the whole loop.
`Phase::ordinary` maps Show phases and rejects timer-only orchestration phases.

`Admission::Start { cells: 0 }` is meaningful: symbol/tween instances start before
per-cell filtering. Preserve their completion futures even when no symbol passes.
Text skips zero amounts and Individual summary behavior. Non-text registrations
skip Summary behavior. Lines also reject zero amounts and apply their own symbol
predicates; summarized null-symbol counts up to 75 do not become invented lines.
All three Action registrations have source pause overrides despite no-op handlers.

There are 147 source-created specs and 448 captured predicates. Metadata exposes
original registration kind, column delay and completion override; it is not a
replacement for a retained symbol/tween actor. The corpus checks 2,384 original
selection cases and actual retained native award bindings. See the
[fixture contract](../tests/fixtures/renderer_admission/README.md) for the exact
controlled boundary and replay commands.

This module is not yet wired into the physical device's Game completion gate.
The next integration must retain actual symbol/tween instances and their tails,
join the selected start/end futures, dispatch publication/audio boundaries and
draw all actors with the original camera/pass rules. Source-oracle selection
agreement is not full GPU, cinematic, sound, frame-rate or original-odds parity.

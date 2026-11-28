# Parent SymbolWin animation starts

`animation_starts::Starts` connects admitted native SymbolWin Kc.start to the
common instance owner and per-cell [animation presentation](ANIMATION_PRESENTATION.md).
It preserves constructor-before-selection, frozen selected objects/delays,
publication before markers, per-column cleanup before playback, and the actual
cell-future join. No guessed total duration replaces that join.

The coordinator handles renderer skip/admission before begin_start. Once instance
construction/replacement callbacks finish, Select asks for a fresh scene snapshot.
`animation_starts::select` uses the existing renderer predicates, actual retained
object keys and original no-pattern grid timing. It computes delays/samples for
the whole winning mask before choosing/deduplicating cells. It returns owned
membership so publication or activation callbacks cannot change later selections.
The helper supports captured animation/tween grid registrations; actual tween
bodies still need their own backend. This controller covers the type0 branch,
not every original Kc presentation type.

For each captured cell, the old parent instance receives its maximum cell delay.
Wins/Idle publish SymbolWin before marker writes. Marks then append persistent
symbol membership and one column occurrence; cleanup is scheduled using the
registration's current maximum duration before Present executes. Reentrant
replacement can change the current instance's playback metrics while the old
captured instance still owns its parent join.

Present must run the actual per-cell flow through return, then supply that cell
future with presented_result. Only after all cells return does Observe attach
each parent join continuation through the actual cell backend. Completed cells
count immediately at that point. Route Complete to begin_cell_done. Once all
finish, no override triggers Gate then Show; an override schedules its own gate
timer for nonempty selections while Show still waits for all cells. Empty starts
signal immediately in the source order and retain their real instance lifecycle.

Forward Instance events through the actual signal backend, preserving nested
callbacks. Created is a construction return, and Select, Schedule and Present
are synchronous effects, not extra original public callback points. Handle
column/gate callbacks through the actual shared Component queue. A column callback
does not require its parent group to remain alive.

Returned captures the gate field after inline join callbacks. End may already
have nulled it; do not substitute an earlier future. Capture the returned handle,
finish draining the start Scope, and only then attach the renderer subscription.
Subscribe to that captured gate identity even if its field later becomes null;
ready state and current field presence are separate. Release the group only once
it returned, its Show flow finished, its override timer fired and no call is using
it. The renderer owns a separate lease on any captured gate/instance it retains.

`presentation_marks::Marks` is shared by real pooled identities. Symbol reset
clears membership only. Column occurrences remove one matching kind per cleanup
timer and support the original busy-column test. Known original consumers use
symbol indexOf and column lengths/nonempty checks, allowing membership bits and
per-type counters without reproducing unobservable array order. Singleton enum
indices0–10 have canonical tags. SymbolPassed (index11) constructors are registered
using their actual type-object identity, so equal groupId values do not merge.
Tags belong to their originating mark store. The default type capacity is32,
including singletons; explicit capacities11–64 are supported without eviction.
Five columns are an explicit native bound. Other actor types must
share this store and source timing rather than clearing it between wins.

The coordinator still owns each captured Win object until delayed publications
and joins finish, and each returned cell future until no parent needs it. Group
release does not release per-cell continuations whose loser timers remain queued.
Capacities are explicit; no live or source-active orphan is evicted to fit.

[Source fixture and controlled boundary](../tests/fixtures/animation_starts/README.md)
cover full admitted type0 starts. The complete native drawing scene, actual
renderer/WinRun/Game wiring, tween/action bodies, full future trampoline, physical
memory/stack peaks and frame-rate acceptance remain pending. Installed firmware
does not yet use this new complete parent/per-cell path.

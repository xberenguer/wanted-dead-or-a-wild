# Presentation instance ownership

`presentation_instances::Instances` owns the common original Kc construction,
replacement, end/clear and one-shot signal lifecycle. Actual cell selection,
animation/tween bodies, Component timers and the Game gate remain the calling
backend's responsibility. These new components do not yet drive the installed
device's complete win scene.

Each registration has a current key dictionary. Replacing a key triggers the
old instance's completion before deleting the current value at that key. A
completion callback can create a replacement which the outer operation then
unmaps without completing it. Clear captures the dictionary identity and its
ordered keys, and looks up each value when it reaches that key. Nested clear
may replace the current dictionary without changing the parent's captured one.
The owner preserves these source lifetimes, including active orphan instances.

End nulls the gate field and removes the dictionary entry immediately. It waits
for show, optionally schedules the actual end-duration future, then reads the
registration's current indefinite flag before completing. Clear and replacement
complete unconditionally and do not null the old gate. A ready gate future and
a non-null gate field are therefore distinct states.

Drain a returned `Scope` through `next_event` after every event, including the
last callback. Nested operations must finish before resuming the parent.
`Created` and `EndResult` are synchronous operation returns, not extra original
callback boundaries. `ClearBody` invokes the actual subclass clear method.
`EndDelay` must be connected to the real Component timer; only its completion
may call `begin_finish_end`.

Exact source keys are leased once per distinct string and referenced by compact
IDs. Empty instances do not allocate runtime metrics. Nonempty metrics retain
optional run/max/end values, including the original undefined-duration NaN
maximum metadata. `max_duration` uses only the current dictionary, including
completed instances that remain mapped. It is not the same as stored per-instance
maximum metadata.

The owner protects its own suspended calls and end waits. Every outstanding
external timer, cell group, signal subscriber or backend reference must separately
`retain` its handle and `unretain` it after its last use. `release` refuses active,
mapped, incomplete or referenced instances. It never evicts to fit a resource
limit; capacity errors must be handled explicitly by the native coordinator.
Handles are never reused during an owner lifetime.

[Per-symbol animation flow](ANIMATION_PRESENTATION.md) now connects this owner
to retained animation and timer races at the explicit effect boundary.
[Original-method fixture](../tests/fixtures/presentation_instances/README.md)
defines the verified boundary and controlled leaves. Full animation/timer races,
subscriber ordering, activity ownership, phase joins, drawing and the Game gate
still need integration before native acceptance.

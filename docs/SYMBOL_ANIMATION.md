# Shared symbol animation ownership

`symbol_animation::Symbols` owns the tile-only original SymbolAnimator path in
one shared arena. It keeps lightweight metadata for each actual retained symbol,
plus shared tile entries, delayed resolvers and suspended call frames. This avoids
preallocating a full tile/callback stack for every pooled symbol.

Register each real object once with `Symbol::pooled(handle)`. That key survives
pool reuse; cancel does not reset duration, override or delayed queue metadata.
Higher rr.reset explicitly clears override before calling cancel. `Bank` supplies
name bindings, shared mutable definitions/descriptors and original styles.
`Scene` supplies actual base/overlay identities, materials, children and stencil
values. It owns parent references separately from animation-entry references.

`begin_play`, `begin_update`, `begin_stop` and `begin_cancel` open source-scoped
operations. Drain `next_event` callbacks in order. Public handlers may open/drain
child operations, including another symbol's operation, before resuming the
parent. Internal geometry work happens before public future callbacks. Delayed
handler callbacks happen before deletion of the current handler under that name
and before the immediate play future's handlers.

Ended entries remain mapped for reuse. Cancel captures original entry membership
before callbacks, removes Anim| children with the source's live-array skip rule,
then clears the current map and handlers. The delayed queue survives both stop
and cancel. A delayed start receives the entire current update delta, as in the
original. Ja.duration uses `frames.length/fps`, distinct from TileTargetAnimator's
`(1/fps)*rangeLength` arithmetic.

After cancellation, `next_releasable`/`release` only drop unmapped entries with no
captured call reference. Returned scene elements still belong to the scene;
parent ownership or other references may retain them. Dropping an unreachable
entry does not complete an unresolved external promise. Handles are never reused
within the arena. Native capacity errors must be handled explicitly, without
silently evicting mapped entries or fabricating callbacks.

[The original-code fixture](../tests/fixtures/symbol_owner/README.md) documents the
180 cases / 27,348 snapshot boundary, controlled constructors and input domain.
The real target still needs the activity/timer presentation owner, transform/pass
render adapter, cross-actor futures, audio/publications and Game completion.
Spine/Skin branches need their actual implementations. This component is not yet
wired into the installed device scene; its tests do not prove physical FPS,
optical/audio parity or original odds.

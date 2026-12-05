# Source phase lists and parent callbacks

`win_dispatch::Renderer` connects the existing original registration selector to
the complete showWin parent. It accepts a captured `win_run::Step` and explicit
position/stick metadata. It never calls Game, pays a win, samples outcome entropy
or substitutes a duration for an effect future. Live drawing, actor/timer owners
and ordinary Game continuation still need the containing native scene.

Use one Renderer per real renderer arena, with a unique native arena ID. Supply
globally unique64-bit invocation generations. These are native callback keys,
not Haxe object UIDs or recovered server identities. `begin::<80>` preflights the
complete phase-list capacity; actual supplied catalogs use50–66 Wins entries,
including null-returning registrations. The former32-entry parent could not
represent a real complete Wins list.

`begin` does not sort or mutate the shared phase lists. `next` first yields any
actual Stick call, then sorts when the original function would. Each subsequent
Start fetches its registration at the current shared cursor. Nested calls can
sort that same list; the outer call must see its new order. Returned parent
arrays and End calls retain the registrations actually called, not a later
lookup through the reordered list. End still invokes the class's lookup by the
semantic win key; it does not blindly end a captured old entity handle.

At each Start, drive the actual registration body. Text/line/action filters run
before construction. Symbol/tween starts construct/replace their instance before
per-cell selection, except for their source top-level Summary rejection. Call
`admit` or `select_animation` at that real boundary with CURRENT flags and grids;
do not cache eligibility before constructor callbacks. Global tween selection
uses the same `admit` boundary; its concrete body remains separate.

Report actual Null/Pending/Ready start/end futures, preserving queued after(0)
timers. Feed real callback identities into start_ready/end_ready. On Returned,
subscribe using begin_observe; only the resulting Complete permits resolve(run).
Signal alone cannot advance the sequence. Normal endings stay scene-owned after
parent completion; Idle waits their real futures. Continue draining the same
invocation after a reentrant Complete callback, since ShowSymbols can follow.
Release a parent only after it has completed AND its remaining events are fully
drained. Preserve the actor owners and their legitimate natural tails.

Native registrations use typed one-byte handles internally. The generic parent
still supports portable64-bit actor IDs, with up to128 callback bits. No identity
is narrowed: registration values originate from the147-entry captured registry.
Failed capacity, wrong renderer arena and unrelated callbacks do not silently
advance a start or sort another renderer's list. Original masks/amounts/counts/
factors stay frozen separately from the all-grid/null-symbol start clone.

[Combined original fixture](../tests/fixtures/win_dispatch/README.md) covers3,200
requests /183,688 events. Existing2,384 admission cases and672 parent cases remain
exact. The genuine paid-summary owner test now traverses the complete63-entry
list and admits the actual retained text owner, resolving only its real gate.
These are source/ownership checks, not a new on-device visual or30FPS claim.

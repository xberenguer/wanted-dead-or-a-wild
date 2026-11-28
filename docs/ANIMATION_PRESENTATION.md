# Per-symbol animation presentation

`animation_presentation::Presentations` implements the continuation of the
original `SymbolAnimation.presentSymbol`. It uses the common
[instance owner](PRESENTATION_INSTANCES.md), actual symbol identities and explicit
caller-owned activity, playback, timers and publication effects. It is not yet
the installed device's win-scene backend.

The flow activates the selected object before playing its animation. After all
play callbacks, it sets the registration's shared indefinite state from the
requested name's loop flag and looks up the current instance using the captured
instance's key. A replacement made during activation/play receives the duration
metadata. A missing lookup returns a ready future after activation/play, with
no deactivation scheduled, matching the source.

`Bank::requested_loop` reads the actual requested catalog binding. An animator
override changes playback and retained duration; it does not change this flag.
The bank remains tile-only. Skin/Spine playback requires its own implementation.

The publication timer is scheduled before the run-duration timer. A missing
publication receiver still gets its source no-op timer. Timer and symbol futures
race; only the first resolution acts. The loser timer remains in the actual
Component queue. Deactivation reads the registration's current indefinite flag
when the race resolves, runs before the cell continuation, and can invoke nested
operations. Undefined configuration duration preserves NaN maximum metadata.

To execute an operation, drain its Scope with `next_event`, including after its
last event. Execute Activate through the actual model and Play through the actual
retained SymbolAnimator. Route its observed future to `begin_symbol_done`; after
draining play callbacks, call `play_result` with retained duration and
`Bank::requested_loop`. These are real synchronous effect boundaries, not frames
to interpolate or guessed animation durations.

Schedule is an instruction to append to the real shared Component timer bank;
it is not an extra original public callback boundary. Preserve callback tags in
the coordinator and call `begin_timer` when that actual timer fires. Use
`TimerPool::schedule_source` for source values: NaN and positive-infinite delays
remain queued, and negative delays expire on update. The existing validated
`schedule` API keeps its previous finite/nonnegative input checks.

Returned means presentSymbol returned its future. Attach the parent cell-join
observer at the original subscription point with `begin_observe`. A ready cell
then invokes it immediately; pending cells invoke it after internal deactivation.
This API supplies one coordinator observation per cell, not a general replacement
for the original future classes or their complete subscriber ordering.

The captured instance has an explicit lease for the synchronous call. The parent
Kc.start coordinator must independently lease its captured instance across its
whole selection/group lifetime. Pending timers keep each cell continuation alive.
Release refuses pending timers, unsettled/unfinished calls and suspended scopes.
Cell IDs never repeat. Late losing-symbol callbacks for released cells are ignored;
they cannot complete another cell or cancel actual animation playback.
Release is explicit: the coordinator must keep a returned cell while any parent
join still holds its future. It must also retain the actual win metadata addressed
by the opaque `Win` ID until the cell's publication timer has finished. An ID is
not a substitute for ownership of the captured win object.

[Original-method fixture](../tests/fixtures/animation_presentation/README.md)
defines the checked boundary. The retained integration test connects actual
symbol playback, activity references, instances and timers for both opposite
requested/effective loop combinations. It does not establish complete native
scene allocation, activation front-work, graphics, frame rate or Game-gate parity.

The next coordinator must freeze Kc.start's selected assets/delays before
callbacks, publish its symbol-win events, maintain source presented markers and
cleanup timers, construct parent joins and gate/show signals, and connect the
renderer and Game. Tween/action actors and the actual drawing scene also remain.

# Original green payline integration

Development v0.2.12 includes `line_presentation::Actor`, with an independent
ProgressShader state for each of four segments on every selected configured
path. The original Full mode keeps four segments even for a three/four-symbol
win. The actor selects paths from the actual supplied rows and winning mask;
it does not choose eligibility, source registration order or original server
payline metadata.

The containing scene drives each captured material exactly once, in its actual
registration/material snapshot order. Drain `next_event()` synchronously after
`begin_material_update`. A natural `GateReady` pauses before `showTrigger` and
before the current shader fields commit. An end requested by that callback can
append erases inside the same original live tween-array iteration. No special
last-segment exception or whole-line duration replaces those callbacks.

Configured override gates come only from the registration's actual shared
Component timer callback through `override_fired`. Starting a draw or reading
poses does not advance a timer. `request_end` waits for the real show future;
`Removed` follows actual erase futures. One end request per instance is
currently supported; repeated end-batch cancellation is explicit unfinished
work. `clear` detaches without completing either future. A containing owner
must preserve outstanding timer and captured-material leases correctly.

`pose` returns committed shader fields, distinct from `tween_values` during
callbacks. The immutable `draw_material` adapter combines that pose with the
original streamed green texture. It takes the caller's actual projected quad,
clip and pass order. The original line meshes attach to the model owner;
automatically adding the symbol renderer's shifted origin is not a camera
implementation. `win_assets::Player::draw_line_quad` exposes the explicit mesh
path while retaining the existing canonical segment helper and raster output.

The [compare-only source fixture](../tests/fixtures/line_presentation/README.md)
executes literal G_ start/update/end/remove/clear, Kc instance creation/lookup,
rl.id, Component timers, de shader updates and Nt tweens. All 189 cases,
10,725 frames and 243 callback snapshots match, including committed fields
inside callbacks. The earlier 42 source shader traces also pass. All 140
existing independent original-PNG CPU raster references match through actual
actor drawing, with unchanged clocks. Whole-engine UID/material policy, mesh
factories, matrix/grid-area leaves and filters remain outside that oracle.

All 529 host tests pass. Xtensa no_std library compilation passes with warnings
denied. This does not establish SDK-linked firmware, full native scene
integration, original GPU pixels, optical acceptance or device frame rate.
[Exact checkpoint evidence](evidence/v0.2.12-line-materials/README.md)

Semantic win-key ownership is now connected to captured native wins and the
retained text layer: [key integration](WIN_KEYS.md). Remaining line work includes
repeated end batches,
registration/material snapshot ownership and cleanup, symbol tile/tween
activity against retained pooled objects, actual native camera/pass drawing,
the Game phase-completion gate, tier/publication/audio routing and native
timing. The original rl.id is a semantic string including symbol, mask, count,
position, amount, reversed multipliers and reversed concatenated payline IDs;
an arbitrary per-round counter does not supply that source key contract.

The additional compare-only source oracle includes 63 repeated-end cases;
these are not yet ported by Actor. Original Nt cancellation resolves a future
with false, which still resolves the end join. Material snapshot and key leases
must outlive that early completion callback.

At this source checkpoint, the verified device image was v0.2.11. The later
v0.2.12 math update leaves these new line/countup actors unwired; existing Game
Award timing and fallback visuals remain in use. See [the current device
record](../release/current.json) for installation status.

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
`Removed` follows the actual end join, including canceled tweens resolving with
false. Repeated end calls preserve the original cancellation snapshot and pause
before appending a replacement tween. Drain `next_command_event()` inside an
outer callback to avoid resuming its show/material traversal prematurely.
`clear` detaches without completing either future. A containing owner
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
inside callbacks. The 252-case repeated-end corpus also matches, including
63 repeated-end cases. A further 630 source cases / 5,944 frames / 960 callbacks
cover multiple ends within one callback, ends before the first update and
empty geometry for counts 0, 6 and 75. The earlier 42 shader traces pass. All 140
existing independent original-PNG CPU raster references match through actual
actor drawing, with unchanged clocks. Whole-engine UID/material policy, mesh
factories, matrix/grid-area leaves and filters remain outside that oracle.

All 541 host tests across 84 executables pass. Xtensa no_std library compilation passes with warnings
denied. This does not establish SDK-linked firmware, full native scene
integration, original GPU pixels, optical acceptance or device frame rate.
[Cancellation checkpoint evidence](evidence/v0.2.12-line-cancellation/README.md)

An actor admits eight simultaneous end joins. Capacity exhaustion fails before
mutating the presentation; no future is dropped or coalesced. Use `initialize`
with a renderer-owned PSRAM slot rather than putting a whole actor on the task
stack. The bounded admission policy is a hardware constraint, not an original
engine limit.

Semantic win-key ownership is now connected to captured native wins and the
retained text layer: [key integration](WIN_KEYS.md). Remaining line work includes
registration/material snapshot ownership and cleanup, symbol tile/tween
activity against retained pooled objects, actual native camera/pass drawing,
the Game phase-completion gate, tier/publication/audio routing and native
timing. The original rl.id is a semantic string including symbol, mask, count,
position, amount, reversed multipliers and reversed concatenated payline IDs;
an arbitrary per-round counter does not supply that source key contract.

Material snapshot and key leases must outlive early removal callbacks while
later erases and captured material traversals still exist. The per-actor port
does not itself provide that containing registration-owner contract.

The verified device image is now v0.2.13 with the menu-corner update. These new line/countup actors remain
unwired; existing Game
Award timing and fallback visuals remain in use. See [the current device
record](../release/current.json) for installation status.

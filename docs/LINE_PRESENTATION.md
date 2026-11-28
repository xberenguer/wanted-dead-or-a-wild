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

The earlier per-material checkpoint passed 541 host tests across 84 executables
and Xtensa no_std library compilation with warnings denied. This does not establish SDK-linked firmware, full native scene
integration, original GPU pixels, optical acceptance or device frame rate.
[Cancellation checkpoint evidence](evidence/v0.2.12-line-cancellation/README.md)

An actor admits eight simultaneous end joins. Capacity exhaustion fails before
mutating the presentation; no future is dropped or coalesced. Use `initialize`
with a renderer-owned PSRAM slot rather than putting a whole actor on the task
stack. The bounded admission policy is a hardware constraint, not an original
engine limit.

Semantic keys also identify the shared line owners. The new
[`line_presentation::owners::Owners`](../src/line_presentation/owners.rs) keeps
original replacement/end semantics, actual per-path AreaWin boundaries,
registration timers, material membership and captured material order. Nested
calls have an explicit scope; draining a child cannot resume its parent call.
A replacement preserves the old completion trigger. Each erase join runs key
cleanup, even after the one-shot completion future has fired. Empty geometry
retains its lookup because the original deletion is inside the per-line loop.
Clear detaches mapped lines while dropping all material membership; an unmapped
old tail can remain attached. Actual timer/snapshot/active references prevent
release, and the renderer explicitly releases a completed entry only after all
those references end. `run_duration` and mapped `max_duration` match the source.

The new source replay executes 39 literal functions, including real ObjectMap
and Type/TilePlane/TileElement/TileMaterial construction. All **378 cases /
30,240 frames / 3,752 callback snapshots** match. Native material ranks preserve
relative insertion order of the fresh ordinary materials, not numeric global
Haxe UIDs. Controlled graphics roots and eligibility remain outside the oracle.
[Fixture contract](../tests/fixtures/line_owners/README.md).

The compact tween storage preserves f64 precision and all eight simultaneous
end joins. Pending delay and active elapsed time share one slot; live queues
use compact slot indices while cancellation snapshots retain never-reused IDs.
Target Actor size is now **21,648 bytes**. `Owners<16,16,32,192>` is **360,080
bytes**, 230,400 bytes below its initial implementation. The retained text arena
`KeyedLayer<32,64,64,192>` adds 298,256 bytes. Their combined 658,336 bytes are
library sizes, not a fully integrated firmware memory or performance check.

All **547 host tests across 85 executables** pass; no_std Xtensa compilation
passes with warnings denied. [Ownership checkpoint evidence](evidence/v0.2.13-line-owners/README.md).
Remaining work includes original registration-filter admission, symbol tile/tween
activity on retained pooled objects, native camera/pass drawing, the Game
phase-completion gate, cross-presentation publications/audio and native timing.
These owners have not yet been connected to that complete native scene.

The verified device image is now v0.2.13 with the menu-corner update. These new line/countup actors remain
unwired; existing Game
Award timing and fallback visuals remain in use. See [the current device
record](../release/current.json) for installation status.

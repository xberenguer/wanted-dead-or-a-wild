# Retained tile-symbol scene owner

`symbol_scene::Graph` now implements the actual `symbol_animation::Scene`
interface with owned element nodes, texture properties, parent/child ordering,
stencil identities and detached overlay storage. It connects the retained
animator to concrete state instead of the test-only graph used in earlier
behavior traces. It is source work; the installed device remains v0.2.14.

The initial state follows the literal original constructor path. A 350×350
static region uses mesh scale 350/512, fixed material dimensions 350×350 and
separate holder, tile element and mesh flag fields. The factory also preserves
fractional dimensions rather than substituting a constant 350. Static keys name
all 21 original symbol regions; animation keys resolve through the existing
catalog. These are explicit native texture keys, not original GPU object IDs.
`Name` catalog keys are distinct from native Game symbol numbers: native BLANK 16
has no original static factory binding; catalog Name 16 denotes DEAD_1.

Actual pass provenance matters: the original symbol pass is Alpha/Always,
**depth-write enabled, Back culling**, layer 0 and no shadows. Its blend factors
come from the existing literal material probe. This owner records the initial
profile; a complete graphics/material backend remains separate.

Texture null removes the target's saved dimensions, as in original TileMaterial.
Nulls, f64 NaN payloads, signed zero and independent target dimensions are retained
without float narrowing or NaN sentinels. Two native texture-property slots are
explicit capacity, not a claim that the original material's dynamic map has only
two entries. All captured Wanted tile-animation definitions target slot 0.

Child insertion clamps its index before removing an existing child. Reparenting
preserves the original onAdd/onRemove/onParentChanged behavior and actual child
order. Detached overlays keep their nodes/materials alive. Release requires the
caller to have finished every animator, actor and callback reference; supplied
live roots are checked. Reused slots receive a new generation key, so stale
keys fail rather than changing a replacement element. Capacity errors do not
evict live or detached art. The full runtime root/lifetime coordinator remains
to be connected before this can be installed.

## Verification

Six new Rust tests cover21 original prototype constructions, seven literal
lifecycle snapshots,259 original material mutations, a non-350 size, stale-key/
capacity checks, all 768 native pooled-object slots and an actual catalog →
retained Symbols → scene integration. The latter covers first-update texture
application, DUEL's zero-scale overlay, cancel/detach, explicit release and
independent replacement materials. All 578 host tests pass across 96 executables.

The original-code oracle contains 34 literal functions. GPU/shader allocation,
primitive storage, zero rotation and tween wrappers remain controlled leaves.
These are local state/ownership checks, not rendered-pixel or complete graphics
parity evidence. [Fixture and reproduction](../tests/fixtures/symbol_scene/README.md).

Actual no_std ESP32-S3 codegen, with warnings denied, instantiates initialization,
lookup and retained-animation calls using this scene. It reports:

| Target allocation/value | Bytes |
| --- | ---: |
| Graph, 768 base slots + 64 overlays |119,040|
| Surface, two property slots |64|
| Construction snapshot |112|
| Original animation catalog |1,584|

Adding the graph and catalog to the previously planned 831,296 presentation bytes
would require 951,920 bytes, **60,192 more** than the historical 891,728 free PSRAM
measurement. That is a planning comparison, not a new live memory measurement.
No native allocation or SDK installation has been admitted. State duplication
must be reduced and combined capacities/lifetimes/peaks verified first. The
current arena is a concrete correctness baseline for that work.

Full prototype cloning/reset/blur, complete transforms and camera sampling,
Spine, shader/text/line/tween/action scene composition, actual Game completion
wiring and sustained 30 FPS remain unfinished. No math, RNG, volume policy,
installed firmware or public release changed in this step.

[Validation record and target layout](evidence/v0.2.14-symbol-scene/README.md).

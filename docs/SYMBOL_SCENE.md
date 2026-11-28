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
**depth-write mask enabled, Back culling**, layer 0 and no shadows. The original
GL driver disables depth testing for Always; consequently that mask does not
cause actual depth writes. See the [driver fixture](../tests/fixtures/triangle_raster/README.md)
and [OpenGL depth-mask reference](https://github.com/KhronosGroup/OpenGL-Refpages/blob/main/gl4/glDepthMask.xml).
Its blend factors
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
independent replacement materials. The original checkpoint passed 578 host tests; the compact-owner checkpoint now passes 593 across 98 executables.

The original-code oracle contains 34 literal functions. GPU/shader allocation,
primitive storage, zero rotation and tween wrappers remain controlled leaves.
These are local state/ownership checks, not rendered-pixel or complete graphics
parity evidence. [Fixture and reproduction](../tests/fixtures/symbol_scene/README.md).

## Shared values with independent identities

`symbol_scene::compact::Graph` preserves each element/material identity while
sharing identical Node and Surface values. A mutable borrow receives private
storage before any write. Equality compares every field and f64 bit pattern,
including signed zero, NaN payloads and inactive dimension values. There is no
quantization, pixel-based texture merging or live/detached-element eviction.
Compaction moves only private value handles; captured Element keys stay stable.

The owner reserves an entire live-flag traversal before committing any values.
A failed reservation releases temporary references and preserves the visible
scene. Node/material writes, bind rollback and pressure-triggered compaction are
checked against the unshared owner. Released overlay keys cannot target a reused
slot. External callback roots must still be supplied before explicit retirement;
complete Game/actor lifetime coordination remains to be wired.

The six original reference tests run unchanged against both owners. Nine further
tests cover write isolation, failure rollback, exact float identity, moved value
handles, reentrant callbacks and 50,000 mixed structural/material operations
against the unshared owner. A controlled native-sized run executes 75,200 real
retained-animation calls over 64 cycles, with 100 retired overlay keys. Its peak
is 28 node values and 41 surfaces. The candidate pools hold 128 and 256 values.
This is not actual gameplay, a full-lifetime worst-case bound, or a FPS test.

Actual no_std ESP32-S3 codegen, with warnings denied, reports:

| Target allocation/value | Bytes |
| --- | ---: |
| Unshared Graph, 768 bases + 64 overlays | 119,040 |
| Compact Graph, same element slots, 128 Node + 256 Surface values | 46,360 |
| Original animation catalog | 1,584 |
| Compact live-traversal function entry stack allocation | 1,936 |
| Compact retained-animation wrapper entry stack allocation | 848 |

The scene saves **72,680 bytes (61.06%)**. Adding the compact scene and catalog to
the previously planned 831,296 presentation bytes gives **879,240**, leaving
**12,488** against the last recorded 891,728 free PSRAM in a fresh normal v0.2.14
boot. The previous unshared plan exceeded that figure by 60,192 bytes. These are
planning comparisons and individual function entry frames, not full runtime
allocation, complete call-stack peaks or native admission. Combined capacities,
root lifetimes, rendering and frame rate still need live verification.

[Compact validation and target probe](evidence/v0.2.14-compact-scene/README.md) ·
[Earlier unshared checkpoint](evidence/v0.2.14-symbol-scene/README.md).

[Read-only source transforms and camera sampling](SYMBOL_SAMPLER.md) now pass the original-code oracle. Full prototype cloning/reset/blur, texture raster integration,
Spine, shader/text/line/tween/action scene composition, actual Game completion
wiring and sustained 30 FPS remain unfinished. No math, RNG, volume policy,
installed firmware or public release changed in this step.

[Current validation record](evidence/v0.2.14-compact-scene/README.md).

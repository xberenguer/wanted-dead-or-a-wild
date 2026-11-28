# Original tile-only SymbolAnimator ownership

`probe.cjs` executes 12 pinned original SymbolAnimator/TileAnim/config/queue
functions, using the 13 original TileTargetAnimator/descriptor functions from the
previous fixture. It executes `playAnimation`, `playTileAnimation`, update,
stop, cancel, setSpeed, stencilActiveAnimations and get_activeAnimations. It does
not replace the original selection or animation implementation with a model.

The 180 cases / 27,348 snapshots cover first/reused entries, delayed starts,
unknown/overridden names, named handler replacement, normal/looping clips,
stop/cancel, overlay flags and offsets, integer mesh scaling, stencil writes,
shared descriptors, aliases, multiple symbols and three frame cadences. Nested
public callbacks create plays, delayed plays, stop and cancel calls, including
same-owner reentry and another owner's mutation of a shared definition name.
The original delayed-handler invocation is followed by deletion of the **current**
handler under that name, even if a callback installed a replacement. Original
cancel preserves the queue and skips shifted adjacent Anim| children while
iterating the captured child-array length. Both behaviors are preserved.

Texture/element keys identify the controlled fixture objects, not original Haxe
UIDs. Material/tree constructors, primitive geometry, initial flags/scales,
future roots and the positive substring helper are controlled leaves. Undefined
and null fields normalize to absence. Unused initial tile range fields normalize
to zero. Scene creation/material defaults are not independently proved as a
complete Heaps renderer. The native `Scene` adapter must supply real element
identities, parent order and rendering/material configuration.

The four descriptors use 42/41-frame 35fps clips, a 25-frame 30fps loop and one
short structural clip, with controlled texture objects. These are structural
inputs, not original server outcomes or gameplay footage. Source methods and
REFERENCE_SIZE=512 are individually hash-pinned from cached client 1.75.1 SHA256
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.

The Rust tests compare all states at operation and public-callback boundaries,
including raw tile accumulators, active-map order, actual returned element keys,
material/mesh/node fields, delayed handlers and queue contents. Other tests prove
that captured old entries cannot be released across nested cancellation, and
that a real retained object returned to/reused from its pool keeps its same
symbol key, duration and delayed queue. This does not establish the full
ReelPresentation activity/timer race or Game completion path.

```sh
node tests/fixtures/symbol_owner/probe.cjs
cargo +stable test --locked --offline --test symbol_animation
```

CI runs compare-only. `--write` refuses an existing golden file. The Rust arena
uses supplied name/object/scene keys, explicit resource capacities and scoped
callback operations. Callers must use the same logical banks/scene stores and
drain child scopes before continuing a parent. Releasing an unmapped entry never
resolves its overwritten/unreachable future. External promise ownership remains
with the caller. Aliases can share mutable definition objects, and descriptors
can be shared across symbols. Scene/material/descriptor input validation covers
the finite native domain; Spine/Skin branches and arbitrary external mutation of
the active-map internals are outside this tile-only component.

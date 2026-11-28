# Literal tile-scene construction and material reference

`source.json` captures 34 unmodified functions from the pinned Wanted client
1.75.1, SHA256 `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
It records source offsets, individual function hashes, the actual 512 reference
size and 21 original static atlas regions, each 350×350 untrimmed. Symbol metadata
IDs, flags and payouts are controlled inputs; this does not recover server math.

`probe.cjs` evaluates the literal getSymbolConfigs/fromTile/Object/Mesh/
TileElement/Symbol constructors, direct-child lifecycle methods and TileMaterial
property methods. Original child arrays and dirty/live flags run directly.
GPU/shader allocation, primitive storage, zero-rotation support and tween backing
wrappers are controlled leaves. Tween init is outside this local-state capture;
it initializes tween values rather than the captured object flag fields.

Original itemToContents/createScale9Tile also run, proving that the mesh dimensions use the untrimmed atlas size while the texture keeps the actual trim rectangle and offsets. Trimmed UV sampling is not yet implemented in the native scene.

The fixture covers 21 prototype constructions, seven child-order/reparent/live-
flag snapshots, fractional 193.5×517.25 construction, and 259 texture/dimension
mutations including null, NaN and infinities. The last lifecycle case verifies
that reparenting an already-live element calls onParentChanged rather than
forcing its mesh live. `fields.tsv`, `life.tsv` and `surface.tsv` are projections
of the same original-code run consumed by Rust tests.

The pass profile is evaluated by the existing independent literal material
refresh/blend probe in `../scene_order/draw`, then compared with `pass.tsv`.
The original symbol pass is Alpha/Always with **depth write enabled and Back
culling**, layer 0 and no shadows. Generic alpha-rendering assumptions are not
used to choose these values. These checks do not compile shaders or prove GPU
pixels, UV transforms, world matrices or material allocation behavior.

```sh
node tests/fixtures/symbol_scene/probe.cjs
python3 tools/capture_symbol_scene.py --client /path/to/main.js \
  --atlas /path/to/symbols.atlas
```

Capture compares by default; `--write` adopts a reviewed source capture.
Prototype cloning, reset/blur, attachments, arbitrary nested graphics, Spine,
world/camera sampling and complete presentation/Game wiring are separate work.
The new owner is not installed in the device build.

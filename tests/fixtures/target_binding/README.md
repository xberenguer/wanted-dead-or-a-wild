# Original object transform and material binding

`replay.cjs` executes literal original `z.init`, `z.tween`, `z.update`, scale
setters, Nt queues and G joins using the ten distinct authored symbol recipes.
Seven newly pinned functions retain UTF-8 offsets and hashes; the reused source
fixtures have pinned file hashes. The retained official 1.75.1 bundle SHA is in
`source.json`. Default invocation compares unchanged goldens:

```sh
node tests/fixtures/target_binding/replay.cjs
cargo +stable test --test target_binding --test target_pool --test bound_frame --test tween_runtime
```

120 cases / 21,720 states / 150 raw-completion snapshots cover three delta
patterns and delays, initial white caches, inactive material pulls, live fields
changed before begin, delayed cache pushes, material attachment/replacement,
no materials, and overlapping cancellation. Rust replays the same corpus on
both dense and compact scenes, using both direct Objects and shared pooled
players (86,880 state comparisons and 600 completion observations altogether).
Callbacks are inspected after real transform/material synchronization. Pool
parking preserves caches; epoch tickets distinguish reused raw group numbers.

Controlled leaves are wrapper position/rotation/custom channels (empty),
current direct-child materials, signal/future adapters and external traversal.
The supported TileElement has one material. This is not the entire Heaps
object tree, original browser/GPU, native traversal clock or complete gameplay.
All vectors and current material channels are compared; unsupported fields are
not claimed. Source wrapper initialization assumes null home state. Normal
live home-state construction remains a separate integration concern.

Exports accept only a new file directly under private `work/target-binding/`;
existing paths (including symlinks) are rejected. The first separate export
and its hash remain there. Source goldens were not regenerated for Rust.

`examples/bound_symbol_frame.rs` adds a rendered diagnostic over a genuine
settled local paid-round snapshot: the local union win mask explicitly dispatches
pulse and dim recipes, then a white restore. It uses actual retained poses,
current scale/materials, original camera plus declared round fit and existing
64x64 RGB565/alpha art. It does not reproduce source phase dispatch, original
GPU pixels, normal Game playback, complete win sequencing or physical FPS.
No RNG or money is advanced by the animation or repeated drawing.

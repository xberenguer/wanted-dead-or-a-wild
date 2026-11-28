# Retained tile animation

`tile_animation::Animator` ports the original TileTargetAnimator state and its
material writes. Animation descriptors and material stores belong to the caller;
multiple animators can refer to the same stores. Descriptors retain shared loop
mutations. A `Tile` key denotes the identity of a caller-supplied texture, which
matters when selecting original versus replacement saved dimensions.

`play` retains original/reset textures, fixed dimensions, current/range indices,
transition state and pending callbacks. Replacing a play does not resolve the
previous play or stop future. `stop` waits for the original **previous frame**
comparison; an immediate stop is not a synchronous material reset. `cancel`
restores the material before delivering callbacks. Loops discard overshoot and
restart after callbacks unless the callback already installed another play.

`begin_update` and `begin_cancel` return scoped suspended calls. Drain their
`next_event` callbacks before advancing another scene step. The caller may start
and drain a child call inside a callback; a parent cannot resume across that
child. A callback's play/stop/cancel mutations remain visible to its parent's
later statements. `Future::Silent` is an actual unobserved loop-replay future,
not the absence of a pending play callback. These distinctions affect whether
the original captures dimensions or starts another loop.

The component passes 261 original-code cases / 35,322 snapshots, including
shared materials and descriptor mutations. The complete
[fixture contract](../tests/fixtures/symbol_animation/README.md) states the
controlled boundary, supported descriptor domain and compare-only commands.

This is one component of the unfinished native win scene. The higher
SymbolAnimator still needs its name-keyed retained map, delayed queue, override,
per-name done handlers and overlay/object mutations; the presentation owner also
needs real activity and Component.after races. Those then join the source text,
line and action futures before the Game gate advances. This component alone does
not establish native drawing, sound, frame rate or original outcome parity.

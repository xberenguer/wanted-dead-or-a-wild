# Original shared payline registration ownership

The frozen corpus executes **39 pinned original client functions**: the prior 22
registration/tween/timer functions and 17 additional ObjectMap, constructor,
factory and max-duration functions. It matches 378 cases, 30,240 frames and 3,752
callback snapshots across all seven ordinary line profiles, two configured path
sets, three cadences and nine policies. Two registration components share the
same model/owner and are updated in both orders.

Cases cover replacement before/after show, reentrant replacement and removal,
multiple ends, clears during an active material snapshot, late override timers,
empty counts 0/75 and two consecutive nested starts inside one AreaWin callback.
They compare semantic lookup, active-presentation order, owner attachments,
material membership/traversal, instance/mapped durations, raw tween values and
committed shader fields at every frame and callback. The corpus is original
JavaScript output, frozen before the corresponding Rust assertions; Rust never
generates these expected values.

Literal Type, TilePlane, TileElement and TileMaterial construction proves a fresh
material per ordinary segment. ObjectMap.set/keys/copy/remove are the actual
source functions, including global UID assignment and shallow copied shader
arrays. A separate map consumes intervening UIDs. Native ranks preserve this
relative material order; they are not alleged original numeric Haxe UIDs.

Graphics/component roots, mesh/matrix/grid-area leaves, shader storage and the
future/signal harness remain declared controlled leaves. Eligibility is
preselected. This does not establish all original renderer filters, geometry,
GPU pixels, native win-scene wiring, actual device performance or original odds.
The source client SHA is
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.

```sh
python3 tests/fixtures/line_owners/replay.py target/line-owner-source
cargo +stable test --locked --test line_owners --test line_presentation
```

Replay validates pins, exports only into a fresh repository target/ or workspace
work/ directory and compares without rewriting the frozen fixtures.

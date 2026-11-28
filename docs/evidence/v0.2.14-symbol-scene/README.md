# Source-only tile-scene checkpoint

The concrete tile-scene owner and constructor/property oracle are implemented;
578 host tests pass across 96 executables. Six new tests cover 21 original static
constructions, seven child/lifecycle snapshots, 259 original material operations,
non-350 dimensions, retained animation integration, 768 pooled-object slots and
stale-key/capacity behavior. [Exact host log](all-targets.log) · [Check summary](checks.json).

The no_std target wrapper instantiates the scene and retained animator together
with warnings denied. Graph 768+64 is 119,040 bytes and Catalog is 1,584 bytes.
[Target layout and explicit admission limit](target-layout.json) · [Compiler log](xtensa.log).
This is target codegen; no SDK image, native scene allocation, pixels or FPS were
validated in this step. The installed normal image remains v0.2.14.

The owner plus the existing planned presentation arenas exceeds the historical
free PSRAM by 60,192 bytes. Reduce duplicate state and prove complete lifetime/
peak-capacity requirements before enabling native allocation. The full source-
timed renderer/Game goal remains unfinished. [Implementation and scope](../../SYMBOL_SCENE.md).

From the repository root:

```sh
cargo +stable test --locked --offline --test symbol_scene
node tests/fixtures/symbol_scene/probe.cjs
```

For target codegen, enter `target-probe/` and run:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-symbol-scene-target --lib -- --emit=asm
```

The wrapper source/config and lockfile are included. Its size functions return
the actual target layout; the assembly is preserved in private work evidence.
[Source fingerprints](source-fingerprints.json) identify the tested component and
fixtures. Original client/atlas URLs and hashes are in the fixture capture.

After validation, reviewed cleanup removed 3,399,680,000 bytes of finished Cargo caches. The current/rollback firmware pairs, focused new test executables, target assembly and latest existing complete host archive were retained and hash-verified. [Cleanup record](cleanup.json).

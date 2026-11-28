# Source tile sampler checkpoint

Actual retained pose plus compact scene node/material state now reaches a
read-only world/camera/alpha-order Packet sampler. This is source integration,
not new installed graphics. Normal v0.2.14 remains installed.

[Behavior and remaining scope](../../SYMBOL_SAMPLER.md) ·
[Checks](checks.json) · [Full host log](all-targets.log) ·
[Target compiler log](xtensa.log) · [Target layout](target-layout.json) ·
[Implementation fingerprints](source-fingerprints.json).

602 host tests / 99 executables pass, including nine new sampler tests.
Literal source replay covers 320 transforms/projections, nine rounding cases,
512 flag cases, primitive UV/indices and two sort directions. World matrices
are bit-exact. The actual retained state integration does not mutate pose or
advance animation. No pixel/GPU/complete Game/FPS acceptance is inferred.

To reproduce from the repository root:

```sh
node tests/fixtures/symbol_sampler/probe.cjs
cargo +stable test --locked --offline --test symbol_sampler
```

Enter target-probe for no_std target compilation using the configured toolchain:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-symbol-sampler-target --lib -- --emit=asm
```

Exported layout functions match target-layout.json. Entry stack frames are
individual function frames, not call-stack peaks or native runtime acceptance.
No persistent arena is added by the sampler; caller-owned full-scene sorting
scratch still needs its own real lifetime/capacity proof.

Reviewed cleanup reclaimed 3,031,040,000 bytes of stopped host/target build
caches after preserving the focused executable, target assembly, current and
rollback firmware pairs and latest existing complete host-test archive.
[Cleanup record](cleanup.json). Original references, fixtures and reports remain.

# Compact tile-scene checkpoint

The compact scene preserves independent source-visible identities while sharing
identical node/material values. Target memory falls from 119,040 to 46,360 bytes:
**72,680 bytes saved, 61.06%**. The unchanged original catalog uses 1,584 bytes.
This remains source-only work; normal v0.2.14 is still the installed image.

[Behavior, constraints and remaining integration](../../SYMBOL_SCENE.md) ·
[Target layout](target-layout.json) · [Source/test summary](checks.json).

## Verification

All 593 host tests pass across 98 executables. The six original reference cases
run against both scene owners, including 21 static constructors, seven literal
lifecycle snapshots and 259 original material mutations. Nine compact-specific
tests add pool pressure, failure rollback, stale handles, full float-bit
identity, 50,000 mixed differential operations and reentrant future comparisons.

A native-sized controlled test uses the actual retained animator/catalog over
64 cycles and 75,200 play/update/cancel calls, retiring 100 overlay keys. Recorded
peaks are 28 Node and 41 Surface values, within candidate capacities 128/256.
Those are controlled workloads, not actual gameplay or a complete upper bound
for all actor/shader/timer lifetimes. No native FPS measurement is claimed.

[Full host log](all-targets.log) · [Focused reference log](focused.log) ·
[Controlled workload details](stress-tests.log). The latter predates the added
pressure-remapping regression; that regression passes in the final full log.

The no_std ESP32-S3 wrapper instantiates initialize/bind/live/compact/audit and
the real retained animator using this owner, with warnings denied.
[Compiler log](xtensa.log). Its live traversal has a 1,936-byte entry frame and
animation wrapper 848 bytes; these are not complete call-stack peaks.

The previous presentation plan 831,296 plus compact scene 46,360 and catalog 1,584
is 879,240 bytes, leaving 12,488 against the last recorded 891,728 free PSRAM.
[Recorded normal boot, lines 23–25](../v0.2.14-train-row-staging/normal-final-serial.log).
Full runtime allocation, complete root/peak-capacity admission, rendering/Game
wiring and live frame rate remain required. This checkpoint does not flash,
publish, change math/RNG, alter sound settings or enable new gameplay.

## Reproduction

From the repository root:

```sh
cargo +stable test --locked --offline --test symbol_scene \
  --test symbol_scene_compact_reference --test symbol_scene_compact
node tests/fixtures/symbol_scene/probe.cjs
```

The reference tests share one unchanged expected-case suite. The unshared owner
remains the differential model. Native value pools never expose their internal
indices as element, material or texture identities. Copy-on-write preserves
other owners before returning a mutable borrow; external-root-safe retirement
remains the caller's responsibility.

Enter `target-probe/` for target codegen:

```sh
RUSTFLAGS=-Dwarnings cargo +roulette-esp rustc --locked --offline --release \
  --target-dir /tmp/wanted-compact-scene-target --lib -- --emit=asm
```

Compare the exported size functions with `target-layout.json`. Target assembly
and focused executables are retained privately. [Source fingerprints](source-fingerprints.json)
identify the tested implementation, shared suite and probe inputs.

Reviewed cleanup reclaimed 2,334,720,000 bytes of finished host/target Cargo caches after retaining and verifying focused executables, target assembly, current/rollback firmware pairs and the latest existing complete host archive. [Cleanup record](cleanup.json).

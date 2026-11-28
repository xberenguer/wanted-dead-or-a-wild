# Retained tile animator checkpoint

`tile_animation::Animator` ports the original TileTargetAnimator's retained
frames, texture/dimension restoration, shared descriptor mutations, stop rules,
transitions, loop restarts and suspended callback ordering. Play replacement
keeps the original unresolved-future behavior. Cancel restores the material
before callbacks; callbacks can synchronously replace/cancel/play/stop or update
again. Parent calls cannot resume across an unfinished child call.

The portable probes execute 13 pinned original functions and match
**261 cases / 35,322 snapshots**: [single-animator source replay](source-replay.json),
[shared-material replay](shared-replay.json). This includes the original behavior
where a reset callback installs a new stop that the old reset immediately
resolves. All accumulator f64 bits, frames, saved dimensions, texture identities,
loop mutations and callback-boundary snapshots match the supplied source inputs.
The [fixture contract](../../../tests/fixtures/symbol_animation/README.md)
describes controlled material/future roots, supported inputs and normalized
undefined/null observations. These are structural probes, not original outcomes,
GPU pixels, real elapsed-time recordings or physical performance measurements.

[All 553 host tests / 87 executables pass](host-checks.json), including the three
new tile tests for complete source traces, shared stores and bounded/scoped
callback admission. [Full log](host-all-targets.log), [checked inputs](checked-inputs.json).
Compare-only CI runs both source probes without rewriting frozen goldens.

No_std Xtensa compilation passes with warnings denied. With eight nested call
slots, the retained animator is **264 bytes** and its snapshot **128 bytes**:
[target build](xtensa-check.log), [wrapper](target-lib.rs),
[assembly](xtensa-tile-animation.s), [code-generation data](target-codegen.json).
These are component ABI/code-generation values, not a full SDK-linked firmware,
measured task high-water or native frame-rate acceptance.

The [local audited math is unchanged](math-model-unchanged.json).
The [release checker](recorded-release-check.json) checks recorded artifacts;
it does not establish current-source firmware parity or contact the board.
The installed device remains on the verified v0.2.13 menu image; no new flash
or GitHub upload was made. The next publication checkpoint remains v0.2.20.

Current/rollback firmware pairs, the latest existing complete host archive and
the focused executable were [hash-verified and preserved](preserved-artifacts.json).
Raw goldens, source, reports and target assembly remain. Finished Cargo caches
were [removed](cache-cleanup.json), reclaiming 2,826,240,000 filesystem bytes;
9,789,440,000 bytes were free at cleanup completion.

This tile core is not yet driving the native win scene. Remaining work includes
the higher SymbolAnimator queue, named maps/done handlers, overlay/object writes,
actual presentation activity and timer races, shared symbol/tween ownership,
camera/pass drawing, publications/audio, the Game gate and physical acceptance.
The previously installed fallback presentation remains unchanged.

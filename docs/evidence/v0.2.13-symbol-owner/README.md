# Shared symbol owner checkpoint

The new `symbol_animation::Symbols` arena ports the original tile-only
SymbolAnimator path: named retained entries, first/reused overlay behavior,
delayed queues and resolvers, overrides, speed/stencil writes, nested callbacks
and source membership/child-array ordering. It uses actual supplied pooled
object keys and scene element identities. Definitions/descriptors can be shared
across symbols; aliases retain their original mutable-definition behavior.

**180 literal-client cases / 27,348 snapshots match**:
[source replay](source-replay.json),
[controlled-boundary contract](../../../tests/fixtures/symbol_owner/README.md).
The original cancel/stop preserve the delayed queue. A callback can replace a
handler that its parent's subsequent statement deletes. Cancel also preserves
the original shifted-child skip during overlay removal. These behaviors were
not replaced with presumed cleaner semantics.

[All 556 host tests / 88 executables pass](host-checks.json), including the new
source corpus, protected old entries across nested cancellation, and actual
retained object pool return/reuse without losing its queue or duration.
[Full log](host-all-targets.log), [checked inputs](checked-inputs.json).
CI compares the frozen original-code corpus without regenerating it.

No_std Xtensa library compilation passes with warnings denied. The checked shared
arena for 768 symbol metadata slots, 64 retained tile entries, 128 delayed
handlers and 16 scene call frames uses **65,936 bytes**; each symbol's metadata
is **48 bytes**. Tile animators retain eight nested call slots. Initializing the
shared arena writes caller-owned storage in place.
[Build](xtensa-check.log), [controlled scene wrapper](target-lib.rs),
[assembly](xtensa-symbol-owner.s), [code-generation data](target-codegen.json).
These component sizes and library frame entries do not establish complete SDK
link memory, actual peak capacities, task high-water or physical frame rate.

[Audited local math is unchanged](math-model-unchanged.json).
The [release checker](recorded-release-check.json) validates historical artifacts;
it does not contact the board or match the new working source to an installed
image. The Waveshare remains on verified v0.2.13. There was no new flash or GitHub
upload; the next publication checkpoint remains v0.2.20.

Current/rollback firmware pairs, the latest existing complete host archive and
the focused executable were [verified and preserved](preserved-artifacts.json).
The original source cases, assembly, reports and focused executable remain.
Finished Cargo caches were [removed](cache-cleanup.json), reclaiming
2,375,680,000 filesystem bytes and leaving 9,543,680,000 bytes free at cleanup.

This owner is not yet driving the installed native scene. Remaining integration
includes the ReelPresentation activity/timer races and shared symbol/tween
instances, actual camera/pass/material adapter, joint text/line/action futures,
publications/audio and Game completion. Spine/Skin branches and full physical
feature/performance acceptance remain. Source comparison of this component
is not full GPU, audio, original-odds or physical gameplay parity.

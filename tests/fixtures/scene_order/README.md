# Original scene ordering and Train sticky lifecycle

These are portable source fixtures for Wanted client 1.75.1. They do not depend on the external cached game bundle, a browser session, a network request, production rendering code or the physical device. All copied original functions retain source offsets and SHA256 values in the JSON. The original main.js hash is `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`; its source URL is `https://static-live.hacksawgaming.com/1067/1.75.1/main.js`.

Run with Node 20 or newer from the repository root:

```
node tests/fixtures/scene_order/check.cjs
```

The default is **compare only**. A replay mismatch fails; it never regenerates a baseline. Only deliberate `--write` enables writes:

```
node tests/fixtures/scene_order/check.cjs --write
```

Review source/probe changes before regenerating, then refresh and review `SHA256SUMS` separately. The read-only replay policy is in `replay.cjs`.

## Covered source contracts

The draw fixture executes eleven literal camera/grid-Z/alpha-sort cases. It includes actual Wanted camera configuration, common reel transforms, emitPass list prepending, layer-before-depth priority, equal-depth stability, both source depth conventions, static and active ordinary cells, pending/static and animated stickies, green winline segment depths, and the original cabinet. Seven cases with true emitPass input also export 132 expected entries to `native-order.tsv`; the first four isolated equal-stage linked-list checks remain in JSON only.

Within one audited scene/alpha pass, final order is layer ascending, then projected camera depth back-to-front. Exact ties preserve the prepended mesh list, hence reverse mesh emission order. UID ordering concerns **asset updates**, not GPU draw order. In the ordinary planar cell tiers, cells draw bottom-right to top-left. Cabinet z−.02 is behind green line segments z−.01..−.007, ordinary cells, active ordinary cells (+.001), resting sticky (+.002), and activated sticky (+.003). A sticky's static face during its configured .1 animation delay is already in the activated sticky tier. Multiple scenes have separate pass lists. See `draw/README.md` for exact formulas, literal camera values and limits.

The material fixture executes three real creator paths (original symbol/sticky tile, green winline and cabinet), three literal animation declarations and original stencil/GL control flow. It verifies source pass/blend/cull/depth-write settings, actual WILD_STICKY overlay=false/keepStencil=false/30FPS loop, null/Equal stencil copying, and that a null stencil actively disables GL_STENCIL_TEST. This is a constructor/control-flow proof; it is not a GPU shader/raster/pixel capture.

The base pool fixture records 566 events; the additional Train lifecycle fixture records 237. They execute original pool/Grid/model/UID/reset/cancel methods and original start/end callback targets with declared controlled leaf spies. Eight source-golden identity snapshots are maintained in the work reference adapter; no native identity implementation is embedded in this fixture folder.

Actual Train calls showStickies with keepSymbolState=false: a separate sticky is created and the original visible backing remains visible. Actual hideStickyPosDuringReveal=false prevents sticky-specific HiddenDuringReveal flags during subsequent normal spins. The retained separate sticky stays null-stencil while moving visible backings pass through Equal→null. The generic keep=true reuse/hidden-clone branch is also tested but must not be substituted for Train behavior. This source contract does not establish an underlying server result grid; it does establish that moving backing symbols must not be replaced with rectangle holes merely because a sticky exists. See `train_lifecycle/LIFECYCLE.md` for the complete setter inventory and pointer/state qualifications.

## Deliberate limits

The fixtures supply controlled geometry/material/attachment and clip-dispatch leaves, explicit margin placeholders and queued-after flushing. They do not execute a complete normal-spin timing/RNG/server-math model, actual animation pixels, arbitrary grid/colossal objects, VS/foreign clipping, GPU depth precision/shader discard/stencil raster, text fitting or final RGB565 conversion. New native drawing should be tested against these independent source results while keeping those remaining limits explicit. Regenerating a CPU compositor golden alone is not proof of original GPU equivalence.

Only this new fixture folder was added; production `render.rs`, `reel_effects.rs`, game/save/firmware code and device state were not changed by this handoff.

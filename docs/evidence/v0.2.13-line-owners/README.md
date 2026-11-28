# Shared original line-owner checkpoint

`line_presentation::owners::Owners` now manages semantic-key lookup, replacement,
shared registration timers, active line presentations, actual per-path AreaWin
boundaries and shallow material snapshots. Scoped nested calls return before
resuming their parent constructor/end preparation. Replacement preserves an old
trigger, allowing its override gate after removal. Every erase join runs cleanup;
only the complete future is one-shot. Empty geometry keeps its lookup because
the source deletion sits inside the per-line loop. Clear preserves unmapped
attached tails and outstanding timers. Explicit teardown refuses an owner with
any live timer, captured material, active-presentation or call reference.

All **378 original-code cases / 30,240 frames / 3,752 callback snapshots** match,
including raw/committed shader values, material/attachment/active order, mapped
and per-instance durations, multiple removals and consecutive nested starts.
The replay executes 39 pinned original functions, including actual ObjectMap,
Type and TilePlane/TileElement/TileMaterial construction. Controlled graphics,
component, shader-storage and future/signal roots remain explicit. Eligibility
is preselected; this is not whole Heaps/GPU or final native scene acceptance.
[Source replay](source-replay.log), [fixture contract](../../../tests/fixtures/line_owners/README.md).

All **547 host tests across 85 executables** pass, including six new owner tests,
eight material tests and 140 independent original-PNG CPU raster comparisons.
Existing test-only warnings remain. [Full log](host-all-targets.log),
[checked inputs](checked-inputs.json), [exact binaries](host-executables.json).
The prior source corpora [replay unchanged](prior-source-replay.log).

No_std Xtensa library compilation passes with warnings denied:
[log](xtensa-check.log), [wrapper](target-lib.rs), [assembly](xtensa-owners.s),
[actor sections](xtensa-actor-sections.s), [code-generation data](target-codegen.json).
Actor size is 21,648 bytes. The sixteen-owner arena is 360,080 bytes, down 230,400
bytes from its initial 590,480-byte code-generation measurement. It retains all
eight simultaneous end joins, f64 precision and stable cancellation IDs. Pending
delay and active elapsed time share one field; live queues store compact slots,
with captured cancellation lists retaining never-reused IDs across callbacks.

The line arena plus `KeyedLayer<32,64,64,192>` totals 658,336 bytes. The previous
installed v0.2.13 boot reported 891,728 bytes of spare PSRAM. This comparison is a
planning calculation; linked memory, additional scene resources, task high-water,
physical frame rate and optical/audio acceptance remain unmeasured for the new
scene. No new SDK-linked app or flash was produced at this source checkpoint.

[Audited local math is unchanged](math-model-unchanged.json). The
[release checker](recorded-release-check.json) validates recorded evidence,
without contacting the board or matching current source to the published build.
The board remains on the verified v0.2.13 menu image; GitHub firmware remains v0.2.10
until the next scheduled checkpoint. Current/rollback app/ELF pairs and the prior
complete host archive were [hash-verified](preserved-artifacts.json). Focused
executables, source fixtures and reports are retained before finished Cargo
caches are removed.

Remaining integration: original renderer-filter admission, symbol activity and
cross-presentation ownership, actual camera/pass drawing, Game completion,
publications/audio and native timing. These shared line owners are not yet wired
into that complete device scene.

# Original win text integration

## v0.2.12 development: retained text owners

`text_presentation::Actor` now owns the original text entity subtree: asynchronous measurement stages, first/second countup programs, authored outer vectors, separate start gate/show trigger, end request and natural disposal. It pauses at the real geometry callback rather than inventing a text width. Early end requests retain the full visible tail; a late override cannot revive a disposed owner.

`text_presentation::owners::Owners` supplies the registration-owned Component.after queues and in-place storage for overlapping entities. Duplicate keys end the previous lookup while preserving its tail. Child birth order follows actual delay callbacks, not request order or array slot. The caller still drives registration components in actual scene order. Native handles protect callback targets; they are not claimed as original Haxe symbol UIDs.

The portable replay now executes literal `gd.start` and `gd.end` along with the original entity systems, CountupController measurement/number methods and Nt/z vectors. All 42 cases / 2,319 pose frames and source signals match the independently frozen widget bytes. The separate source-fitting port matches 972 original fitToBounds/intersection cases; shared registration queues match 180 original component frames. Snapshots distinguish a visible Number object from not-yet-created glyphs, preserving the original pre-measurement state. New guards cover missing measurement, early end/tails, duplicate/stale handles, capacity admission and in-place arena bounds. [Exact scope and replay](../tests/fixtures/text_presentation/README.md).

These checks use declared geometry/resource leaves and do not establish live glyph/world bounds, original GPU pixels or device frame rate. The source font player, formatting and float RGBA checks remain separate dependencies. The actual device remains on the verified v0.2.11 image. No v0.2.12 firmware has been flashed.

## Retained numerical resources

`Actor` now emits `Event::Number` at the actual numerical work boundaries.
The controller keeps numerical work and game publications in one ordered queue:
an Apply publication cannot be reordered behind its following forced Set.
Number update-trigger futures resume after the resource callback, so the caller
can supply actual glyph/world widths with `set_number_bounds` before multiplier
targets are captured. These callbacks consume no extra frame or elapsed time.

`numbers::NumberText` applies these callbacks with the actual registration font
and caller-supplied money configuration. Forced Set rebuilds even identical
text; regular Update compares the original formatted bodies. It retains the
original alignment width and returns font-plane bounds under explicit affine
transforms. A rendering pass reads this retained state without formatting,
recentering or advancing interpolation. Reset represents a newly replaced
numerical backing object; cancelling interpolation does not clear its glyphs.

The additional [source replay](../tests/fixtures/number_text/README.md) executes
literal original NumberElement formatting and TileCharacters layout, comparing
both strings and all retained layout fields for 42 cases / 2,319 frames. The
declared money configuration and controlled controller geometry are explicit.
This connects numerical resource work to retained text owners; the live native
win coordinator and native draw pass remain pending. The earlier ownership-only evidence belongs to source checkpoint
`2c05b32`; its logs and hashes remain unchanged.

## Real geometry and resource draw path

`text_presentation::resources::Resources` now connects each retained actor to
the actual original fonts, NumberElement callbacks and hidden measurement
clones. Clone creation copies the Number transform at the original callback
boundary and attaches beneath that live Number. Live and hidden glyph bounds
participate in measurement, even when the Number is invisible. Reset, eager
clone targets, disposal and live fitting run at their source traversal points;
no estimated string width or replacement measurement timer is used. The normal
first zero-scale font plane preserves the source reset transform.

Model transforms, camera bounds, money separators and projection are explicit
caller inputs. The resource helper applies the original outer/tween/position/
Number hierarchy, retains signed scales, and reads the fitted geometry for
rendering. Draws use the existing streamed original-glyph player, preserve the
floating-point bright color pulse, sort the two numbers by depth and do not
advance formatting, clocks, futures, credits or outcome words. The current
native-oriented adapter handles axis-aligned affine text; unsupported shear or
rotation is rejected rather than approximated.

The [compare-only resource fixture](../tests/fixtures/text_resources/README.md)
replays 126 cases / 6,957 frames with actual source formatting/font geometry
and declared translated, scaled and reflected model/camera inputs. A separate
Python standard-library PNG decoder/compositor supplies 17 complete RGB565
frames; Rust matches every pixel and repeated draws preserve state. These are
controlled CPU comparisons driven by original-code poses, not proof of the
original Heaps/GPU renderer or natural whole-game presentation. CI runs the
replay without replacing its frozen baselines. The optimized host test profile
retains debug assertions and overflow checks; it does not change firmware.

All 517 host tests pass. The resource apply and streamed draw paths compile
for `xtensa-esp32s3-none-elf` with warnings denied; the resource structure is
1,064 bytes there. This is library code generation, not an SDK-linked app,
allocation/stack high-water measurement or device FPS result.
[Checkpoint evidence](evidence/v0.2.12-text-resources/README.md)

## Earlier vector and font work

Development for v0.2.10 now includes the original outer scale/color tween
recipes for all eleven text variants. The vector queues preserve source axis
cancellation, delayed activation with the full current delta, shifted-entry
skips and completion after object updateComplete. All 6,006 source-replayed
states and their completion events pass. This complements the existing
CountupController and original font/layout/number-format modules.

The font renderer accepts floating-point RGBA modulation. The authored 2.5×
RGB pulse remains above one until the result is blended and clamped; alpha
keeps its float precision. Twenty independent original-PNG CPU comparisons
pass, and the existing white-font goldens remain unchanged. Draw calls pump
audio only between safe source-row reads and never advance an animation.

Fourteen focused tests across four executables pass. The complete library,
including its pinned no_std libm dependency, typechecks for
`xtensa-esp32s3-none-elf`. This is not a linked firmware image or device result.
[Source replay](../tests/fixtures/text_tween/README.md)

## Remaining live integration

`text_presentation::layer::Layer` now owns the shared registration queues and
their actual retained resources together. It applies geometry callbacks before
returning events, so a callback can safely enable a new source future during
the same traversal. Birth order remains the actual callback order; duplicate
keys retain the previous entity's tail, and stale native handles cannot target
a reused slot. Removed resources retire with their actor. A resource/geometry
failure latches the layer rather than retrying it as a completed future.

The same 126 cases / 6,957 original resource frames now pass through this
connected layer with the actual registration timers, not only standalone
actors. Its arena initializes in place; emitted Xtensa code measures 283,640
bytes at alignment 8 for 32 text owners, with a 32-byte initializer wrapper.
These are ABI/codegen measurements, not live PSRAM allocation or whole-call-tree
stack acceptance. One exercised registration wrapper uses 16,464 stack bytes.

The connected native reel session now captures `Award.wins` once per admitted
run, together with its actual frozen pooled bindings. The `win_events` adapter
validates the local evaluation, expands actual VS columns as the evaluator did,
and retains line-prefix multipliers and the already evaluated base values.
Its original-Pc grouping produces owned events and source currency-unit inputs
for the retained text Actor. It never pays, consumes outcome words or divides a
rounded payout to guess a base amount. Native line/multiplier order remains an
explicit local policy, not recovered original server ordering. Duel/Dead/
Showdown and capped presentation contracts remain separate; their unsupported
ordinary conversion does not invent replacement events.

`win_run::Run` binds the existing original sequencer to that captured Award,
including its frozen mode, full u64 reveal token and actual pooled bindings.
Its callback generation remains separate; no reveal identity is truncated to
fit a sequencer token. Each Show carries its exact selected grouped win or
ordinary summary. The summary has null symbol/multipliers, literal zero base
amount, all 25 centering bits, summed counts/cents and the source's ordered sum
of per-win floating-point factors. It does not divide the final total to guess
that factor. [243 original-code summary cases](../tests/fixtures/win_run/README.md)
cover those boundaries.

Sixty-four genuine local paid/Train-purchase rounds pass adapter checks under
all four independent turbo/super flag combinations, including actual VS wins.
One genuine small paid win connects its selected summary text to the retained
layer: the actual shared-queue text gate releases the matching sequencer token,
while the visible tail remains until natural disposal. Other timer/renderer
futures in these bridge checks are explicitly controlled. This is not a claim
that the full native renderer or Game Award phase uses the new gate already.
[Exact checkpoint evidence](evidence/v0.2.12-connected-text/README.md)

The new placement helper executes the original mask bounding-area midpoint,
grid position arithmetic and `gd.start` Z addition. All eleven registration
offsets are retained. [Placement source proof](../tests/fixtures/text_placement/README.md)
and [unchanged local evaluator proof](../tests/fixtures/win_events/README.md)
describe their exact scope. Placement is local to the model owner: gd attaches
the text entity there. A future native draw adapter must apply that owner's
actual transform rather than automatically borrowing the shifted symbol
renderer origin. The source symbol-renderer translation is independently
represented in the native reel layout.

The original `gd.start` creates text after its component timer, publishes its
initial Show and measures hidden number clones asynchronously. The measured
bounds callback runs after the parent and amount-child updates. It then joins
the actual countup and outer start tween before the natural showTrigger.
The configured completion override is a separate gate; it does not end those
visible actors. `gd.end` waits for showTrigger, starts the authored end tweens
and disposes only when they complete.

The connected retained text layer and Award-bound sequencer still need the
complete ordinary visual backend and native draw pass. They must preserve per-line versus full-grid
summary centers, actual model/camera inputs to resource fitting, number formatting/retained centering,
multiplied sequencing, run-token isolation, real completion gates and surviving
tails across new spins. Zero scale/alpha is an invisible pose to skip drawing,
while its owner clock and futures continue. Native projection, audio cues and
performance require device/reference checks.

The game currently still uses its earlier Award timing and ordinary fallback
visuals. No new countup firmware has been flashed. The connected device remains
on v0.2.11; source checks do not establish completion of the visible countup path.

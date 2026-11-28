# Original win text integration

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

The original `gd.start` creates text after its component timer, publishes its
initial Show and measures hidden number clones asynchronously. The measured
bounds callback runs after the parent and amount-child updates. It then joins
the actual countup and outer start tween before the natural showTrigger.
The configured completion override is a separate gate; it does not end those
visible actors. `gd.end` waits for showTrigger, starts the authored end tweens
and disposes only when they complete.

That complete actor owner still needs connecting to the actual ordinary win
coordinator and native draw pass. It must preserve per-line versus full-grid
summary centers, actual resource fitting, number formatting/retained centering,
multiplied sequencing, run-token isolation, real completion gates and surviving
tails across new spins. Zero scale/alpha is an invisible pose to skip drawing,
while its owner clock and futures continue. Native projection, audio cues and
performance require device/reference checks.

The game currently still uses its earlier Award timing and ordinary fallback
visuals. No new countup firmware has been flashed. The connected device remains
on v0.2.9; source checks do not establish completion of the visible countup path.

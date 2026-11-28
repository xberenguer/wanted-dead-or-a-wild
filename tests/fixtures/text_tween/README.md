# Original text outer tweens

`source.json` retains the literal eleven text registrations, their vector
constructor and the `Nt` methods from the official Wanted 1.75.1 client. The
source URL, SHA-256 and character offsets are included. No full web bundle is
needed to replay this fixture.

```sh
node tests/fixtures/text_tween/replay_source.cjs work/new-text-replay
```

Use a new output directory. The script resolves export paths and refuses
reference fixture/asset destinations or existing output files.

The replay executes the original `Nt.tween`, `setupTween`, `cancelUsedAxis` and
`update`. It reproduces the outer `z.tween` order: register all vectors, eager
update(0), join futures, then wait for the next object updateComplete. Futures
and vectors have small stand-ins; no material, text bounds or GPU is simulated.

`recipes.json` contains the original scale/color recipes. The Rust constants
in `src/text_tween/recipes.rs` represent those recipes. `traces.bin` covers all
eleven variants at 16ms, 40ms and irregular 13/31/2ms deltas, with two end-request
times. Its 66 cases contain 6,006 snapshots and exact completion ordering,
including false cancellation results and scheduled/active array-removal skips.
Rust compares vectors within 1e-12; exponential easing uses pinned no_std libm.
This is source vector/future evidence, not complete TextPresentation or GPU
framebuffer equivalence.

`colored-pixels.json` comes from an independent NumPy float32/Pillow compositor
over the original uncompressed glyph PNGs in `assets/countup`. Regeneration
requires those two Python packages:

```sh
python3 tests/fixtures/text_tween/color_oracle.py work/new-color-replay
```

Twenty cases cover both original fonts, HDR RGB pulses, float alpha, nonwhite
color and zero alpha. Clamping follows blending. The Rust font player also
retains its older independent PNG/read/alignment/corruption checks. These CPU
RGB565 comparisons do not establish the original GPU's material/color pipeline.

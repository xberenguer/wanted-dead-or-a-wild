# Exact blend conversion and composition comparison

The adopted blend optimization reduced this native symbol pass from
**511.49 ms to 441.85 ms**, or **13.62% less CPU time**, in one Waveshare image.
Every one of the 217,156 original-shader RGBA8 pixels matches in all six runs.
The renderer remains experimental and outside live Game; 441.85 ms is still
above the 33.3 ms budget for 30 FPS. The panel stayed idle.
[Measurements](measurements.json) · [Native checks](native-checks.json) · [Serial log](native-serial.log).

| Path | Render times, ms | Mean, ms | Less time than baseline |
|---|---|---|---|
| Original sampler and previous blend | 511.503 / 511.483 | 511.49 | — |
| Original sampler and optimized blend | 441.850 / 441.847 | 441.85 | 13.62% |
| Combined sampling/blending candidate | 440.015 / 439.886 | 439.95 | 13.99% |

The order is 0/1/2/2/1/0, with two observations per path. All paths have the
same 138,140 fragment callbacks, 50,733 shaded fragments, 50 triangles,
202,932 source reads and 671 audio polls. Output comparison and hashing are
outside render timing. The CPU cycle/time relationship matches 240 MHz and
does not approach counter wrap. No counter instrumentation is used inside
pixel processing in these six runs.

Only the optimized blend is adopted. Combining sampling with it saved another
1.898 ms, or 0.43%, in this workload; that candidate remains diagnostic. This
does not establish its value for every possible scene. The earlier page/cache
experiment used a different image, so its absolute times are not substituted
for this experiment's baseline or multiplied into a cumulative speed claim.

## Exact conversion

Source-over first retains the floating-environment and finite-component checks,
then clamps the source as before. Alpha zero returns the destination byte for
byte. Alpha one quantizes the source RGB and returns alpha 255. Invalid RGB is
still rejected at either endpoint. Partial alpha retains the previous separate
Float32 multiplies/adds and exact normalization table.

For finite conversion input, clamping and the separately rounded multiply by
255 produce a Float32 value in [0,255]. In the admitted round-to-nearest-even
profile, adding 2^23 rounds that value to an integer with ties to even because
the sum's spacing is one. The mantissa increment is the resulting integer.
This replaces `libm::rintf` followed by float-to-byte conversion without replacing
the preceding multiply/add with an FMA or changing a reciprocal. This argument
is bounded to the declared conversion and admitted floating environment.
FP status flags are outside the renderer's callback contract; the diagnostic
restores its saved status register before handback.

The Waveshare independently passed **65,800 rounding-boundary checks**, followed
by all six complete original-artwork frame comparisons. Host checks also cover
1,313,280 blend cases, 996,162 finite random conversion inputs and 250,000
combined sampling cases, with source callback order, invalid-input rejection
and missing-texel errors. Those combined-path checks describe the diagnostic
candidate, not a new production API. [Native conversion checks](native-checks.json)
· [Host properties](recorded-properties.log).

Original per-object float captures contain 40,095 opaque and 2,676 partially
transparent mapped fragments. The independently measured 50,733 mapped
callbacks therefore include 7,962 transparent ones: about 95% have alpha zero
or one. Cleared framebuffer pixels are not counted as transparent callbacks.
[Capture-derived alpha counts](alpha-workload.json).

## Adoption and validation

The existing `source_over_rgba8` API changes; the float sampler and its four
source callbacks remain unchanged. The root scene still matches every original
output pixel after adoption. [Adopted scene](adopted-scene.log).
Default and opt-in builds pass **35 focused checks each**, including the
unchanged 359 encoded frames, 25 preblend Float32 frames, the complete original
RGBA8 art frame, source-page guards and new frozen-reference blend tests.
The latter cover every destination byte, rounding boundaries, finite source
ranges and non-finite RGB at alpha endpoints.
[Default](default-tests.log) · [Final blend source](final-blend-tests.log) · [Opt-in](feature-tests.log).
This is not a new complete 654-test run. The existing 115M-round
[math gate passes unchanged](math-unchanged.json); no probability/entropy change
or new simulation is claimed.

The formatter briefly expanded an archived module declaration while processing
the new test's reference import. Its exact original bytes were restored and
the import now disables formatter traversal. Historical oracle files and their
fingerprints are unchanged.

## Device handback and limits

The runner restored the exact **4,980,736-byte** pre-test application envelope,
including its actual tail, with literal full-byte readback. Each installation
phase verified twelve protected spans, including the remaining target tail,
with calibrated native MD5 against retained verified snapshots. There were zero
selector, asset or journal writes. Fresh mapped-ELF nonce proofs and healthy
normal runtime checks pass. The device is back on normal **v0.2.16**, zero-credit
reels, autoplay off, saved 10% volume, sound on and music off.
[Restoration](flash-restoration.json) · [Normal checks](restored-checks.json).
No normal version bump or publication is claimed; the next GitHub checkpoint
remains v0.2.20.

Complete Game/panel/audio performance, row ownership and memory admission,
moving source animations, full-scene support, UV rotation, eye-plane crossings
and other original texture formats remain open. Next work should address the
remaining source-read, raster/UV and output-memory costs, with genuine source
data and original per-pixel draw order. No changed shader oracle, fitted pixel
correction or timing reselection is used here.

## Reproduce output checks

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-composition/host/Cargo.toml --bin scene --target-dir /tmp/wanted-composition
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-composition/host/Cargo.toml --bin properties --target-dir /tmp/wanted-composition
```

These host programs preserve the measured pre-change core in a frozen dependency
and include the exact diagnostic candidates. Host timings are not device
timings. Exact native kernel/scripts and raw results are preserved separately
with recorded names. [Provenance](provenance.json) · [Diagnostic receipt](diagnostic-receipt.json).

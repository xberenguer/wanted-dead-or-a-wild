# Bounded native artwork sampling

`art::bounded::Sampler` prepares the current image's native projection constants
once per material binding. Experimental `paint::packet_bounded` uses this sampler
for one/two texture fetches, retaining shader addressing, tint and RGBA Mix.
The ordinary `paint::packet` entry retains reference sampling. Image
identity, frame selection, coverage, fragment metadata and pass ownership stay
with their existing owners.

The coordinate calculation follows the reference operation order using outward
f32 intervals. Integer/half-integer atlas constants are exact. The current f64
projection scale is enclosed at setup; each incoming atlas UV is enclosed after
narrowing. Rust defines that narrowing as the nearest representable f32 with ties
to even. [Rust numeric casts](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast).

Each arithmetic result is widened to adjacent representable values. These f32
bounds are exactly representable in f64. Rounded f64 arithmetic is monotone, so
bounds containing the real endpoint operation also contain its f64-rounded
result. Positive scale multiplication chooses the appropriate signed endpoints.
The full chain consequently encloses the reference coordinate, including its
intermediate rounding, rather than replacing it with a rearranged formula.

The sampler reads a texel only when both coordinate intervals lie inside the
image and their lower/upper endpoints truncate to the same integer index. An
interval wholly outside an image axis certifies transparency. All other results
use the original f64 sample. Nonfinite/overflow/unsupported decisions also use
that path, preserving its errors. No uncertain pixel is snapped or discarded.

Bounds around underflow include flushed-zero results, and stored endpoints are
normal values or signed zero. Unit checks exercise both gradual and simulated
flushed underflow plus200,000 seeded arithmetic inputs. This enclosure design
does not replace actual-device floating-environment and performance validation.

Two new integration tests cover105,714 static boundary/random coordinates and
39 nonfinite/extreme/underflow/signed-zero pairs. More than80,000 of the boundary/
random decisions are certified and more than10,000 correctly require fallback.
Expanded independent art checks retain all629 real images/10,064 samples and75
partial-alpha samples, while real-art tint/two-texture and actual paid-frame
checks continue to compare the original color path.

ESP32-S3 library assembly contains native add/subtract/multiply instructions in
the coordinate leaf, with only the UV double-to-single conversion helper. This
uses the processor's single-precision support listed by
[Espressif](https://documentation.espressif.com/esp32-s3_datasheet_en.pdf).
The original observations concerned generated code. A subsequent native trial
matched all128 golden cases and found11.4% less sampler time on certified centre
inputs but81.5% more time on ambiguous boundary inputs. This mixed result keeps
the method opt-in; it is not a universal speedup or a gameplay FPS result.
[Native measurements and restored firmware](evidence/v0.2.14-native-sampler/README.md).

The target borrowed sampler and its Option each occupy56B. At the original
checkpoint, two material slots added per-draw storage and the full painter
wrapper entry was4016B versus3888B previously. The newer policy probe uses
different constant-white wrappers, both3984B, with no used bounded-sampler call
references in the default entry. These entry frames are not whole-stack peaks
or runtime allocation admission; no persistent arena/decode scratch is added. Geometry interpolation,
shader addressing, uncertain samples and other stages still use the reference
f64 work. Native timing, complete scene/Game/linked-stage integration and physical
30+FPS remain open. The bounded sampler was flashed only in a temporary diagnostic;
normal v0.2.14 was restored and freshly verified afterwards.

[Checks, assembly evidence and unchanged frame](evidence/v0.2.14-bounded-sampling/README.md).

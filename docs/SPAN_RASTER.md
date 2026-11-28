# Exact row coverage

`raster::triangle_spans` and `packet_spans` find each triangle's covered interval
on a pixel row before interpolating fragments. The bound tile painter now uses
that path. The original rectangular traversal remains available as `triangle`
and `packet`, using the same clipping, projection and interpolation equations.

Each triangle edge is `a*x + b*y + c`, evaluated at the original pixel center.
On a fixed row its rounded finite arithmetic is monotone in x. The coverage
predicate retains its exact inclusive/exclusive edge rule, including plateaus
of rounded zero. Two endpoint tests determine whether an edge admits the whole
interval, none of it, or one transition. Binary search locates that transition;
intersecting the three intervals gives precisely the reference covered pixels.

Before using this property, the implementation checks finite edge coefficients
against `f64::MAX / (8*i32::MAX)`. Given the validated viewport and pixel-center
range, this conservative bound prevents every multiplication/addition intermediate
from overflowing. Uncertified geometry keeps the reference per-pixel tests.
There is no approximate root, epsilon or incremental edge-value drift. Covered
pixels still use the original expression/order for barycentric weights,
perspective varyings and screen-linear depth. The same fragments, order and
sink errors are retained, including all transparent fragments.

The validated pixel loop uses32-bit integer indices. Every admitted pixel center
is exactly representable as f64. Interpolation is explicitly inlined so a native
callback can eliminate fields it does not consume; callbacks needing the full
metadata retain all fields. Neither change advances a clock, renderer binding,
RNG or Game state.

Verification compares every fragment field's floating bits across all72 rational
fixtures and9,000 seeded perspective/clipping cases. It also checks exact shared
edge ownership for both winding/tie rules, including64×64 scissor windows near
the maximum i32 viewport, invalid inputs and sink-error order. A bounded-search
unit test verifies the logarithmic search bound and numeric admission. Existing
source equations, independent rational coverage, real-art/tint/two-texture tests
and the actual paid-round frame continue to check the pipeline.

The controlled host benchmark uses synthetic4×4,3×76 and76×76 projective quads,
with both domain-only and complete-metadata callbacks. It compares medians of
seven interleaved runs and checks identical output checksums. These measure
host geometry plus callback work; they omit artwork/shader/transfer costs and
are not native FPS or original GPU evidence. Reproduce from repository root:

```sh
CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_PROFILE_DEV_DEBUG=0 \
cargo +stable run --locked --offline --example raster_span_bench -- 200
```

ESP32-S3 codegen checks removal of the out-of-line interpolation call and i64
pixel-coordinate conversion helpers from the target wrapper paths. Target entry
frames are not full stack peaks. The source pipeline still needs native frame-time,
stack/memory admission, complete scene/Game/linked-shader integration and physical
30+FPS validation. No SDK build or flash is implied by these source checks.

[Validation, benchmark and target evidence](evidence/v0.2.14-span-raster/README.md).

The shared `Prepared` triangle now exposes the same row coverage and reference
fragment evaluation to the experimental [region-mapping path](REGION_MAPPING.md).
Geometry setup and clipping are shared; no alternative coverage policy is added.

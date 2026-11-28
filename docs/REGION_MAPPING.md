# Batched native symbol addresses

`paint::packet_white_regions` is an experimental source-renderer entry for one
texture with an unchanged white incoming pixel and no other color-changing
linked stages. It accepts the real Packet, Camera, UV binding and decoded Image.
It is not installed in the native Game renderer and is not the default painter.
The caller still owns actual draw order, coordinate-only stencil tests and color
commit. Depth Always is required; the original driver disables depth testing
and depth writing for that state. Use `paint::packet` when actual fragment
metadata, tints, multiple textures or other linked shader stages are needed.

The earlier native sampler benchmark demonstrated that a per-pixel floating
lookup is too costly for the intended frame budget. This change moves mapping
work to triangle setup. `raster::Prepared` shares the existing clipped/projected
triangle, exact row coverage, reference interpolation and error handling. The
reference rectangle traversal, span traversal and experimental draw all use
that setup. No lossy screen inverse, rounded pose, orthographic replacement,
clock, animation selection or Game/RNG operation is introduced.

## Certificate

For a whole triangle bounding rectangle, represent each intermediate as
`c + x*u + y*v + [-e,e]`, with independent normalized pixel coordinates
`u,v in [-1,1]`. Coefficient arithmetic and the separate rounded reference
operations are enclosed. Error sums/products round outward; each reference
rounding allowance uses at least `EPSILON*magnitude + MIN_POSITIVE`. Nonfinite
or unbounded intermediates decline admission.

Follow the reference operation order through edge values, division by area,
reciprocal-W weights, their sum and the domain numerator. Perspective division
is enclosed using an affine approximation L to N/D. Bound the exact polynomial
residual `N - L*D`, including its constant, linear and quadratic coefficients,
numerator noise and `abs(L)*denominator_noise`; divide by a strictly positive
lower bound on D and include the final rounded division's error. W, tilt and
source z-layer contributions remain in the calculation.

For each axis, establish the shader's inclusive bounds as an integer pixel
interval. A floating candidate is only a proposal. Outward evaluation must
prove the first included pixel is inside and the preceding pixel is outside;
the last included/first excluded pair must similarly prove the upper bound.
Affine upper/lower envelopes are monotone in the admitted positive axis slope,
so these checks classify every integer column/row, including the full other-axis
variation. An uncertain boundary, repeat or unsupported direction declines.
The visible rectangle must also prove that the shader's half-texel clamp does
not change its samples. Empty visibility is exactly transparent.

Then follow Image's atlas-to-native coordinate operations. Subtract the integer
screen coordinate and prove the entire residual lies in one floor bin on each
axis. Every visible covered pixel therefore uses exactly
`native_index = integer_screen_index + constant_offset`. Outside the proven
shader mask is transparent. Native canvas bounds, color-key transparency and
stored RGB565A8 are retained. `Image::texel` is checked access, not an unchecked
pointer. The borrowed plan cannot outlive its image or prepared triangle.

Any failed certificate uses the original Fragment, shader address and image
coordinate calculation for that triangle. No boundary is snapped, no uncertain
sample is guessed, and all covered pixels—including transparent ones—reach the
sink in reference order. Errors still require discarding an incomplete frame.

## Evidence and limits

The current host paid-round fixture uses the actual retained 25-symbol snapshot,
source camera plus its declared round fit, and real artwork. Its 50 triangle
plans admit all 138,140 covered pixels. The entire 466×466 RGB565 image remains
byte-identical to the preceding floating path and historical frame, SHA-256
`a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`
for its PPM file. Drawing does not change money, RNG or retained bindings.
This is one ordinary static snapshot, not a representative animation workload.

Tests exercise all 629 packed images: 21 static, 583 regular-animation frames
and 25 sticky RGB565A8 frames. Additional rotated/repeated/projective/scissored
cases retain exact colors, fragment order and fallback behavior. Admitted
addresses are compared directly too, so equal colors/transparent pixels cannot
conceal an incorrect texel index. Affine rounding, perspective residuals,
underflow, inclusive mask boundaries and fail-closed inputs have separate tests.
The final full host run passed 643 tests across 109 executables. Existing rational
coverage fixtures, 9,000 seeded span cases and packed-art goldens still apply.

The actual Xtensa pixel function has integer operations with no floating helper
or floating opcode. Setup and the uncertain fallback still use f64. The emitted
region wrapper has a 3,984-byte entry frame; this is **not** its complete stack
peak. Target object sizes: Prepared440, borrowed Plan52, borrowed Image40 and
RegionStats24 bytes. No persistent cache/arena is added. An earlier small-region
cache design was removed before the final source build to avoid its extra stack.

The subsequent [native complete-symbol trial](evidence/v0.2.14-native-regions/README.md)
verified every pixel of this snapshot on the actual device. Mean CPU drawing
time was 346.1 ms versus 4,009.1 ms for the reference, still above the 33.3 ms budget.
Normal v0.2.14 was exactly restored and freshly verified.

This does not prove physical frame rate, linked native stack/memory admission,
all live scene/Game lifecycle integration, moving-edge optical quality or
original GPU sampling/filter/precision identity. Further profiling and optimization are needed before adopting this path in the
playable Game loop. The native trial timed one static symbol scene, not full gameplay.

[Logs, source fingerprints, frame and target probe](evidence/v0.2.14-region-mapping/README.md).

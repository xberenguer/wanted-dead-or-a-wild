# Exact renderer comparison predicates

The source renderer now uses integer comparisons of binary64 representations
for outward stepping, edge inclusion and finite interval extrema. Pixel-defining
arithmetic, pixel-center positions, perspective interpolation, clipping and UV
calculations remain f64. The later [verified edge search](VERIFIED_EDGE_SEARCH.md)
uses f32 only to propose a cut which original neighboring predicates must prove. No pose is snapped and no sample is approximated.
These predicates have now run in the [bulk-row diagnostic](evidence/v0.2.14-row-compositor/README.md),
which validates the fixed native frame. Both timed paths use them, so their
isolated timing effect remains unmeasured. The restored normal build is unchanged.

For finite nonnegative values, unsigned representation order is numeric order.
For signed extrema, flipping the positive sign bit and complementing negative
representations provides numeric ordering. Both signed zeros remain equal for
edge inclusion. Their possible extrema tie choice cannot change the subsequent
outward bounds. The existing outward-up helper's exact special cases—including
its existing NaN bit behavior—are retained. Rust's [from_bits/to_bits documentation](https://doc.rust-lang.org/std/primitive.f64.html#method.from_bits)
describes the representation guarantee and NaN portability caveat.

NaN min/max operands explicitly retain the original compiler intrinsic. An
initial private prototype assumed signaling and quiet NaNs could share a simple
ignore rule; a host pattern test disproved that equivalence for the pinned
compiler. The corrected implementation preserves the existing intrinsic rather
than relying on a different compiler/version's NaN selection. That test remains
as a regression. Nonfinite/uncertain geometry continues to fail or use the
existing reference path; no fabricated finite coordinate is introduced.

Two new tests compare 300,010 scalar patterns and 100,000 quadruples against the
previous expressions, including signs, zeros, subnormals, infinities and NaNs.
The full source suite passes 645 tests/110 executables, including all 629 images,
independent raster/art/shader goldens and 9,000 perspective span cases. The actual
paid snapshot's PPM remains byte-identical, SHA-256
`a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`.
Math-audit fingerprints are unchanged.

Actual-source Xtensa codegen confirms outward-up and edge-inclusion bodies have
no floating helper/opcode; each export has a 32-byte entry frame, not a whole-stack
peak. Extrema still retain floating intrinsics on the NaN branch. Removing
comparison helpers is not a measured native frame-time benefit. The preceding
[hardware profile](evidence/v0.2.14-native-stages/README.md) used the older predicates.

Next work must address the measured pixel-loop cost, coverage and setup together.
In particular, row-level image/target access could avoid repeated per-pixel
address and bounds work while retaining exact native color/alpha. Full shader/
pass ownership, all-animation integration, native memory/stack admission,
optical checks and sustained 30+ FPS remain required.

[Source tests, target probe and fingerprints](evidence/v0.2.14-native-stages/source-predicates.json).

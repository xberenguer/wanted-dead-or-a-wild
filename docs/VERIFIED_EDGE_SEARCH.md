# Neighbor-verified edge search

The prepared source rasterizer uses f32 arithmetic only to propose an integer
edge crossing. It never uses the estimate as a pixel coordinate, interpolation
value, shader input or coverage decision. Actual positions, clipping, varyings,
edge values and tie rules retain their existing f64 evaluation order.

Before scanning rows, the existing finite-lattice certificate bounds every
intermediate multiplication and addition over the admitted integer viewport.
For a fixed row, each edge predicate is therefore monotone in x, with its
increasing/decreasing direction determined by the original f64 coefficient.
This property belongs to the original predicate, not to its estimate.

A proposed cut is accepted only when two adjacent original predicates have the
required opposite values. They prove the unique transition of the monotone
predicate. A correction of at most one pixel checks a third original predicate
when needed; it does not introduce an epsilon or change inclusive/exclusive
zero ties. Every checked coordinate lies inside the current clipped row range.
The verified cut intersects that range just as the previous binary search did.

The f32 slope/intercept may overflow, underflow, flush, cancel or round badly.
Nonfinite, out-of-range or unverified proposals retain the original endpoint
checks and binary search. Saturating float-to-integer conversion cannot admit
a cut without the adjacent original tests. Horizontal edges have no proposed
crossing. Uncertified geometry retains its existing per-pixel fallback.

The new unit checks cover deliberately wrong proposals, both transition
directions, endpoint/zero ties, i32-limit coordinates and 30,000 edge cases
with scales from 2^-1000 to 2^900 and large cancellation. They compare every
pixel with the original predicate, including cases where f32 cannot represent
the coefficients or distinguish adjacent coordinates. Existing independent
rational fixtures, 9,000 perspective/clipping cases, all 629 artwork bindings
and the full paid-scene golden remain part of verification.

Three slope/intercept pairs add 24 bytes of data to each transient prepared
triangle. This is not an admission of the complete live renderer's memory or
stack budget. The optimization changes neither outcome probabilities nor RNG,
actor timing, source art, draw order or callback/transparent-fragment contracts.
Full Game/scene/linked-stage integration and sustained physical 30+ FPS remain
open. Native comparison evidence must be assessed separately from host tests.

[Same-binary native comparison](evidence/v0.2.14-verified-edges/README.md)
verified all pixels and measured 235.4 ms versus 266.0 ms for this static scene
(11.52% less CPU draw time). Exact normal v0.2.14 was restored. This result
remains above the 33.3 ms budget; it does not establish moving-game frame rate.

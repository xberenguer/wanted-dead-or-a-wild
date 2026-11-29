# Row proposal: invariants and scope

The prior turn made progress: two finite native encoded-frame experiments completed,
all pixels were compared, normal16 was restored and verified, and their evidence
was committed at7c3910e. This turn tests a different coverage/evaluation algorithm.
Nothing here establishes original outcome probabilities, artwork filtering,
complete scene ownership or sustained gameplay frame rate.

For an edge at fixed y, the original integer predicate is
`edge_value_at_base + step * (x-base) >= threshold`, with threshold0 for inclusive
and1 for exclusive edges. Integer ceil/floor intersection gives exactly its
accepted half-open x span. Intersect all three edges and original bounds.
The constructors still bound extents to1024, so edge values and these differences
fit i32. Empty spans produce no callbacks. Iterate rows then ascending x to retain
callback order and the first sink error.

At fixed y, original `Plane::value` is an FMA in a monotone x input. Its inner
`b*y+c` operation is unchanged. If both endpoint denominator words are equal,
positive and finite, every interior denominator is that same word under the
retained round-to-nearest FCR0 environment. Reuse the literal reciprocal of that
word. Otherwise evaluate each original denominator and validate it at the same
fragment. Across all branches a last-word reciprocal cache retains the prior
candidate's exact reciprocal sequence and accounting.

With a certified row reciprocal, each UV expression is monotone as well. Reuse
an axis only when both resulting endpoint words are identical, finite and
nonzero. Zero is deliberately left to original expressions, retaining signed
zero. Invalid endpoint proposals fall back rather than returning an earlier
error. Original per-fragment UV finite checks and the sink contract remain.
Callers must retain FCR across a draw, as required by the profile already.
The proposal does not promise identical floating status flags after extra endpoint
evaluations; the diagnostic saves/restores FSR and does not change FCR.

Host trace: all802757 captured callback coordinates/UV words/order match across
223 admitted cases;122 constructor-clipped cases remain excluded. Tests also
cover3998 admitted generated small triangles/scissors,17 finite/extreme/signed-zero
UV cases and first/middle/final sink errors. Native testing must additionally
check the target instruction/compiler and every final PSRAM frame pixel.

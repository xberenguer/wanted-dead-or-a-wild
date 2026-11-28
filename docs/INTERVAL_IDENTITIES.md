# Rejected identity-shortcut experiment

**Not adopted.** The proposed shortcut preserved every tested pixel but took
233.1 ms versus 229.2 ms for the previous code in the same native image (1.74%
slower). Production mapping code is restored unchanged to bc2ddb7. The following
explains the rejected proposal and its bounded correctness evidence.

The experimental source painter still evaluates pixel-defining positions,
clipping, perspective interpolation and shader operations in the original
reference order. The proposal reduces arithmetic in the enclosing proof, which
must still prove a complete integer texture-address translation and inclusive
shader mask before it can replace per-pixel sampling. It introduces no new
rounded transform, pose adjustment, time step or texture index rule.

There are two distinct kinds of arithmetic:

- An Interval encloses an exact-real expression used to bound a residual or
  evaluate a range. Adding exact zero, multiplying by exact one and dividing by
  one are identities of that enclosure. Multiplying a finite, ordered interval
  by exact zero encloses zero. Infinite/NaN products keep the old invalid path.
  When both operands are bit-identical point intervals and their product is
  finite, one product with outward bounds replaces four identical products and
  their extrema. The old nonfinite/extrema path remains available.
- An Affine describes a separately rounded reference operation at every pixel.
  Its exact-zero form has zero center, both coefficients and error. Multiplying
  a validated finite form by zero produces numeric zero; dividing by zero and
  nonfinite scalar operands still fail. Adding an exact-zero form or multiplying/
  dividing by plus or minus one leaves the stored coefficients unchanged (or
  negates them), but retains an outward MIN_POSITIVE error allowance. This
  includes a potentially flushed subnormal reference result. It does not charge
  new coefficient-rounding errors for coefficients which were only copied.

The latter distinction matters: treating every reference identity as having no
error would weaken the existing subnormal/flush policy. An invalid error term
or overflowing/unbounded input cannot be erased by a zero multiplication.
Signed zeros represent the same real enclosure; the certificate promises only
texture-address/mask equivalence, never replacement Fragment bits or effects in
other shader stages. The ordinary fragment painter remains unchanged.

Unit checks exercise subnormal inputs down to 2^-1074, normal thresholds,
large values, both zero signs, scalar plus/minus one and zero, cancellation,
flushed results and invalid/nonfinite/overflowing operands. The new Affine test
checks 25,600 coordinate/value cases. Existing ratio residual, inclusive-mask,
independent shader/art/geometry goldens and all 629 real images still apply.
The proposed source passed 651 tests across 110 executables, with no ignored
or failing tests. The paid-frame PPM remains byte-identical at SHA-256
`a533a88314aaad27258f579bbb987276a0ff03ed89a3f64338c1abc50ff686ba`.
The 115-million-round payout audit fingerprints remain unchanged.

Tighter sound bounds may admit a region the old conservative bounds declined.
Every admitted address is still compared with the reference, including samples
whose equal/transparent artwork could conceal a wrong index. Failed or uncertain
certificates retain the existing reference fallback. No Game, outcome RNG,
payout parameter, source asset, actor timing or sound setting is changed.

Host proof/output tests are separate from native performance. Full source
scene/Game/linked-stage integration, moving-animation and optical acceptance,
complete stack/memory admission and sustained physical 30+ FPS remain open.

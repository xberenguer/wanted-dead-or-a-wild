//! Exact binary64 ordering for renderer predicates. Arithmetic stays f64.
//! NaN min/max retains the platform's original intrinsic, including signaling
//! NaN behavior; finite comparisons need no software floating-point helper.
const SIGN: u64 = 1 << 63;
const INF: u64 = 0x7ff0_0000_0000_0000;

#[inline(always)]
pub(crate) fn up(value: f64) -> f64 {
    let bits = value.to_bits();
    if bits == INF {
        return value;
    }
    if bits & !SIGN == 0 {
        return f64::from_bits(1);
    }
    // Match the existing v>0 predicate, including its false result for NaNs.
    let positive = bits & SIGN == 0 && bits & !SIGN <= INF;
    f64::from_bits(if positive { bits + 1 } else { bits - 1 })
}
#[inline(always)]
pub(crate) fn inside(value: f64, inclusive: bool) -> bool {
    let bits = value.to_bits();
    let magnitude = bits & !SIGN;
    if magnitude == 0 {
        inclusive
    } else {
        bits & SIGN == 0 && magnitude <= INF
    }
}
#[inline(always)]
pub(crate) fn abs_max(a: f64, b: f64) -> f64 {
    let a = a.to_bits() & !SIGN;
    let b = b.to_bits() & !SIGN;
    if a > INF || b > INF {
        return f64::from_bits(a).max(f64::from_bits(b));
    }
    f64::from_bits(a.max(b))
}
#[inline(always)]
fn key(bits: u64) -> u64 {
    if bits & SIGN == 0 { bits ^ SIGN } else { !bits }
}
#[inline(always)]
pub(crate) fn minmax4(values: [f64; 4]) -> [f64; 2] {
    if values.iter().any(|v| v.to_bits() & !SIGN > INF) {
        return [
            values.into_iter().fold(f64::INFINITY, f64::min),
            values.into_iter().fold(f64::NEG_INFINITY, f64::max),
        ];
    }
    let mut lo = INF;
    let mut hi = INF | SIGN;
    for value in values {
        let bits = value.to_bits();
        if key(bits) < key(lo) {
            lo = bits;
        }
        if key(bits) > key(hi) {
            hi = bits;
        }
    }
    [f64::from_bits(lo), f64::from_bits(hi)]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn reference_up(v: f64) -> f64 {
        if v == f64::INFINITY {
            return v;
        }
        if v == 0. {
            return f64::from_bits(1);
        }
        f64::from_bits(if v > 0. {
            v.to_bits() + 1
        } else {
            v.to_bits() - 1
        })
    }
    fn next(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    #[test]
    fn ordering_matches_reference_for_normal_subnormal_zero_infinite_and_nan_patterns() {
        let mut state = 0x8d1b632e9ca450f7;
        let edges = [
            0,
            1,
            SIGN,
            SIGN | 1,
            INF,
            INF | SIGN,
            INF + 1,
            (INF | SIGN) + 1,
            u64::MAX,
            0x7ff8_0000_0000_0000,
        ];
        for bits in edges
            .into_iter()
            .chain((0..300_000).map(|_| next(&mut state)))
        {
            let v = f64::from_bits(bits);
            assert_eq!(up(v).to_bits(), reference_up(v).to_bits());
            for inclusive in [false, true] {
                assert_eq!(inside(v, inclusive), v > 0. || v == 0. && inclusive);
            }
        }
    }
    #[test]
    fn extrema_keep_outward_bounds_and_retain_intrinsic_nan_behavior() {
        let mut state = 0xa9c183d62705be4f;
        for _ in 0..100_000 {
            let values = core::array::from_fn(|_| f64::from_bits(next(&mut state)));
            let [a, b] = minmax4(values);
            let low = values.into_iter().fold(f64::INFINITY, f64::min);
            let high = values.into_iter().fold(f64::NEG_INFINITY, f64::max);
            // Either signed zero is numerically equal; outward widening must
            // retain exactly the old bound. NaN payload selection is intrinsic.
            let actual = [-up(-a), up(b)];
            let expected = [-reference_up(-low), reference_up(high)];
            for (a, b) in actual.into_iter().zip(expected) {
                assert!(a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan());
            }
            let a = abs_max(values[0], values[1]);
            let b = values[0].abs().max(values[1].abs());
            assert!(a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan());
        }
        // A signaling NaN must use the existing intrinsic, not be dropped by an
        // assumed universal quiet-NaN rule (observed to differ on the host).
        let a = 1.;
        let b = f64::from_bits(INF + 1);
        let actual = abs_max(a, b);
        let expected = a.abs().max(b.abs());
        assert!(actual.to_bits() == expected.to_bits() || actual.is_nan() && expected.is_nan());
    }
}

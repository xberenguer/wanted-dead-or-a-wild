/// Copy cache-backed bytes using aligned volatile word reads when possible.
/// Caller guarantees disjoint valid source/destination spans and internal SRAM
/// destination. Arbitrary byte alignment and a one-to-three-byte tail are safe.
#[inline(always)]
pub(crate) unsafe fn copy_volatile_bytes(source: *const u8, dest: *mut u8, length: usize) {
    let mut at = 0usize;
    unsafe {
        while at < length && !(source.add(at) as usize).is_multiple_of(4) {
            dest.add(at).write(source.add(at).read_volatile());
            at += 1;
        }
        while length - at >= 4 {
            let value = source.add(at).cast::<u32>().read_volatile();
            dest.add(at).cast::<u32>().write_unaligned(value);
            at += 4;
        }
        while at < length {
            dest.add(at).write(source.add(at).read_volatile());
            at += 1;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[repr(align(4))]
    struct Data([u8; 260]);
    #[test]
    fn copies_every_alignment_and_tail_without_touching_sentinels() {
        let mut source = Data([0; 260]);
        for (i, v) in source.0.iter_mut().enumerate() {
            *v = (i as u8).wrapping_mul(67).wrapping_add(19)
        }
        for src in 0..4 {
            for dst in 0..4 {
                for length in 0..=252 {
                    let mut dest = Data([0xa5; 260]);
                    unsafe {
                        copy_volatile_bytes(
                            source.0.as_ptr().add(src),
                            dest.0.as_mut_ptr().add(dst),
                            length,
                        )
                    };
                    assert_eq!(&dest.0[dst..dst + length], &source.0[src..src + length]);
                    assert!(dest.0[..dst]
                        .iter()
                        .chain(&dest.0[dst + length..])
                        .all(|&v| v == 0xa5));
                }
            }
        }
    }
}

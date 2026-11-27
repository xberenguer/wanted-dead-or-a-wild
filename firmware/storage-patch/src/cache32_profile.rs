pub(crate) const PAGE: usize = 65536;
pub(crate) fn page_chunk(offset: u32, remaining: usize) -> usize {
    remaining.min(PAGE - (offset as usize & (PAGE - 1)))
}
pub(crate) fn internal_sram_range(pointer: usize, length: usize) -> bool {
    pointer >= 0x3fc88000
        && pointer
            .checked_add(length)
            .is_some_and(|end| end <= 0x3fd00000)
}
pub(crate) fn profile32(ctrl: u32, user1: u32, user2: u32, cache: u32) -> Option<(u32, u32, u32)> {
    if ctrl & (1 << 24) == 0 || user1 & 255 != 5 || (user2 >> 28) & 15 != 7 || cache & 5 != 5 {
        return None;
    }
    let opcode = user2 & 0xffff;
    let address_bits = (user1 >> 26) & 63;
    if !((opcode == 0xeb && address_bits == 23 && cache & 2 == 0)
        || (opcode == 0xec && address_bits == 31 && cache & 2 != 0))
    {
        return None;
    }
    Some((
        (user1 & !(63 << 26)) | (31 << 26),
        (user2 & !0xffff) | 0xec,
        cache | 2,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_qio_profile_changes_only_address_width_opcode_and_4byte_bit() {
        assert_eq!(
            profile32(0x012c2008, 0x5c000005, 0x700000eb, 5),
            Some((0x7c000005, 0x700000ec, 7))
        );
    }
    #[test]
    fn unsupported_profiles_are_rejected_before_any_hardware_change() {
        for (ctrl, user1, user2, cache) in [
            (0x002c2008, 0x5c000005, 0x700000eb, 5),
            (0x012c2008, 0x7c000005, 0x700000eb, 5),
            (0x012c2008, 0x7c000005, 0x700000ec, 5),
            (0x012c2008, 0x5c000005, 0x700000eb, 7),
            (0x012c2008, 0x5c000009, 0x700000eb, 5),
            (0x012c2008, 0x5c000005, 0x700000bb, 5),
            (0x012c2008, 0x5c000005, 0xf00000eb, 5),
            (0x012c2008, 0x5c000005, 0x700000eb, 1),
        ] {
            assert_eq!(profile32(ctrl, user1, user2, cache), None);
        }
    }
    #[test]
    fn already_enabled_validated_cache4b_profile_is_preserved() {
        assert_eq!(
            profile32(0x012c2008, 0x7c000005, 0x700000ec, 7),
            Some((0x7c000005, 0x700000ec, 7))
        );
    }
    #[test]
    fn page_chunks_cover_crossings_without_24bit_truncation() {
        for base in [0, 0xff0000, 0x1000000, 0x1290000, 0x1ff0000] {
            for tail in [0, 1, 2, 3, 4, 63, 64, 65, 65533, 65534, 65535] {
                for length in [
                    0, 1, 2, 3, 4, 63, 64, 65, 4095, 4096, 65535, 65536, 65537, 131072,
                ] {
                    let start = base + tail;
                    let mut offset = start;
                    let mut left = length;
                    let mut count = 0;
                    while left > 0 {
                        let chunk = page_chunk(offset, left);
                        assert!(chunk > 0 && chunk <= left);
                        assert_eq!(offset / 65536, (offset + chunk as u32 - 1) / 65536);
                        left -= chunk;
                        offset += chunk as u32;
                        count += 1;
                        assert!(count <= 4);
                    }
                    assert_eq!(offset as u64, start as u64 + length as u64);
                }
            }
        }
    }
    #[test]
    fn sram_validation_accepts_edges_and_rejects_psram_and_overflow() {
        assert!(internal_sram_range(0x3fc88000, 1));
        assert!(internal_sram_range(0x3fcfffff, 1));
        assert!(!internal_sram_range(0x3fc87fff, 1));
        assert!(!internal_sram_range(0x3fcfffff, 2));
        assert!(!internal_sram_range(0x3c100000, 4096));
        assert!(!internal_sram_range(usize::MAX - 8, 16));
    }
}

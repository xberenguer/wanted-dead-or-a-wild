//! Work-only native row-strip transpose. Pure bytes; no display/DMA access.
pub const W: usize = 466;
pub const PIXELS: usize = W * W;

pub fn pack_strip(
    pixels: &[u16; PIXELS],
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    flipped: bool,
    out: &mut [u8],
) -> usize {
    assert!(x <= W && width <= W - x && y <= W && height <= W - y);
    let bytes = width * height * 2;
    assert!(bytes <= out.len());
    if bytes == 0 {
        return 0;
    }
    // Two adjacent logical source rows become adjacent native columns. Each
    // pair of aligned source words produces two aligned destination words.
    // This avoids four separate PSRAM halfword loads and eight SRAM byte stores
    // per 2x2 block. Unknown/odd alignment retains the safe scalar path.
    if cfg!(target_endian = "little")
        && width.is_multiple_of(2)
        && y.is_multiple_of(2)
        && (pixels.as_ptr() as usize).is_multiple_of(4)
        && (out.as_ptr() as usize).is_multiple_of(4)
    {
        // SAFETY: the checked rectangle bounds every source access. y/dy and
        // the 466-pixel row pitch align source words; width/dx align stores.
        // The destination length was checked and never aliases the source.
        unsafe {
            pairs(
                pixels.as_ptr(),
                x,
                y,
                width,
                height,
                flipped,
                out.as_mut_ptr(),
            );
        }
    } else {
        for dx in 0..width {
            for dy in 0..height {
                let at = if flipped {
                    (x + dx) * W + W - 1 - y - dy
                } else {
                    (W - 1 - x - dx) * W + y + dy
                };
                let color = pixels[at].to_be_bytes();
                let to = (dy * width + dx) * 2;
                out[to] = color[0];
                out[to + 1] = color[1];
            }
        }
    }
    bytes
}

#[inline(always)]
fn swap_halves(value: u32) -> u32 {
    ((value & 0x00ff00ff) << 8) | ((value & 0xff00ff00) >> 8)
}

unsafe fn pairs(
    source: *const u16,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    flipped: bool,
    out: *mut u8,
) {
    unsafe {
        for dx in (0..width).step_by(2) {
            let a = if flipped {
                (x + dx) * W
            } else {
                (W - 1 - x - dx) * W
            };
            let b = if flipped { a + W } else { a - W };
            let mut dy = 0;
            while dy + 1 < height {
                let column = if flipped { W - 2 - y - dy } else { y + dy };
                let av = swap_halves(source.add(a + column).cast::<u32>().read());
                let bv = swap_halves(source.add(b + column).cast::<u32>().read());
                let (first, second) = if flipped {
                    ((av >> 16) | (bv & 0xffff0000), (av & 0xffff) | (bv << 16))
                } else {
                    ((av & 0xffff) | (bv << 16), (av >> 16) | (bv & 0xffff0000))
                };
                out.add((dy * width + dx) * 2).cast::<u32>().write(first);
                out.add(((dy + 1) * width + dx) * 2)
                    .cast::<u32>()
                    .write(second);
                dy += 2;
            }
            if dy < height {
                let column = if flipped { W - 1 - y - dy } else { y + dy };
                let av = source.add(a + column).read().swap_bytes() as u32;
                let bv = source.add(b + column).read().swap_bytes() as u32;
                out.add((dy * width + dx) * 2)
                    .cast::<u32>()
                    .write(av | (bv << 16));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn canvas() -> Box<[u16; PIXELS]> {
        (0..PIXELS)
            .map(|i| (i as u16).wrapping_mul(631).wrapping_add(0x12ab))
            .collect::<Vec<_>>()
            .into_boxed_slice()
            .try_into()
            .unwrap()
    }
    fn reference(
        pixels: &[u16; PIXELS],
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        flipped: bool,
    ) -> Vec<u8> {
        let mut out = Vec::with_capacity(width * height * 2);
        for dy in 0..height {
            for dx in 0..width {
                let at = if flipped {
                    (x + dx) * W + W - 1 - y - dy
                } else {
                    (W - 1 - x - dx) * W + y + dy
                };
                out.extend(pixels[at].to_be_bytes());
            }
        }
        out
    }
    #[test]
    fn full_width_stream_is_exact_for_all_pixels_both_orientations() {
        let fb = canvas();
        for flipped in [false, true] {
            let mut total = 0;
            let mut out = [0xa5; 8196];
            for y in (0..W).step_by(8) {
                let h = 8.min(W - y);
                out.fill(0xa5);
                let n = pack_strip(&fb, 0, y, W, h, flipped, &mut out);
                assert_eq!(&out[..n], reference(&fb, 0, y, W, h, flipped));
                assert!(out[n..].iter().all(|&v| v == 0xa5));
                total += n / 2;
            }
            assert_eq!(total, PIXELS);
        }
    }
    #[test]
    fn odd_shapes_and_unaligned_output_match_reference_without_spill() {
        let fb = canvas();
        for flipped in [false, true] {
            for width in [0, 1, 2, 19, 64, 275, 466] {
                for height in [0, 1, 2, 11, 14] {
                    for y in [80, 81] {
                        for alignment in 0..4 {
                            let x = if width == 466 { 0 } else { 3 };
                            let mut out = vec![0xa5; width * height * 2 + 8];
                            let n = pack_strip(
                                &fb,
                                x,
                                y,
                                width,
                                height,
                                flipped,
                                &mut out[alignment..],
                            );
                            assert_eq!(
                                &out[alignment..alignment + n],
                                reference(&fb, x, y, width, height, flipped)
                            );
                            assert!(
                                out[..alignment]
                                    .iter()
                                    .chain(&out[alignment + n..])
                                    .all(|&v| v == 0xa5)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn unaligned_framebuffer_pointer_uses_correct_scalar_fallback() {
        let mut data = vec![0; PIXELS + 1];
        for (i, p) in data.iter_mut().enumerate() {
            *p = (i as u16).wrapping_mul(19);
        }
        let data: Box<[u16; PIXELS + 1]> = data.into_boxed_slice().try_into().unwrap();
        // Box allocation is at least4-aligned here; offset one u16 forces2mod4.
        assert!((data.as_ptr() as usize).is_multiple_of(4));
        let fb: &[u16; PIXELS] = data[1..].try_into().unwrap();
        let mut out = [0; 8192];
        for flipped in [false, true] {
            let n = pack_strip(fb, 0, 0, W, 8, flipped, &mut out);
            assert_eq!(&out[..n], reference(fb, 0, 0, W, 8, flipped));
        }
    }
}

//! Logical buttons-up canvas to the CO5300's native orientation.
pub const W: usize = 466;
pub const PIXELS: usize = W * W;
// Keep a rotated tile's source rows together in PSRAM. A full-width native
// strip revisits 466 different logical rows for every native row, while this
// tile touches at most 64 contiguous source spans and fits in the DMA buffer.
pub const TILE_WIDTH: usize = 64;
pub const TILE_HEIGHT: usize = 56;
pub const MAX_TILE_BYTES: usize = TILE_WIDTH * TILE_HEIGHT * 2;
/// Logical update bounds, right/bottom exclusive. These transport regions
/// do not change the moving-strip GRID stencil or GRID underlay cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogicalRect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}
impl LogicalRect {
    pub const fn right(self) -> usize {
        self.x + self.width
    }
    pub const fn bottom(self) -> usize {
        self.y + self.height
    }
    pub const fn bytes(self) -> usize {
        self.width * self.height * 2
    }
    pub const fn contains(self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}
/// All25 complete96px canvases: live grid(81,111), pitch(61,55), WIN(-17,-21).
/// Static64px canvases are contained. Native(false)=(60,64,316,340),214880B.
/// GRAM includes rectangular padding outside the round glass; do not crop
/// away any source pixel inside the display square or outside-grid glow erase.
pub const EFFECTS: LogicalRect = LogicalRect {
    x: 64,
    y: 90,
    width: 340,
    height: 316,
};
/// The corrected live effect rectangle is already word-aligned in both panel
/// orientations. Restore this exact rectangle before reusing an exchange buffer.
pub const EFFECTS_TRANSFER: LogicalRect = EFFECTS;
pub const GAME_HUD: LogicalRect = LogicalRect {
    x: 108,
    y: 398,
    width: 252,
    height: 68,
};
/// The top8 HUD rows are already present in the effect upload. Main repaints
/// the HUD after reel drawing; only this disjoint tail needs a second window.
pub const GAME_HUD_TAIL: LogicalRect = LogicalRect {
    x: GAME_HUD.x,
    y: EFFECTS.bottom(),
    width: GAME_HUD.width,
    height: GAME_HUD.bottom() - EFFECTS.bottom(),
};
pub const BONUS_HEADER: LogicalRect = LogicalRect {
    x: 88,
    y: 70,
    width: 310,
    height: 33,
};
/// Header y90..103 is covered by EFFECTS; only its uncovered cap remains.
pub const BONUS_HEADER_CAP: LogicalRect = LogicalRect {
    x: 88,
    y: 70,
    width: 310,
    height: 20,
};
/// Disjoint union245120B, or257520B with header (fullscreen434312B).
pub const fn game_regions(bonus_header: bool) -> [Option<LogicalRect>; 3] {
    [
        Some(EFFECTS_TRANSFER),
        Some(GAME_HUD_TAIL),
        if bonus_header {
            Some(BONUS_HEADER_CAP)
        } else {
            None
        },
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeRect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

/// Clip a logical framebuffer rectangle and rotate its bounds into panel space.
/// The CO5300's six-column controller offset is applied separately by Panel.
pub const fn native_rect(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    flipped: bool,
) -> Option<NativeRect> {
    if x >= W || y >= W || width == 0 || height == 0 {
        return None;
    }
    let width = if width > W - x { W - x } else { width };
    let height = if height > W - y { W - y } else { height };
    Some(if flipped {
        NativeRect {
            x: y,
            y: W - x - width,
            width: height,
            height: width,
        }
    } else {
        NativeRect {
            x: W - y - height,
            y: x,
            width: height,
            height: width,
        }
    })
}

pub const fn logical_index(native_x: usize, native_y: usize, flipped: bool) -> usize {
    if flipped {
        native_x * W + (W - 1 - native_y)
    } else {
        (W - 1 - native_x) * W + native_y
    }
}
pub fn wire_pixel(pixels: &[u16], native_x: usize, native_y: usize, flipped: bool) -> [u8; 2] {
    pixels[logical_index(native_x, native_y, flipped)].to_be_bytes()
}

/// Pack a native-panel rectangle in row-major RGB565 big-endian order.
///
/// Traverse contiguous logical framebuffer rows, scattering only into the small
/// internal-SRAM DMA tile. This avoids doing the transpose with strided PSRAM
/// reads, which evict the framebuffer's cache lines before they can be reused.
pub fn pack_tile(
    pixels: &[u16; PIXELS],
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    flipped: bool,
    out: &mut [u8],
) -> usize {
    assert!(width <= TILE_WIDTH && height <= TILE_HEIGHT);
    assert!(x + width <= W && y + height <= W);
    let bytes = width * height * 2;
    assert!(out.len() >= bytes);
    if flipped {
        for dx in 0..width {
            let start = (x + dx) * W + W - y - height;
            let source = &pixels[start..start + height];
            for (dy, &pixel) in source.iter().rev().enumerate() {
                let at = (dy * width + dx) * 2;
                let color = pixel.to_be_bytes();
                out[at] = color[0];
                out[at + 1] = color[1];
            }
        }
    } else {
        for dx in 0..width {
            let start = (W - 1 - x - dx) * W + y;
            let source = &pixels[start..start + height];
            for (dy, &pixel) in source.iter().enumerate() {
                let at = (dy * width + dx) * 2;
                let color = pixel.to_be_bytes();
                out[at] = color[0];
                out[at + 1] = color[1];
            }
        }
    }
    bytes
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation_is_bijective_and_matches_seeder() {
        let mut seen = std::vec![false;PIXELS];
        for y in 0..W {
            for x in 0..W {
                let at = logical_index(W - 1 - y, x, false);
                assert_eq!(at, y * W + x);
                assert!(!seen[at]);
                seen[at] = true;
                assert_eq!(
                    logical_index(W - 1 - y, x, true),
                    (W - 1 - y) * W + W - 1 - x
                );
            }
        }
        assert!(seen.into_iter().all(|v| v));
    }
    #[test]
    fn rgb565_is_converted_exactly_once() {
        let mut fb = std::vec![0;PIXELS];
        let at = logical_index(0, 0, false);
        for (color, bytes) in [
            (0xf800, [0xf8, 0]),
            (0x07e0, [7, 0xe0]),
            (0x001f, [0, 0x1f]),
            (0x081a, [8, 0x1a]),
        ] {
            fb[at] = color;
            assert_eq!(wire_pixel(&fb, 0, 0, false), bytes);
        }
    }

    #[test]
    fn tiled_transfer_matches_every_reference_pixel_in_both_orientations() {
        let fb: std::vec::Vec<u16> = (0..PIXELS)
            .map(|i| (i as u16).wrapping_mul(631).wrapping_add(0x12ab))
            .collect();
        let fb: &[u16; PIXELS] = fb.as_slice().try_into().unwrap();
        for flipped in [false, true] {
            let mut seen = std::vec![false; PIXELS];
            let mut out = [0xa5; MAX_TILE_BYTES + 2];
            for y in (0..W).step_by(TILE_HEIGHT) {
                for x in (0..W).step_by(TILE_WIDTH) {
                    let width = TILE_WIDTH.min(W - x);
                    let height = TILE_HEIGHT.min(W - y);
                    out.fill(0xa5);
                    let n = pack_tile(fb, x, y, width, height, flipped, &mut out);
                    assert_eq!(n, width * height * 2);
                    assert!(out[n..].iter().all(|&b| b == 0xa5));
                    for dy in 0..height {
                        for dx in 0..width {
                            let at = (dy * width + dx) * 2;
                            assert_eq!(
                                &out[at..at + 2],
                                &wire_pixel(fb, x + dx, y + dy, flipped),
                                "tile=({x},{y}) pixel=({dx},{dy}) flipped={flipped}"
                            );
                            let index = (y + dy) * W + x + dx;
                            assert!(!seen[index]);
                            seen[index] = true;
                        }
                    }
                }
            }
            assert!(seen.into_iter().all(|value| value));
        }
    }

    #[test]
    fn native_color_channels_survive_the_contiguous_source_transpose() {
        let mut fb = std::vec![0; PIXELS];
        let fb: &mut [u16; PIXELS] = fb.as_mut_slice().try_into().unwrap();
        for flipped in [false, true] {
            let mut out = [0; 8];
            let colors = [0xf800u16, 0x07e0, 0x001f, 0xffff];
            for (at, &color) in colors.iter().enumerate() {
                fb[logical_index(91 + at % 2, 123 + at / 2, flipped)] = color;
            }
            assert_eq!(pack_tile(fb, 91, 123, 2, 2, flipped, &mut out), 8);
            assert_eq!(out, [0xf8, 0x00, 0x07, 0xe0, 0x00, 0x1f, 0xff, 0xff]);
        }
    }

    #[test]
    fn partial_native_rectangles_touch_exactly_the_requested_logical_pixels() {
        for (x, y, width, height) in [
            (0, 0, W, W),
            (70, 70, 327, 327),
            (71, 71, 325, 325),
            (80, 103, 305, 275),
            (12, 24, 63, 112),
            (0, 0, 1, 1),
            (W - 1, W - 1, 1, 1),
            (W - 2, W - 5, 200, 300),
        ] {
            let clipped_width = width.min(W - x);
            let clipped_height = height.min(W - y);
            for flipped in [false, true] {
                let rect = native_rect(x, y, width, height, flipped).unwrap();
                assert_eq!(rect.width * rect.height, clipped_width * clipped_height);
                let mut seen = std::vec![false; PIXELS];
                for ny in rect.y..rect.y + rect.height {
                    for nx in rect.x..rect.x + rect.width {
                        let at = logical_index(nx, ny, flipped);
                        let lx = at % W;
                        let ly = at / W;
                        assert!((x..x + clipped_width).contains(&lx));
                        assert!((y..y + clipped_height).contains(&ly));
                        assert!(!seen[at]);
                        seen[at] = true;
                    }
                }
                for ly in y..y + clipped_height {
                    for lx in x..x + clipped_width {
                        assert!(seen[ly * W + lx]);
                    }
                }
            }
        }
    }

    #[test]
    fn partial_reel_tiles_preserve_the_native_color_sequence() {
        let fb: std::vec::Vec<u16> = (0..PIXELS).map(|i| i as u16).collect();
        let fb: &[u16; PIXELS] = fb.as_slice().try_into().unwrap();
        for flipped in [false, true] {
            let rect = native_rect(80, 103, 305, 275, flipped).unwrap();
            let mut out = [0; MAX_TILE_BYTES];
            let mut pixels = 0;
            for y in (rect.y..rect.y + rect.height).step_by(TILE_HEIGHT) {
                for x in (rect.x..rect.x + rect.width).step_by(TILE_WIDTH) {
                    let width = TILE_WIDTH.min(rect.x + rect.width - x);
                    let height = TILE_HEIGHT.min(rect.y + rect.height - y);
                    let bytes = pack_tile(fb, x, y, width, height, flipped, &mut out);
                    pixels += bytes / 2;
                    for dy in 0..height {
                        for dx in 0..width {
                            let at = (dy * width + dx) * 2;
                            assert_eq!(&out[at..at + 2], &wire_pixel(fb, x + dx, y + dy, flipped));
                        }
                    }
                }
            }
            assert_eq!(pixels, 305 * 275);
        }
    }

    #[test]
    fn empty_or_outside_rectangles_do_not_produce_windows() {
        for flipped in [false, true] {
            assert_eq!(native_rect(0, 0, 0, 20, flipped), None);
            assert_eq!(native_rect(0, 0, 20, 0, flipped), None);
            assert_eq!(native_rect(W, 0, 20, 20, flipped), None);
            assert_eq!(native_rect(0, W, 20, 20, flipped), None);
            assert_eq!(native_rect(usize::MAX, 0, 20, 20, flipped), None);
            assert_eq!(native_rect(0, usize::MAX, 20, 20, flipped), None);
            let clipped = native_rect(W - 1, W - 1, usize::MAX, usize::MAX, flipped).unwrap();
            assert_eq!(clipped.width * clipped.height, 1);
        }
    }
}

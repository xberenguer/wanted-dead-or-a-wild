//! Separate original projected scenery/cabinet for feature results. Read-only
//! ROM pixels; lossless RGBA palette, no cache/framebuffer/PSRAM allocation.
//! Final RGB565 conversion retains the port's disclosed GPU/filtering limit.
use crate::{
    game::Mode,
    render::{PIXELS, W},
};
const DATA: &[u8] = include_bytes!("../assets/result-layers/layers.bin");
pub const PACK_BYTES: usize = 2_724_196;
const _: () = assert!(DATA.len() == PACK_BYTES);
fn u32_at(at: usize) -> usize {
    u32::from_le_bytes(DATA[at..at + 4].try_into().unwrap()) as usize
}
fn u16_at(at: usize) -> usize {
    u16::from_le_bytes(DATA[at..at + 2].try_into().unwrap()) as usize
}
#[derive(Clone, Copy)]
pub struct Layers {
    background: usize,
    indices: usize,
    palette: usize,
    colors: usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}
impl Layers {
    pub fn for_mode(mode: Mode) -> Self {
        let n = match mode {
            Mode::Train => 0,
            Mode::Duel => 1,
            _ => 2,
        };
        let at = 32 + n * 32;
        Self {
            background: u32_at(at),
            indices: u32_at(at + 4),
            palette: u32_at(at + 8),
            colors: u32_at(at + 12),
            x: u16_at(at + 16),
            y: u16_at(at + 18),
            width: u16_at(at + 20),
            height: u16_at(at + 22),
        }
    }
    pub fn background(self, x: usize, y: usize) -> [u8; 3] {
        assert!(x < W && y < W);
        let at = self.background + (y * W + x) * 3;
        DATA[at..at + 3].try_into().unwrap()
    }
    pub fn cabinet(self, x: usize, y: usize) -> [u8; 4] {
        if x < self.x || y < self.y || x >= self.x + self.width || y >= self.y + self.height {
            return [0; 4];
        }
        let id = u16_at(self.indices + ((y - self.y) * self.width + x - self.x) * 2);
        assert!(id < self.colors);
        DATA[self.palette + id * 4..self.palette + id * 4 + 4]
            .try_into()
            .unwrap()
    }
    pub fn pixel(self, x: usize, y: usize, opacity: u8) -> u16 {
        let bg = self.background(x, y);
        if opacity == 0 {
            return crate::render::rgb(bg[0] as u16, bg[1] as u16, bg[2] as u16);
        }
        let fg = self.cabinet(x, y);
        let a = (u32::from(fg[3]) * u32::from(opacity) + 127) / 255;
        let rgb: [u16; 3] = core::array::from_fn(|c| {
            ((u32::from(fg[c]) * a + u32::from(bg[c]) * (255 - a) + 127) / 255) as u16
        });
        crate::render::rgb(rgb[0], rgb[1], rgb[2])
    }
    pub fn draw(
        self,
        p: &mut [u16; PIXELS],
        opacity: u8,
        rect: (i32, i32, i32, i32),
        mut poll: impl FnMut(),
    ) {
        let (x, y, w, h) = rect;
        for yy in y.max(0)..(y + h).min(W as i32) {
            if yy % 8 == 0 {
                poll();
            }
            for xx in x.max(0)..(x + w).min(W as i32) {
                p[yy as usize * W + xx as usize] = self.pixel(xx as usize, yy as usize, opacity);
            }
        }
    }
}

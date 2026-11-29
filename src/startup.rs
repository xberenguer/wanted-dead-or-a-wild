//! Original 1.75.1 startup artwork, converted to native RGB565.
//! These are static source scenes, not a claim of original GPU filtering.
//! Funding belongs to the operator; continuing the overview never edits funds.
use crate::{
    feature_intro::{Error, Pack},
    render::{PIXELS, W},
};
const LOADER: &[u8] = include_bytes!("../assets/startup/loader.bin");
const OVERVIEW: &[u8] = include_bytes!("../assets/startup/overview.bin");
pub const SHOW_AFTER_MS: u32 = 300;
/// Source progress geometry at 466². One conservative transport rectangle.
pub const PROGRESS_RECT: (usize, usize, usize, usize) = (96, 300, 272, 20);
pub fn draw_loader(pixels: &mut [u16; PIXELS], mut poll: impl FnMut()) -> Result<(), Error> {
    Pack::open_startup(LOADER, b"WFLDR001", &mut poll)?.draw_with_poll(pixels, &mut poll)
}
pub fn draw_overview(pixels: &mut [u16; PIXELS], mut poll: impl FnMut()) -> Result<(), Error> {
    Pack::open_startup(OVERVIEW, b"WFOVR001", &mut poll)?.draw_with_poll(pixels, &mut poll)
}
/// Actual completed-byte fraction, clamped at both ends. No timed animation or
/// fixed admission delay. Subpixel edge coverage follows the source rectangle.
pub fn progress(pixels: &mut [u16; PIXELS], complete: usize, total: usize) {
    if total == 0 {
        return;
    }
    let base = include_bytes!("../assets/startup/progress-background.rgb565");
    for y in 0..20 {
        for x in 0..272 {
            let at = (y * 272 + x) * 2;
            pixels[(y + 300) * W + x + 96] = u16::from_le_bytes([base[at], base[at + 1]]);
        }
    }
    let right = 99.01994796183867 + 263.11014744145706 * complete.min(total) as f64 / total as f64;
    for y in 303..316 {
        let cy = ((y + 1) as f64).min(315.8534258456201) - (y as f64).max(303.7285342584562);
        if cy <= 0. {
            continue;
        }
        for x in 99..363 {
            let cx = ((x + 1) as f64).min(right) - (x as f64).max(99.01994796183867);
            if cx <= 0. {
                continue;
            }
            let alpha = (cx.min(1.) * cy * 256.).min(256.) as u32;
            let p = &mut pixels[y * W + x];
            let old = *p;
            let mix = |a: u32, b: u32| (a * alpha + b * (256 - alpha) + 128) >> 8;
            *p = ((mix(30, u32::from(old >> 11)) << 11)
                | (mix(39, u32::from((old >> 5) & 63)) << 5)
                | mix(0, u32::from(old & 31))) as u16;
        }
    }
}

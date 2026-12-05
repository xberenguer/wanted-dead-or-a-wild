//! Shared original1.75.1 Wc feature-result dialog. Outcome/accounting stay in Game.
//! Literal camera/ObjectFit anchors and original font/atlas resources are baked
//! separately; CPU MSDF/alpha/RGB565 conversion is an explicit approximation.
use crate::{
    app::App,
    render::{PIXELS, W},
};
const DATA: &[u8] = include_bytes!("../assets/feature-result/glyphs.bin");
#[derive(Clone, Copy)]
struct Glyph {
    font: u8,
    ch: u8,
    offset: usize,
    width: usize,
    height: usize,
    advance: f64,
    bx: f64,
    by: f64,
}
include!("feature_result_glyphs.rs");
pub const COUNT_START_MS: u32 = 250;
/// Original featureExitSceneTransition: object alpha1 ->0 over250ms.
/// Scene RGB1 ->.65 is a separate control (Oc writes xyz, never w).
pub fn reel_alpha(elapsed: u32) -> u8 {
    (((COUNT_START_MS - elapsed.min(COUNT_START_MS)) * 255 + COUNT_START_MS / 2) / COUNT_START_MS)
        as u8
}
pub fn preparing(app: &App, now: u32) -> bool {
    app.screen == crate::app::Screen::Game
        && app.game.phase == crate::game::Phase::Summary
        && !app.result_transition.active()
        && now.wrapping_sub(app.game.since) < COUNT_START_MS
}
pub fn scene_dim_25k(elapsed: u32) -> u32 {
    25_000 - 35 * elapsed.min(COUNT_START_MS)
}
pub const COUNT_DURATION_MS: u32 = 2000;
/// Wc's DialogConfig enterTween lasts .5s, concurrent with the number count.
pub const TEXT_ENTER_MS: u32 = 500;
pub const ENTRY_COMPLETE_MS: u32 = COUNT_START_MS + TEXT_ENTER_MS;
pub const AMOUNT_RECT: (i32, i32, i32, i32) = (20, 174, 426, 118);
pub const ENTRY_RECT: (i32, i32, i32, i32) = (20, 112, 426, 312);
pub const SCENE_FADE_MS: u32 = 500;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    Idle,
    Exiting { since: u32 },
    Restoring { since: u32 },
}
impl Transition {
    pub const fn active(self) -> bool {
        !matches!(self, Self::Idle)
    }
    /// Original Uc fades the .65 feature scene to black, swaps at .5s, then
    /// starts its independent .5s Base fade. Integer RGB565 remains approximate.
    pub fn opacity_50k(self, now: u32) -> u32 {
        match self {
            Self::Idle => 50_000,
            Self::Exiting { since } => {
                65 * (SCENE_FADE_MS - now.wrapping_sub(since).min(SCENE_FADE_MS))
            }
            Self::Restoring { since } => 100 * now.wrapping_sub(since).min(SCENE_FADE_MS),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    Full,
    Entry,
    Numbers,
}
/// Admission is per retained canvas, not just per scene or current clock.
pub const fn update_for(elapsed: u32, previous: Option<u32>) -> Update {
    match previous {
        Some(age) if numbers_only(elapsed, age >= ENTRY_COMPLETE_MS) => Update::Numbers,
        Some(age) if elapsed >= COUNT_START_MS && age >= COUNT_START_MS => Update::Entry,
        _ => Update::Full,
    }
}
/// The original easing takes an independent Math.random() sample. Keeping that
/// sample explicit lets unchanged original-code fixtures verify the curve.
pub fn enter_opacity(elapsed: u32, random: u16) -> f64 {
    let t = f64::from(elapsed.min(TEXT_ENTER_MS)) / f64::from(TEXT_ENTER_MS);
    f64::from(random) / 65536. * t * (1. - t) + t
}
/// Cosmetic samples are deliberately separate from outcome entropy. The exact
/// browser random sequence is unavailable; this clock hash is reproducible.
fn cosmetic_sample(mut x: u32) -> u16 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    ((x ^ (x >> 16)) >> 16) as u16
}
/// Each retained canvas must first contain a fully opaque text frame. Merely
/// reaching the fade deadline does not make its older pixels safe to retain.
pub const fn numbers_only(elapsed: u32, canvas_stable: bool) -> bool {
    elapsed >= ENTRY_COMPLETE_MS && canvas_stable
}
fn glyph(font: u8, ch: u8) -> Option<Glyph> {
    GLYPHS
        .iter()
        .find(|g| g.font == font && g.ch == ch)
        .copied()
}
pub fn displayed_total(total: u64, elapsed: u32) -> u64 {
    let t = elapsed
        .saturating_sub(COUNT_START_MS)
        .min(COUNT_DURATION_MS) as u64;
    total / 2000 * t + (total % 2000) * t / 2000
}
fn sample(g: Glyph, x: i32, y: i32, c: usize) -> u32 {
    if x < 0 || y < 0 || x >= g.width as i32 || y >= g.height as i32 {
        0
    } else {
        u32::from(DATA[g.offset + (y as usize * g.width + x as usize) * 4 + c])
    }
}
fn sprite(
    p: &mut [u16; PIXELS],
    g: Glyph,
    x: f64,
    y: f64,
    q: f64,
    opacity: u8,
    poll: &mut dyn FnMut(),
) {
    if opacity == 0 {
        return;
    }
    let width = libm::ceil(g.width as f64 * q + 1.) as i32;
    let height = libm::ceil(g.height as f64 * q + 1.) as i32;
    let x0 = libm::floor(x) as i32;
    let y0 = libm::floor(y) as i32;
    // Quantize the resampling transform once per glyph, never run software f64
    // division/floor for every pixel on the S3. Source atlas/color data stay intact.
    let step = libm::floor(65536. / q) as i32;
    let sx0 = libm::floor(((f64::from(x0) + 0.5 - x) / q - 0.5) * 65536.) as i32;
    let sy0 = libm::floor(((f64::from(y0) + 0.5 - y) / q - 0.5) * 65536.) as i32;
    for dy in 0..height {
        let yy = y0 + dy;
        if yy < 0 || yy >= W as i32 {
            continue;
        }
        if dy % 8 == 0 {
            poll()
        }
        let sy = sy0 + dy * step;
        let iy = sy >> 16;
        let fy = ((sy & 65535) >> 8) as u32;
        for dx in 0..width {
            let xx = x0 + dx;
            if xx < 0 || xx >= W as i32 {
                continue;
            }
            let sx = sx0 + dx * step;
            let ix = sx >> 16;
            let fx = ((sx & 65535) >> 8) as u32;
            let rgba: [u32; 4] = core::array::from_fn(|c| {
                let a = sample(g, ix, iy, c) * (256 - fx) + sample(g, ix + 1, iy, c) * fx;
                let b = sample(g, ix, iy + 1, c) * (256 - fx) + sample(g, ix + 1, iy + 1, c) * fx;
                (a * (256 - fy) + b * fy + 32768) >> 16
            });
            let a = (rgba[3] * u32::from(opacity) + 127) / 255;
            if a == 0 {
                continue;
            }
            let at = yy as usize * W + xx as usize;
            let old = p[at];
            let bg = [
                u32::from((old >> 11) & 31) * 255 / 31,
                u32::from((old >> 5) & 63) * 255 / 63,
                u32::from(old & 31) * 255 / 31,
            ];
            let c: [u32; 3] =
                core::array::from_fn(|i| (rgba[i] * a + bg[i] * (255 - a) + 127) / 255);
            p[at] = (((c[0] >> 3) << 11) | ((c[1] >> 2) << 5) | (c[2] >> 3)) as u16;
        }
    }
}
fn text(p: &mut [u16; PIXELS], s: &str, font: u8, y: f64, opacity: u8, poll: &mut dyn FnMut()) {
    let mut width = 0.;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut prev: Option<u8> = None;
    for ch in s.bytes() {
        if let Some(g) = glyph(font, ch) {
            if let Some(a) = prev.filter(|_| font == 1) {
                width += KERNING
                    .iter()
                    .find(|&&(x, z, _)| x == a && z == ch)
                    .map_or(0., |&(_, _, v)| v)
            }
            lo = lo.min(g.by);
            hi = hi.max(g.by + g.height as f64);
            width += g.advance;
            prev = Some(ch)
        }
    }
    if font == 0 {
        width -= NUMBER_TRACKING
    }
    if width <= 0. {
        return;
    }
    let q = (420. / width).min(1.);
    let mut x = 233. - width * q / 2.;
    let top = y - (lo + hi) * q / 2.;
    prev = None;
    for ch in s.bytes() {
        if let Some(g) = glyph(font, ch) {
            if let Some(a) = prev.filter(|_| font == 1) {
                x += q * KERNING
                    .iter()
                    .find(|&&(u, v, _)| u == a && v == ch)
                    .map_or(0., |&(_, _, v)| v)
            }
            sprite(p, g, x + g.bx * q, top + g.by * q, q, opacity, poll);
            x += g.advance * q;
            prev = Some(ch)
        }
    }
}
pub fn amount(p: &mut [u16; PIXELS], app: &App, now: u32, poll: &mut dyn FnMut()) {
    let elapsed = now.wrapping_sub(app.game.since);
    if elapsed < COUNT_START_MS {
        return;
    }
    let v = displayed_total(app.game.round_win, elapsed);
    let s = crate::render::money(v);
    // Wc attaches this number view beside the dialog, with alpha1 -> alpha1;
    // it must not inherit the title/footer's flickering fade.
    text(p, s.str(), 0, AMOUNT_Y, 255, poll);
}
pub fn draw(p: &mut [u16; PIXELS], app: &App, now: u32, poll: &mut dyn FnMut()) {
    let elapsed = now.wrapping_sub(app.game.since);
    let opacity = (255.
        * enter_opacity(
            elapsed.saturating_sub(COUNT_START_MS),
            cosmetic_sample(elapsed),
        )
        + 0.5) as u8;
    let title = glyph(2, 128).unwrap();
    sprite(
        p,
        title,
        233. - title.width as f64 / 2.,
        TITLE_Y - title.height as f64 / 2.,
        1.,
        opacity,
        poll,
    );
    amount(p, app, now, poll);
    use core::fmt::Write;
    let mut footer = crate::render::Text::new();
    let _ = write!(footer, "{} free spins played", app.feature_rounds);
    text(p, footer.str(), 1, ROUNDS_Y, opacity, poll);
    let g = glyph(2, 129).unwrap();
    sprite(
        p,
        g,
        233. - g.width as f64 / 2.,
        CONTINUE_Y - g.height as f64 / 2.,
        1.,
        opacity,
        poll,
    );
}

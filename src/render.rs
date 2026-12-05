use crate::asset_view::RenderAssets;
use crate::{
    app::{App, BuyAction, MAIN_MENU, MENU, SETTINGS_ITEMS, Screen},
    assets::{self, Glyph},
    game::{self, Mode, Phase},
};
use core::fmt::Write;

/// Source presentation state is advanced once by the engine, never by drawing
/// either exchange buffer. This interface preserves the source layer order:
/// textured paylines below tiles, then active tiles/stickies above static art.
pub trait ReelEffects {
    /// Service native streaming audio during bounded full-scene decoding.
    /// This callback never advances presentation or gameplay state.
    fn poll(&mut self) {}
    /// Cells whose current original effect replaces their ordinary static art.
    fn replaced_symbols(&self) -> u32 {
        0
    }
    /// A connected source coordinator owns win selection and visual lifetimes.
    fn handles_wins(&self) -> bool {
        false
    }
    /// Train has a separate stationary foreground object, while its visible
    /// backing keeps moving. A connected source adapter draws that foreground.
    fn handles_sticky_foreground(&self) -> bool {
        false
    }
    /// Optional complete retained backing pass. false selects the full legacy
    /// backing path; a partial/incomplete object view must never return true.
    fn draw_backings(
        &mut self,
        _pixels: &mut [u16; PIXELS],
        _game: &game::Game,
        _opacity: u8,
    ) -> bool {
        false
    }
    fn before_symbols(&mut self, _pixels: &mut [u16; PIXELS], _game: &game::Game, _opacity: u8) {}
    fn after_symbols(&mut self, _pixels: &mut [u16; PIXELS], _game: &game::Game, _opacity: u8) {}
}
pub struct NoReelEffects;
impl ReelEffects for NoReelEffects {}
pub const W: usize = 466;
pub const PIXELS: usize = W * W;
// Same integer center/radius and inclusive edge as the original pixel test.
// Compute the two clear spans once at compile time instead of squaring every
// coordinate on every full scene redraw. u16 keeps the table under2KiB.
const ROUND_SPANS: [[u16; 2]; W] = round_spans();
const fn round_spans() -> [[u16; 2]; W] {
    let mut spans = [[0; 2]; W];
    let mut y = 0;
    while y < W {
        let dy = y as i32 - 233;
        let mut inside = 0;
        let mut outside = 234;
        while inside + 1 < outside {
            let dx = (inside + outside) / 2;
            if dx * dx + dy * dy <= 233 * 233 {
                inside = dx;
            } else {
                outside = dx;
            }
        }
        let right = 234 + inside as usize;
        spans[y] = [
            (233 - inside) as u16,
            if right < W { right } else { W } as u16,
        ];
        y += 1;
    }
    spans
}

pub(crate) fn copy_rgb565_le(target: &mut [u16], bytes: &[u8]) {
    #[cfg(target_endian = "little")]
    {
        // SAFETY: every u16 bit pattern is valid. align_to returns an aligned,
        // in-bounds immutable view; its lifetime remains tied to bytes. Only
        // use the view when it covers the complete even-sized source span.
        let (prefix, words, suffix) = unsafe { bytes.align_to::<u16>() };
        if prefix.is_empty() && suffix.is_empty() {
            target.copy_from_slice(words);
            return;
        }
    }
    // The byte path supports unaligned data and big-endian host tools without
    // unaligned u16 loads or interpreting little-endian bytes as native words.
    for (dst, src) in target.iter_mut().zip(bytes.chunks_exact(2)) {
        *dst = u16::from_le_bytes([src[0], src[1]]);
    }
}
pub const HUD_RECT: (i32, i32, i32, i32) = (108, 399, 251, 31);
pub const AUTOPLAY_RECT: (i32, i32, i32, i32) = (333, 400, 24, 28);
pub const FREE_SPINS_RECT: (i32, i32, i32, i32) = (185, 433, 96, 21);
pub const DEAD_COUNTER_RECT: (i32, i32, i32, i32) = (88, 70, 310, 33);
pub use crate::layout::{
    REEL_HEIGHT, REEL_PITCH_X, REEL_PITCH_Y, REEL_WIDTH, REEL_X, REEL_Y, STATIC_DX, STATIC_DY,
    SYMBOL_SIDE, WIN_DX, WIN_DY,
};
// All authored96px canvases, with one bounded column of transfer padding on
// either side to retain the existing aligned panel packing path.
pub const REEL_EFFECTS_RECT: (i32, i32, i32, i32) = (
    (REEL_X + WIN_DX) & !1,
    REEL_Y + WIN_DY,
    ((REEL_X + 4 * REEL_PITCH_X + WIN_DX + 96 + 1) & !1) - ((REEL_X + WIN_DX) & !1),
    4 * REEL_PITCH_Y + 96,
);
// Compatibility aliases; rectangular geometry uses explicit X/Y constants.
pub const REEL_PITCH: i32 = REEL_PITCH_Y;
pub const REEL_SIZE: i32 = REEL_WIDTH;
/// A signed virtual strip: old symbols occupy 0..5, and result symbols live
/// at -N..5-N, where N is this reel's integer final travel. Hash filler consumes
/// no game RNG. Positive travel moves the strip down; signed offsets preserve
/// both the authored start back-kick and final overshoot/rebound.
fn strip_symbol(game: &game::Game, column: usize, index: i32, target: u32) -> u8 {
    if (0..5).contains(&index) {
        game.previous_grid[index as usize][column]
    } else if (0..5).contains(&(index + target as i32)) {
        game.grid[(index + target as i32) as usize][column]
    } else {
        let x = (index as i64 as u64).wrapping_mul(0x9e3779b97f4a7c15)
            ^ game.rng
            ^ (column as u64 * 17);
        1 + ((x ^ (x >> 32)) % 10) as u8
    }
}
pub fn blend_rgb565(dst: u16, src: u16, opacity: u8) -> u16 {
    let a = u32::from(opacity);
    let mix = |s: u32, d: u32| (s * a + d * (255 - a) + 127) / 255;
    let s = u32::from(src);
    let d = u32::from(dst);
    ((mix(s >> 11, d >> 11) << 11) | (mix((s >> 5) & 63, (d >> 5) & 63) << 5) | mix(s & 31, d & 31))
        as u16
}
pub const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}
const GOLD: u16 = rgb(224, 186, 96);
const IVORY: u16 = rgb(242, 233, 199);
const GREEN: u16 = rgb(74, 164, 137);
pub struct Canvas<'a, D = &'a [u8]> {
    pub pixels: &'a mut [u16; PIXELS],
    pub data: D,
    /// Optional SRAM copy of contiguous symbol images 5 through 21.
    pub sprites: Option<&'a [u8]>,
}
pub struct Text {
    buf: [u8; 96],
    len: usize,
}
impl Text {
    pub fn new() -> Self {
        Self {
            buf: [0; 96],
            len: 0,
        }
    }
    pub fn str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}
impl Write for Text {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let n = s.len().min(96 - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}
pub fn money(v: u64) -> Text {
    let mut t = Text::new();
    let _ = write!(t, "{}.{:02}", v / 100, v % 100);
    t
}
fn hud_money(v: u64) -> Text {
    let mut whole = Text::new();
    let _ = write!(whole, "{}", v / 100);
    let digits = whole.str().as_bytes();
    let mut value = Text::new();
    let _ = value.write_char('$');
    for (i, &digit) in digits.iter().enumerate() {
        if i != 0 && (digits.len() - i) % 3 == 0 {
            let _ = value.write_char(',');
        }
        let _ = value.write_char(digit as char);
    }
    let _ = write!(value, ".{:02}", v % 100);
    value
}
fn credit_balance(v: u64) -> Text {
    if v == 0 {
        let mut value = Text::new();
        let _ = value.write_str("$0,000.00");
        value
    } else {
        hud_money(v)
    }
}
impl<'a, D: RenderAssets + Copy> Canvas<'a, D> {
    pub fn pixel(&mut self, x: i32, y: i32, c: u16) {
        if x >= 0 && y >= 0 && x < W as i32 && y < W as i32 {
            self.pixels[y as usize * W + x as usize] = c
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u16) {
        for yy in y.max(0)..(y + h).min(W as i32) {
            let a = (x.max(0) as usize).min(W);
            let b = ((x + w).max(0) as usize).min(W);
            if b > a {
                self.pixels[yy as usize * W + a..yy as usize * W + b].fill(c)
            }
        }
    }
    pub fn line(&mut self, mut x: i32, mut y: i32, x2: i32, y2: i32, c: u16) {
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let dy = -(y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.pixel(x, y, c);
            if x == x2 && y == y2 {
                break;
            }
            let e = 2 * err;
            if e >= dy {
                err += dy;
                x += sx
            }
            if e <= dx {
                err += dx;
                y += sy
            }
        }
    }
    pub fn border(&mut self, x: i32, y: i32, w: i32, h: i32, c: u16) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c)
    }
    pub fn circle(&mut self, cx: i32, cy: i32, r: i32, c: u16) {
        let mut x = r;
        let mut y = 0;
        let mut e = 0;
        while x >= y {
            for (a, b) in [
                (x, y),
                (y, x),
                (-y, x),
                (-x, y),
                (-x, -y),
                (-y, -x),
                (y, -x),
                (x, -y),
            ] {
                self.pixel(cx + a, cy + b, c)
            }
            y += 1;
            if e <= 0 {
                e += 2 * y + 1
            }
            if e > 0 {
                x -= 1;
                e -= 2 * x + 1
            }
        }
    }
    /// Native RGB565 source-over. Sprite alpha is independent of the scene's
    /// RGB dim; fading each mesh preserves overlaps with the separate cabinet.
    pub fn sprite_clipped_alpha(
        &mut self,
        id: usize,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        clip: (i32, i32, i32, i32),
        opacity: u8,
    ) {
        if opacity == 0 || w == 0 || h == 0 || w > W {
            return;
        }
        let (cx, cy, cw, ch) = clip;
        if opacity == 255 {
            self.image_clipped(id, x, y, w, h, cx, cy, cw, ch);
            return;
        }
        assert!(id >= 4, "only sprite images have per-object alpha");
        let im = assets::IMAGES[id];
        let n = im.w * im.h * 2;
        let cached = if (5..=21).contains(&id) {
            self.sprites.and_then(|p| {
                let start = im.offset - assets::IMAGES[5].offset;
                p.get(start..start + n)
            })
        } else {
            None
        };
        let Some(bytes) = cached.or_else(|| self.data.range(im.offset, n)) else {
            return;
        };
        for py in y.max(cy).max(0)..(y + h as i32).min(cy + ch).min(W as i32) {
            let sy = (py - y) as usize * im.h / h;
            for px in x.max(cx).max(0)..(x + w as i32).min(cx + cw).min(W as i32) {
                let sx = (px - x) as usize * im.w / w;
                let at = (sy * im.w + sx) * 2;
                let color = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
                if color != 0xf81f {
                    let p = &mut self.pixels[py as usize * W + px as usize];
                    *p = blend_rgb565(*p, color, opacity);
                }
            }
        }
    }
    pub fn image(&mut self, id: usize, x: i32, y: i32, w: usize, h: usize) {
        let data = self.data;
        let im = assets::IMAGES[id];
        // Four opaque, native-sized backgrounds need neither scaling nor alpha
        // checks. Copy contiguous RGB565 spans instead of dividing per pixel.
        if id < 4 && x == 0 && y == 0 && w == W && h == W {
            if let Some(bg) = data.background(id) {
                if bg
                    .render_rect(
                        self.pixels,
                        W,
                        crate::background::Rect {
                            x: 0,
                            y: 0,
                            width: W,
                            height: W,
                        },
                    )
                    .is_err()
                {
                    data.background_error();
                }
            } else if let Some(bytes) = data.range(im.offset, PIXELS * 2) {
                copy_rgb565_le(self.pixels, bytes);
            }
            return;
        }
        self.image_clipped(id, x, y, w, h, 0, 0, W as i32, W as i32);
    }
    /// Draw a scaled sprite with a destination scissor, so rolling symbols
    /// never spill into the adjacent reel, the frame, or the round caps.
    pub fn image_clipped(
        &mut self,
        id: usize,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        cx: i32,
        cy: i32,
        cw: i32,
        ch: i32,
    ) {
        let data = self.data;
        if w == 0 || h == 0 || w > W {
            return;
        }
        if let Some(bg) = data.background(id) {
            let left = x.max(cx).max(0);
            let right = (x + w as i32).min(cx + cw).min(W as i32);
            let top = y.max(cy).max(0);
            let bottom = (y + h as i32).min(cy + ch).min(W as i32);
            if left >= right || top >= bottom {
                return;
            }
            if w == W && h == W {
                for py in top..bottom {
                    let at = py as usize * W + left as usize;
                    let n = (right - left) as usize;
                    if bg
                        .restore_span(
                            (left - x) as usize,
                            (py - y) as usize,
                            &mut self.pixels[at..at + n],
                        )
                        .is_err()
                    {
                        data.background_error();
                        return;
                    }
                }
            } else {
                let mut row = [0u16; W];
                for py in top..bottom {
                    let sy = ((py - y) as usize * W / h).min(W - 1);
                    if bg.restore_span(0, sy, &mut row).is_err() {
                        data.background_error();
                        return;
                    }
                    for px in left..right {
                        let sx = ((px - x) as usize * W / w).min(W - 1);
                        let value = row[sx];
                        if value != 0xf81f {
                            self.pixels[py as usize * W + px as usize] = value;
                        }
                    }
                }
            }
            return;
        }
        let im = assets::IMAGES[id];
        let image_end = im.offset + im.w * im.h * 2;
        let cached = if (5..=21).contains(&id) {
            self.sprites.and_then(|cache| {
                let base = assets::IMAGES[5].offset;
                cache.get(im.offset - base..image_end - base)
            })
        } else {
            None
        };
        let Some(bytes) = cached.or_else(|| data.range(im.offset, image_end - im.offset)) else {
            return;
        };
        let left = x.max(cx).max(0);
        let right = (x + w as i32).min(cx + cw).min(W as i32);
        let top = y.max(cy).max(0);
        let bottom = (y + h as i32).min(cy + ch).min(W as i32);
        if left >= right || top >= bottom {
            return;
        }
        if w == im.w && h == im.h {
            #[cfg(target_endian = "little")]
            {
                // SAFETY: u16 accepts every bit pattern. align_to supplies an
                // aligned immutable view bounded by bytes and with its lifetime.
                // Check the COMPLETE image once, before any clipped row loop.
                let (prefix, words, suffix) = unsafe { bytes.align_to::<u16>() };
                if prefix.is_empty() && suffix.is_empty() {
                    for dy in top..bottom {
                        let begin = (dy - y) as usize * im.w + (left - x) as usize;
                        let end = begin + (right - left) as usize;
                        let target = &mut self.pixels
                            [dy as usize * W + left as usize..dy as usize * W + right as usize];
                        let source = &words[begin..end];
                        if id < 4 {
                            target.copy_from_slice(source);
                        } else {
                            for (dst, &color) in target.iter_mut().zip(source) {
                                if color != 0xf81f {
                                    *dst = color;
                                }
                            }
                        }
                    }
                    return;
                }
            }
            for dy in top..bottom {
                let begin = ((dy - y) as usize * im.w + (left - x) as usize) * 2;
                let end = begin + (right - left) as usize * 2;
                let target = &mut self.pixels
                    [dy as usize * W + left as usize..dy as usize * W + right as usize];
                if id < 4 {
                    // The four native backgrounds are opaque, including when
                    // restoring only the reel viewport or a stationary cap.
                    copy_rgb565_le(target, &bytes[begin..end]);
                    continue;
                }
                for (dst, src) in target.iter_mut().zip(bytes[begin..end].chunks_exact(2)) {
                    let c = u16::from_le_bytes([src[0], src[1]]);
                    if c != 0xf81f {
                        *dst = c;
                    }
                }
            }
            return;
        }
        let mut columns = [0usize; W];
        for dx in left..right {
            columns[(dx - left) as usize] = (dx - x) as usize * im.w / w * 2;
        }
        for dy in top..bottom {
            let source_row = (dy - y) as usize * im.h / h * im.w * 2;
            let row =
                &mut self.pixels[dy as usize * W + left as usize..dy as usize * W + right as usize];
            for (i, dst) in row.iter_mut().enumerate() {
                let at = source_row + columns[i];
                let c = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
                if c != 0xf81f {
                    *dst = c;
                }
            }
        }
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32, font: &[Glyph], color: u16) {
        self.text_clipped(s, x, y, font, color, (0, 0, W as i32, W as i32));
    }
    fn text_clipped(
        &mut self,
        s: &str,
        mut x: i32,
        y: i32,
        font: &[Glyph],
        color: u16,
        clip: (i32, i32, i32, i32),
    ) {
        let data = self.data;
        let (cx, cy, cw, ch) = clip;
        for c in s.bytes() {
            if let Some(g) = font.iter().find(|g| g.c == c) {
                let im = assets::IMAGES[g.image];
                let Some(bytes) = data.range(im.offset, im.w * im.h * 2) else {
                    continue;
                };
                for yy in 0..im.h {
                    for xx in 0..im.w {
                        let a = (yy * im.w + xx) * 2;
                        let v = u16::from_le_bytes([bytes[a], bytes[a + 1]]);
                        if v != 0xf81f {
                            let px = x + g.x + xx as i32;
                            let py = y + g.y + yy as i32;
                            if px >= cx && px < cx + cw && py >= cy && py < cy + ch {
                                self.pixel(px, py, color);
                            }
                        }
                    }
                }
                x += g.advance
            } else {
                x += 6
            }
        }
    }
    pub fn center(&mut self, s: &str, y: i32, font: &[Glyph], color: u16) {
        let x = (W as i32 - text_width(s, font)) / 2;
        self.text(s, x, y, font, color)
    }
    fn panel(&mut self, y: i32, h: i32) {
        self.rect(63, y, 340, h, rgb(22, 15, 12));
        self.border(63, y, 340, h, GOLD)
    }
    fn game_panel(&mut self, y: i32, h: i32) {
        self.rect(REEL_X, y, REEL_WIDTH, h, rgb(22, 15, 12));
        self.border(REEL_X, y, REEL_WIDTH, h, GOLD);
    }
    fn game_center(&mut self, s: &str, y: i32, font: &[Glyph], color: u16) {
        let x = (W as i32 - text_width(s, font)) / 2;
        self.text_clipped(
            s,
            x,
            y,
            font,
            color,
            (REEL_X, REEL_Y, REEL_WIDTH, REEL_HEIGHT),
        );
    }
    fn hud_value(&mut self, s: &str, x: i32, y: i32, width: i32, height: i32) {
        let data = self.data;
        let font = assets::HUD_VALUE;
        let full_width = text_width(s, font).max(1);
        let fitted_width = full_width.min(width);
        // The original UI reduces the font size for long values. Preserve
        // that behavior, including both dimensions and the value baseline.
        let baseline = y + 17; // HacksawUI Bold16 ascent.
        let mut cursor = 0;
        for c in s.bytes() {
            if let Some(g) = font.iter().find(|g| g.c == c) {
                let im = assets::IMAGES[g.image];
                let Some(bytes) = data.range(im.offset, im.w * im.h * 2) else {
                    continue;
                };
                let left = x + (cursor + g.x) * fitted_width / full_width;
                let top = baseline + (g.y - 17) * fitted_width / full_width;
                let w = (im.w as i32 * fitted_width / full_width).max(1);
                let h = (im.h as i32 * fitted_width / full_width).max(1);
                for dy in 0..h {
                    for dx in 0..w {
                        let at = ((dy as usize * im.h / h as usize) * im.w
                            + dx as usize * im.w / w as usize)
                            * 2;
                        let ink = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
                        let px = left + dx;
                        let py = top + dy;
                        if ink != 0xf81f && px >= x && px < x + width && py >= y && py < y + height
                        {
                            self.pixel(px, py, rgb(250, 250, 250));
                        }
                    }
                }
                cursor += g.advance;
            }
        }
    }
    fn counter_value(&mut self, text: &str, center: (i32, i32), opacity: u8) {
        let mut x = center.0 - text_width(text, assets::COUNTER_VALUE) / 2;
        let (cx, cy, cw, ch) = DEAD_COUNTER_RECT;
        for c in text.bytes() {
            if let Some(glyph) = assets::COUNTER_VALUE.iter().find(|g| g.c == c) {
                let im = assets::IMAGES[glyph.image];
                self.sprite_clipped_alpha(
                    glyph.image,
                    x,
                    center.1 - im.h as i32 / 2,
                    im.w,
                    im.h,
                    (cx, cy, cw, ch),
                    opacity,
                );
                x += glyph.advance;
            }
        }
    }
    /// Original Dead Man's Hand counter artwork and source-derived positions.
    /// Restore the cabinet pixels before changing digits; never cover the logo
    /// with a substitute panel or tint the genuine atlas glyphs as plain text.
    pub fn draw_dead_counters(&mut self, g: &game::Game) {
        self.draw_dead_counters_opacity(g, 255, true);
    }
    fn draw_dead_counters_opacity(&mut self, g: &game::Game, opacity: u8, restore: bool) {
        if !matches!(g.mode, Mode::Collect | Mode::Showdown) {
            return;
        }
        let (cx, cy, cw, ch) = DEAD_COUNTER_RECT;
        if restore {
            self.image_clipped(3, 0, 0, W, W, cx, cy, cw, ch);
        }
        for (id, (x, y)) in [
            (assets::DEAD_WILDS_LABEL, assets::DEAD_WILDS_LABEL_AT),
            (
                assets::DEAD_MULTIPLIER_LABEL,
                assets::DEAD_MULTIPLIER_LABEL_AT,
            ),
        ] {
            let im = assets::IMAGES[id];
            self.sprite_clipped_alpha(id, x, y, im.w, im.h, (cx, cy, cw, ch), opacity);
        }
        let mut wilds = Text::new();
        let mut multiplier = Text::new();
        let _ = write!(wilds, "{}", g.collected);
        let _ = write!(multiplier, "{}x", g.multiplier);
        self.counter_value(wilds.str(), assets::DEAD_WILDS_CENTER, opacity);
        self.counter_value(multiplier.str(), assets::DEAD_MULTIPLIER_CENTER, opacity);
    }
    /// Original HTML HUD grouping, moved inward to fit the round panel.
    /// FeatureCounterLabel remains FREE SPINS in the official client, even
    /// when its value comes from collection respins or showdown bullets.
    pub fn draw_hud(&mut self, app: &App) {
        let g = &app.game;
        let primary = rgb(13, 13, 13);
        let panel = rgb(38, 38, 38);
        let text = rgb(250, 250, 250);
        let bet = hud_money(g.bet() as u64);
        // All selectable bets retain their full16px font. The other two
        // amounts share the space left of the source autoplay icon; common values fit
        // at full size, and long values shrink only within their own field.
        let bet_width = text_width(bet.str(), assets::HUD_VALUE).max(41);
        let balance_width = (207 - bet_width) / 2;
        let bet_x = 110 + balance_width + 6;
        let win_x = bet_x + bet_width + 6;
        let win_width = balance_width;
        self.rect(HUD_RECT.0, HUD_RECT.1, HUD_RECT.2, HUD_RECT.3, primary);
        self.rect(109, 400, win_x - 114, 29, panel);
        self.rect(win_x - 2, 400, 330 - (win_x - 2), 29, panel);
        self.text_clipped(
            "BALANCE",
            110,
            399,
            assets::HUD,
            text,
            (110, 399, balance_width, 12),
        );
        self.text_clipped(
            "BET",
            bet_x,
            399,
            assets::HUD,
            text,
            (bet_x, 399, bet_width, 12),
        );
        self.hud_value(hud_money(g.credits).str(), 110, 409, balance_width, 21);
        self.hud_value(bet.str(), bet_x, 409, bet_width, 21);
        let background = match g.mode {
            Mode::Base => 0,
            Mode::Train => 1,
            Mode::Duel => 2,
            _ => 3,
        };
        // Clearing from the real background also removes a dismissed badge.
        self.image_clipped(
            background,
            0,
            0,
            W,
            W,
            FREE_SPINS_RECT.0,
            FREE_SPINS_RECT.1,
            FREE_SPINS_RECT.2,
            FREE_SPINS_RECT.3,
        );
        // WIN is the current base spin; TOTAL WIN accumulates the feature.
        if g.mode == Mode::Base {
            self.text_clipped(
                "WIN",
                win_x,
                399,
                assets::HUD,
                text,
                (win_x, 399, win_width, 12),
            );
            self.hud_value(hud_money(g.last_win).str(), win_x, 409, win_width, 21);
        } else {
            self.text_clipped(
                "TOTAL WIN",
                win_x,
                399,
                assets::HUD,
                text,
                (win_x, 399, win_width, 12),
            );
            self.rect(
                FREE_SPINS_RECT.0,
                FREE_SPINS_RECT.1,
                FREE_SPINS_RECT.2,
                FREE_SPINS_RECT.3,
                primary,
            );
            self.rect(186, 434, 94, 19, panel);
            self.text_clipped(
                "FREE SPINS",
                190,
                438,
                assets::HUD,
                text,
                (190, 438, 49, 12),
            );
            self.hud_value(
                hud_money(if g.phase == Phase::Summary {
                    g.round_win
                } else {
                    g.bonus_win
                })
                .str(),
                win_x,
                409,
                win_width,
                21,
            );
            let mut remaining = Text::new();
            let _ = write!(remaining, "{}", g.remaining);
            self.hud_value(remaining.str(), 246, 433, 30, 20);
        }
        self.draw_autoplay(app);
    }
    /// Genuine icon-font outlines, with the original autoplay/stop state cue.
    /// The physical large-button hold remains the button-only device control.
    pub fn draw_autoplay(&mut self, app: &App) {
        let active = app.auto != 0 || app.auto_finishing_round;
        let mask: &[u8; 24 * 22] = if active {
            include_bytes!("../assets/ui-icons/stop.alpha")
        } else {
            include_bytes!("../assets/ui-icons/autoplay.alpha")
        };
        let (x, y, w, h) = AUTOPLAY_RECT;
        let background = rgb(38, 38, 38);
        self.rect(x, y, w, h, background);
        for row in 0..22 {
            for column in 0..24 {
                let a = u32::from(mask[row * 24 + column]);
                let mix = |base: u32, top: u32| (base * (255 - a) + top * a + 127) / 255;
                let color = ((mix(u32::from(background >> 11), 31) << 11)
                    | (mix(u32::from((background >> 5) & 63), 63) << 5)
                    | mix(u32::from(background & 31), 31)) as u16;
                self.pixel(x + column as i32, y + 3 + row as i32, color);
            }
        }
    }
    /// Preserve the exact round-panel silhouette, clearing only outside pixels.
    pub fn mask_round_panel(&mut self) {
        for (row, &[left, right]) in self.pixels.chunks_exact_mut(W).zip(&ROUND_SPANS) {
            row[..left as usize].fill(0);
            row[right as usize..].fill(0);
        }
    }
    pub fn draw(&mut self, app: &App, now: u32) {
        self.draw_with_effects(app, now, &mut NoReelEffects);
    }
    pub fn draw_with_effects(&mut self, app: &App, now: u32, effects: &mut dyn ReelEffects) {
        self.draw_raw_with_effects(app, now, effects);
        self.finish_scene_transition(app, now, || effects.poll());
    }
    /// Native/recorder composition applies the scene fade after its separate VS
    /// overlay, so body/numeral art cannot jump in front of the scene opacity.
    pub fn draw_raw_with_effects(&mut self, app: &App, now: u32, effects: &mut dyn ReelEffects) {
        if app.screen == Screen::Splash {
            self.pixels.fill(0);
            crate::startup::draw_overview(self.pixels, || effects.poll())
                .expect("embedded original overview");
            if now < app.message_until && !app.message.is_empty() {
                let x = (W as i32 - text_width(app.message, assets::UI)) / 2;
                self.text(app.message, x + 1, 401, assets::UI, rgb(22, 15, 12));
                self.text(app.message, x, 400, assets::UI, IVORY);
            }
            self.mask_round_panel();
            return;
        }
        if matches!(app.screen, Screen::Startup | Screen::Credits) {
            effects.poll();
            self.image(0, 0, 0, W, W);
            effects.poll();
            if app.screen == Screen::Startup {
                self.draw_startup_with_poll(app, || effects.poll());
            } else {
                self.draw_credits_with_poll(app, || effects.poll());
            }
            self.mask_round_panel();
            return;
        }
        let g = &app.game;
        if app.screen == Screen::Game && g.phase == Phase::Summary {
            self.draw_game_raw_with_effects(app, now, effects);
            return;
        }
        let bg = match g.mode {
            Mode::Train => 1,
            Mode::Duel => 2,
            Mode::Collect | Mode::Showdown => 3,
            _ => 0,
        };
        self.image(bg, 0, 0, W, W);
        self.mask_round_panel();
        if app.screen != Screen::Game {
            self.draw_dead_counters(&app.game);
            if app.screen == Screen::Confirm {
                self.draw_buy_confirm_with_poll(app, now, || effects.poll());
            } else {
                self.overlay(app, now);
            }
            return;
        }
        self.draw_game_raw_with_effects(app, now, effects);
    }
    /// Redraw only dynamic game areas. The base-game top cap remains untouched;
    /// phase transitions therefore need no background/logo upload.
    pub fn draw_game(&mut self, app: &App, now: u32) {
        self.draw_game_with_effects(app, now, &mut NoReelEffects);
    }
    pub fn draw_game_with_effects(&mut self, app: &App, now: u32, effects: &mut dyn ReelEffects) {
        self.draw_game_raw_with_effects(app, now, effects);
        self.finish_scene_transition(app, now, || effects.poll());
    }
    pub fn draw_game_raw_with_effects(
        &mut self,
        app: &App,
        now: u32,
        effects: &mut dyn ReelEffects,
    ) {
        let data = self.data;
        if app.screen != Screen::Game {
            return;
        }
        let g = &app.game;
        if g.phase == Phase::Summary {
            if crate::feature_result::preparing(app, now) {
                self.draw_result_reel_fade(app, now, effects);
            } else if matches!(
                app.result_transition,
                crate::feature_result::Transition::Exiting { .. }
            ) {
                crate::result_layers::Layers::for_mode(g.mode).draw(
                    self.pixels,
                    0,
                    (0, 0, W as i32, W as i32),
                    || effects.poll(),
                );
                self.draw_hud(app);
                self.mask_round_panel();
            } else {
                self.draw_feature_result(app, now, false, || effects.poll());
            }
            return;
        }
        if g.mode == Mode::Duel
            && g.phase == Phase::Intro
            && data.duel_intro(self.pixels, &mut || effects.poll())
        {
            self.mask_round_panel();
            return;
        }
        self.draw_reels_layers_with_effects(app, now, 0, None, effects);
        self.draw_hud(app);
        if g.phase == Phase::Intro {
            self.game_panel(178, 126);
            self.game_center(g.mode.title(), 187, assets::UI, GOLD);
            self.game_center(
                if g.mode == Mode::Collect {
                    "COLLECT WILDS & MULTIPLIERS"
                } else if g.mode == Mode::Showdown {
                    "3 SHOWDOWN SPINS"
                } else {
                    "10 FREE SPINS"
                },
                223,
                assets::UI,
                IVORY,
            );
            self.game_center("LEFT BUTTON TO CONTINUE", 271, assets::UI, GREEN);
        }
        if now < app.message_until {
            self.game_panel(217, 34);
            self.game_center(app.message, 223, assets::UI, IVORY)
        }
    }
    /// Fade the complete composed game scene, including external VS overlays.
    /// Browser-side money controls are outside Uc's scene list; preserve their
    /// adapted native HUD rectangles instead of fading the user's balance.
    pub fn finish_scene_transition(&mut self, app: &App, now: u32, mut poll: impl FnMut()) {
        if app.screen != Screen::Game {
            return;
        }
        let opacity = if crate::feature_result::preparing(app, now) {
            2 * crate::feature_result::scene_dim_25k(now.wrapping_sub(app.game.since))
        } else if app.result_transition.active() {
            app.result_transition.opacity_50k(now)
        } else {
            return;
        };
        if opacity < 50_000 {
            let dim = crate::scene_rgb::Dim::new(opacity, 50_000).expect("bounded scene dim");
            for (y, row) in self.pixels.chunks_exact_mut(W).enumerate() {
                if y % 8 == 0 {
                    poll();
                }
                let [left, right] = ROUND_SPANS[y];
                let (left, right) = (usize::from(left), usize::from(right));
                // Fuse the final circular mask with this pass. Clearing exactly
                // the old outside spans also handles any external VS overflow.
                row[..left].fill(0);
                row[right..].fill(0);
                let protected = if (HUD_RECT.1..HUD_RECT.1 + HUD_RECT.3).contains(&(y as i32)) {
                    Some((HUD_RECT.0, HUD_RECT.2))
                } else if app.game.mode != Mode::Base
                    && (FREE_SPINS_RECT.1..FREE_SPINS_RECT.1 + FREE_SPINS_RECT.3)
                        .contains(&(y as i32))
                {
                    Some((FREE_SPINS_RECT.0, FREE_SPINS_RECT.2))
                } else {
                    None
                };
                if let Some((x, width)) = protected {
                    let a = (x as usize).clamp(left, right);
                    let b = ((x + width) as usize).clamp(left, right);
                    dim.apply(&mut row[left..a]);
                    dim.apply(&mut row[b..right]);
                } else {
                    dim.apply(&mut row[left..right]);
                }
            }
        } else {
            self.mask_round_panel();
        }
    }
    fn draw_result_reel_fade(&mut self, app: &App, now: u32, effects: &mut dyn ReelEffects) {
        let alpha = crate::feature_result::reel_alpha(now.wrapping_sub(app.game.since));
        crate::result_layers::Layers::for_mode(app.game.mode).draw(
            self.pixels,
            alpha,
            (0, 0, W as i32, W as i32),
            || effects.poll(),
        );
        self.draw_reel_actors_with_effects(app, now, 0, alpha, effects);
        self.draw_hud(app);
        self.mask_round_panel();
    }
    /// Result scenes prime both canvases fully; subsequent countup frames
    /// restore and transfer only the bounded original number field.
    pub fn draw_feature_result(
        &mut self,
        app: &App,
        now: u32,
        amount_only: bool,
        poll: impl FnMut(),
    ) {
        self.draw_feature_result_update(
            app,
            now,
            if amount_only {
                crate::feature_result::Update::Numbers
            } else {
                crate::feature_result::Update::Full
            },
            poll,
        );
    }
    pub fn draw_feature_result_update(
        &mut self,
        app: &App,
        now: u32,
        update: crate::feature_result::Update,
        mut poll: impl FnMut(),
    ) {
        if crate::feature_result::preparing(app, now) {
            struct PollOnly<'a>(&'a mut dyn FnMut());
            impl ReelEffects for PollOnly<'_> {
                fn poll(&mut self) {
                    (self.0)();
                }
            }
            self.draw_result_reel_fade(app, now, &mut PollOnly(&mut poll));
            self.finish_scene_transition(app, now, &mut poll);
            return;
        }
        let rect = match update {
            crate::feature_result::Update::Numbers => crate::feature_result::AMOUNT_RECT,
            crate::feature_result::Update::Entry => crate::feature_result::ENTRY_RECT,
            crate::feature_result::Update::Full => (0, 0, W as i32, W as i32),
        };
        // The cabinet/reel actors are now fully transparent. Restore actual
        // scenery, never the old precomposed cabinet behind the dialog.
        crate::result_layers::Layers::for_mode(app.game.mode).draw(self.pixels, 0, rect, &mut poll);
        let elapsed = now.wrapping_sub(app.game.since);
        let dim = crate::scene_rgb::Dim::new(crate::feature_result::scene_dim_25k(elapsed), 25_000)
            .expect("bounded result dim");
        for y in rect.1..rect.1 + rect.3 {
            if y % 8 == 0 {
                poll();
            }
            let at = y as usize * W + rect.0 as usize;
            dim.apply(&mut self.pixels[at..at + rect.2 as usize]);
        }
        if update == crate::feature_result::Update::Numbers {
            crate::feature_result::amount(self.pixels, app, now, &mut poll)
        } else {
            crate::feature_result::draw(self.pixels, app, now, &mut poll)
        }
        self.mask_round_panel();
    }
    /// Moving backing symbols remain visible under the separate Train sticky
    /// object. Their own spin stencil is the grid window; a sticky is not a
    /// rectangular hole cut out of that backing layer.
    fn rolling_symbol(&mut self, id: usize, x: i32, y: i32) {
        self.image_clipped(
            id,
            x,
            y,
            SYMBOL_SIDE,
            SYMBOL_SIDE,
            REEL_X,
            REEL_Y,
            REEL_WIDTH,
            REEL_HEIGHT,
        );
    }
    /// Render a continuous virtual strip; never crop moving art at cell edges.
    fn draw_rolling_reels(&mut self, g: &game::Game, now: u32) {
        if g.phase != Phase::Spin {
            return;
        }
        for c in g.stopped as usize..5 {
            let x = REEL_X + c as i32 * REEL_PITCH_X + STATIC_DX;
            // Only visible legacy rolling columns need this sample. Retained
            // backings and stationary phases do not use the legacy trajectory.
            let sample = g.reel_travel(now.wrapping_sub(g.since), c);
            let pixels = (sample.symbols * REEL_PITCH_Y as f32) as i32;
            let first = (-pixels).div_euclid(REEL_PITCH_Y) - 2;
            let end = (REEL_HEIGHT - pixels).div_euclid(REEL_PITCH_Y) + 2;
            for index in first..end {
                let y = REEL_Y + index * REEL_PITCH_Y + pixels + STATIC_DY;
                let symbol = strip_symbol(g, c, index, sample.final_symbols);
                self.rolling_symbol(5 + symbol as usize, x, y);
            }
        }
    }
    pub fn draw_reels(&mut self, app: &App, now: u32) {
        self.draw_reels_occluded(app, now, 0);
    }
    pub fn draw_reels_occluded(&mut self, app: &App, now: u32, occluded: u32) {
        self.draw_reels_layers(app, now, occluded, None);
    }
    pub fn draw_reels_layers(
        &mut self,
        app: &App,
        now: u32,
        occluded: u32,
        uncovered: Option<&crate::underlay::Rows<'_>>,
    ) {
        self.draw_reels_layers_with_effects(app, now, occluded, uncovered, &mut NoReelEffects);
    }
    pub fn draw_reels_layers_with_effects(
        &mut self,
        app: &App,
        now: u32,
        occluded: u32,
        uncovered: Option<&crate::underlay::Rows<'_>>,
        effects: &mut dyn ReelEffects,
    ) {
        let data = self.data;
        let g = &app.game;
        let background = match g.mode {
            Mode::Base => 0,
            Mode::Train => 1,
            Mode::Duel => 2,
            _ => 3,
        };
        if let Some(rows) = uncovered {
            // The VS cache's rows describe only GRID. Restore the four outer
            // bands independently so un-stenciled symbol overflow cannot leave
            // trails, without erasing cached body pixels inside that grid.
            let (x, y, w, h) = REEL_EFFECTS_RECT;
            for (x, y, w, h) in [
                (x, y, w, REEL_Y - y),
                (x, REEL_Y + REEL_HEIGHT, w, y + h - REEL_Y - REEL_HEIGHT),
                (x, REEL_Y, REEL_X - x, REEL_HEIGHT),
                (
                    REEL_X + REEL_WIDTH,
                    REEL_Y,
                    x + w - REEL_X - REEL_WIDTH,
                    REEL_HEIGHT,
                ),
            ] {
                self.image_clipped(background, 0, 0, W, W, x, y, w, h);
            }
            let im = assets::IMAGES[background];
            if let Some(bg) = data.background(background) {
                for y in 0..crate::underlay::ROWS {
                    for (start, end) in rows.spans(y) {
                        let begin =
                            (REEL_Y as usize + y) * W + REEL_X as usize + usize::from(start);
                        let count = usize::from(end - start);
                        if bg
                            .restore_span(
                                REEL_X as usize + usize::from(start),
                                REEL_Y as usize + y,
                                &mut self.pixels[begin..begin + count],
                            )
                            .is_err()
                        {
                            data.background_error();
                            return;
                        }
                    }
                }
            } else if let Some(bytes) = data.range(im.offset, PIXELS * 2) {
                for y in 0..crate::underlay::ROWS {
                    for (start, end) in rows.spans(y) {
                        let begin =
                            (REEL_Y as usize + y) * W + REEL_X as usize + usize::from(start);
                        let count = usize::from(end - start);
                        copy_rgb565_le(
                            &mut self.pixels[begin..begin + count],
                            &bytes[begin * 2..(begin + count) * 2],
                        );
                    }
                }
            }
        } else {
            let (x, y, w, h) = REEL_EFFECTS_RECT;
            self.image_clipped(background, 0, 0, W, W, x, y, w, h);
        }
        self.draw_reel_actors_with_effects(app, now, occluded, 255, effects);
    }
    /// Draw-only actor pass over an already composed scenery/cabinet underlay.
    pub fn draw_reel_actors_with_effects(
        &mut self,
        app: &App,
        now: u32,
        occluded: u32,
        opacity: u8,
        effects: &mut dyn ReelEffects,
    ) {
        let g = &app.game;
        effects.before_symbols(self.pixels, g, opacity);
        let retained_backings = effects.draw_backings(self.pixels, g, opacity);
        let replaced = effects.replaced_symbols();
        let external_wins = effects.handles_wins();
        for r in (0..5).rev() {
            for c in (0..5).rev() {
                let x = REEL_X + c as i32 * REEL_PITCH_X;
                let y = REEL_Y + r as i32 * REEL_PITCH_Y;
                let mask = 1 << (r * 5 + c);
                let sticky = g.mode == Mode::Train && g.sticky & mask != 0;
                let moving = g.phase == Phase::Spin && c >= g.stopped as usize;
                if moving {
                    // Draw after all five row backgrounds, without per-cell
                    // clipping seams through the moving reel.
                } else {
                    let symbol = g.grid[r][c];
                    let won = !external_wins
                        && !sticky
                        && g.phase == Phase::Award
                        && g.result.mask & mask != 0
                        && g.duels.mask() & (1 << c) == 0;
                    // Draw win effects after every cell background. Their
                    // authored canvas extends past the individual cell.
                    if !retained_backings
                        && replaced & mask == 0
                        && (!won || crate::animation::frame_count(symbol).is_none())
                    {
                        if occluded & mask == 0 {
                            self.sprite_clipped_alpha(
                                5 + symbol as usize,
                                x + STATIC_DX,
                                y + STATIC_DY,
                                SYMBOL_SIDE,
                                SYMBOL_SIDE,
                                (0, 0, W as i32, W as i32),
                                opacity,
                            );
                        } else {
                            // Cached VS coverage is GRID-only. The unclipped
                            // part of an edge symbol still needs its backing.
                            let (fx, fy, fw, fh) = REEL_EFFECTS_RECT;
                            for (cx, cy, cw, ch) in [
                                (fx, fy, fw, REEL_Y - fy),
                                (fx, REEL_Y + REEL_HEIGHT, fw, fy + fh - REEL_Y - REEL_HEIGHT),
                                (fx, REEL_Y, REEL_X - fx, REEL_HEIGHT),
                                (
                                    REEL_X + REEL_WIDTH,
                                    REEL_Y,
                                    fx + fw - REEL_X - REEL_WIDTH,
                                    REEL_HEIGHT,
                                ),
                            ] {
                                self.sprite_clipped_alpha(
                                    5 + symbol as usize,
                                    x + STATIC_DX,
                                    y + STATIC_DY,
                                    SYMBOL_SIDE,
                                    SYMBOL_SIDE,
                                    (cx, cy, cw, ch),
                                    opacity,
                                );
                            }
                        }
                    }
                }
                if !external_wins
                    && !sticky
                    && g.phase == Phase::Award
                    && g.result.mask & mask != 0
                    && g.duels.mask() & (1 << c) == 0
                    && now / 250 % 2 == 0
                {
                    self.border(x + 1, y + 1, REEL_PITCH_X - 2, REEL_PITCH_Y - 2, GOLD)
                }
            }
        }
        if !retained_backings {
            self.draw_rolling_reels(g, now);
        }
        if !external_wins && g.phase == Phase::Award {
            for r in (0..5).rev() {
                for c in (0..5).rev() {
                    if g.result.mask & (1 << (r * 5 + c)) != 0
                        && g.duels.mask() & (1 << c) == 0
                        && !(g.mode == Mode::Train && g.sticky & (1 << (r * 5 + c)) != 0)
                        && replaced & (1 << (r * 5 + c)) == 0
                    {
                        crate::animation::draw_frame_clipped(
                            self.pixels,
                            g.grid[r][c],
                            REEL_X + c as i32 * REEL_PITCH_X + WIN_DX,
                            REEL_Y + r as i32 * REEL_PITCH_Y + WIN_DY,
                            now.wrapping_sub(g.since),
                            REEL_EFFECTS_RECT,
                        );
                    }
                }
            }
        }
        if !external_wins && g.phase == Phase::Award && g.result.count > 0 {
            let l = &g.result.lines[(now.wrapping_sub(g.since) / 500) as usize % g.result.count];
            let line = game::LINES[l.line as usize];
            for c in 1..l.len as usize {
                self.line(
                    REEL_X + SYMBOL_SIDE as i32 / 2 + STATIC_DX + (c as i32 - 1) * REEL_PITCH_X,
                    REEL_Y + 27 + line[c - 1] as i32 * REEL_PITCH_Y,
                    REEL_X + SYMBOL_SIDE as i32 / 2 + STATIC_DX + c as i32 * REEL_PITCH_X,
                    REEL_Y + 27 + line[c] as i32 * REEL_PITCH_Y,
                    GOLD,
                )
            }
        }

        effects.after_symbols(self.pixels, g, opacity);
        if g.mode == Mode::Train && !effects.handles_sticky_foreground() {
            // Art-only fallback for previews/absent optional animation packs.
            // It is a separate foreground, not a hole in the rolling backing.
            for cell in (0..25).rev() {
                if g.sticky & (1 << cell) != 0 {
                    self.sprite_clipped_alpha(
                        5 + game::WILD as usize,
                        REEL_X + (cell % 5) as i32 * REEL_PITCH_X + STATIC_DX,
                        REEL_Y + (cell / 5) as i32 * REEL_PITCH_Y + STATIC_DY,
                        SYMBOL_SIDE,
                        SYMBOL_SIDE,
                        (0, 0, W as i32, W as i32),
                        opacity,
                    );
                }
            }
        }
        // Expanded effect bounds touch the physical circle near the lower
        // corners. Clear only the short outside spans, not the whole canvas.
        let (fx, fy, fw, fh) = REEL_EFFECTS_RECT;
        for y in fy..fy + fh {
            let [left, right] = ROUND_SPANS[y as usize];
            let start = y as usize * W;
            self.pixels[start + fx as usize..start + i32::from(left).clamp(fx, fx + fw) as usize]
                .fill(0);
            self.pixels
                [start + i32::from(right).clamp(fx, fx + fw) as usize..start + (fx + fw) as usize]
                .fill(0);
        }

        self.draw_dead_counters_opacity(g, opacity, g.phase != Phase::Summary);
        if g.max_win && g.phase == Phase::Award && g.mode == Mode::Base {
            self.game_panel(200, 82);
            self.game_center("MAX WIN 12500x", 209, assets::SANCREEK, GOLD);
            self.game_center(money(g.round_win).str(), 244, assets::SANCREEK, IVORY);
        }
    }
    /// The user's current reference uses white cards and flat green buttons,
    /// overriding the cached UI stylesheet's default mint/green gradients.
    /// One focused card preserves readable original artwork on the
    /// round display; physical-button focus is an explicit local adaptation.
    pub fn draw_buy_confirm(&mut self, app: &App, now: u32) {
        self.draw_buy_confirm_with_poll(app, now, || {});
    }
    pub fn draw_buy_confirm_with_poll(&mut self, app: &App, now: u32, mut poll: impl FnMut()) {
        let data = self.data;
        let ink = rgb(0, 0, 0);
        let muted = rgb(73, 80, 87);
        // Source5px corner radius; pure white matches the supplied screenshot.
        for row in 0..324 {
            let inset = match row.min(323 - row) {
                0 => 3,
                1 => 1,
                _ => 0,
            };
            self.rect(97 + inset, 76 + row, 272 - 2 * inset, 1, rgb(255, 255, 255));
        }
        self.center("BET", 86, assets::HUD, muted);
        self.center(
            hud_money(app.game.bet() as u64).str(),
            102,
            assets::HUD_VALUE,
            ink,
        );
        for (x, label, action, enabled) in [
            (116, "-", BuyAction::DecreaseBet, app.game.bet_index > 0),
            (
                314,
                "+",
                BuyAction::IncreaseBet,
                app.game.bet_index + 1 < game::BETS.len(),
            ),
        ] {
            let focused = !app.buy_armed && app.buy_action == action;
            self.rect(x, 88, 36, 32, if focused { IVORY } else { rgb(66, 66, 66) });
            // Button-only focus must remain obvious on the small display;
            // a gray hover shade alone is not a visible selection cue.
            if focused {
                self.border(x, 88, 36, 32, ink);
                self.border(x + 1, 89, 34, 30, ink);
            }
            self.text(
                label,
                x + (36 - text_width(label, assets::HUD_VALUE)) / 2,
                96,
                assets::HUD_VALUE,
                if enabled && app.buy_ready() && focused {
                    ink
                } else if enabled && app.buy_ready() {
                    rgb(255, 255, 255)
                } else if focused {
                    muted
                } else {
                    rgb(173, 181, 189)
                },
            );
        }
        match app.confirm {
            Mode::Train => {
                self.center("THE GREAT TRAIN", 130, assets::HUD_VALUE, ink);
                self.center("ROBBERY", 148, assets::HUD_VALUE, ink);
            }
            _ => self.center(app.confirm.title(), 139, assets::HUD_VALUE, ink),
        }
        if let Some((width, _)) = crate::feature_art::buy_icon_size(app.confirm) {
            data.buy_icon(
                self.pixels,
                app.confirm,
                (W - width) as i32 / 2,
                171,
                &mut poll,
            );
        }
        let volatility = match app.confirm {
            Mode::Train => "VOLATILITY: MEDIUM",
            Mode::Duel => "VOLATILITY: VERY HIGH",
            Mode::Collect => "VOLATILITY: HIGH",
            _ => "",
        };
        self.center(volatility, 287, assets::HUD, muted);
        self.center(
            if app.buy_armed {
                "CONFIRM PURCHASE"
            } else {
                "BUY BONUS"
            },
            306,
            assets::HUD,
            ink,
        );
        self.center(
            hud_money(app.buy_price()).str(),
            322,
            assets::HUD_VALUE,
            ink,
        );
        // Retain the reference's flat green fill and white label. The dark
        // focus outline is the requested physical-button readability adaptation.
        let button_color = if app.buy_armed || app.buy_action == BuyAction::Buy {
            rgb(67, 160, 71)
        } else {
            rgb(76, 175, 80)
        };
        for row in 0..43 {
            let inset = match 42 - row {
                0 => 3,
                1 => 1,
                _ => 0,
            };
            self.rect(97 + inset, 357 + row, 272 - 2 * inset, 1, button_color);
        }
        if app.buy_armed || app.buy_action == BuyAction::Buy {
            self.border(99, 359, 268, 39, ink);
            self.border(100, 360, 266, 37, ink);
        }
        self.center(
            if !app.buy_ready() {
                "UNAVAILABLE"
            } else if !app.buy_affordable() {
                "LOW BALANCE"
            } else if app.buy_armed {
                "CONFIRM"
            } else {
                "BUY"
            },
            370,
            assets::HUD_VALUE,
            rgb(255, 255, 255),
        );
        if now.wrapping_sub(app.message_until) > u32::MAX / 2 && !app.message.is_empty() {
            self.center(app.message, 408, assets::HUD, rgb(248, 249, 250));
        } else {
            self.center(
                if app.buy_armed {
                    "LEFT: CONFIRM   RIGHT: CANCEL"
                } else {
                    match app.buy_action {
                        BuyAction::DecreaseBet if app.game.bet_index == 0 => {
                            "MIN BET   RIGHT: NEXT"
                        }
                        BuyAction::IncreaseBet if app.game.bet_index + 1 == game::BETS.len() => {
                            "MAX BET   RIGHT: NEXT"
                        }
                        BuyAction::DecreaseBet => "LEFT: LOWER BET   RIGHT: NEXT",
                        BuyAction::IncreaseBet => "LEFT: RAISE BET   RIGHT: NEXT",
                        BuyAction::Buy => "LEFT: SELECT BUY   RIGHT: NEXT",
                    }
                },
                408,
                assets::HUD,
                rgb(248, 249, 250),
            );
        }
        self.center("HOLD RIGHT: BACK", 428, assets::UI, rgb(248, 249, 250));
    }
    fn credit_card(&mut self, y: i32, height: i32) {
        for row in 0..height {
            let inset = match row.min(height - 1 - row) {
                0 => 3,
                1 => 1,
                _ => 0,
            };
            self.rect(80 + inset, y + row, 306 - 2 * inset, 1, rgb(255, 255, 255));
        }
    }
    fn credit_button(&mut self, label: &str, y: i32, focused: bool, primary: bool) {
        let fill = if focused {
            rgb(67, 160, 71)
        } else if primary {
            rgb(248, 249, 250)
        } else {
            rgb(233, 236, 239)
        };
        self.rect(102, y, 262, 35, fill);
        if focused {
            self.border(102, y, 262, 35, rgb(0, 0, 0));
        } else {
            self.border(
                102,
                y,
                262,
                35,
                if primary {
                    rgb(76, 175, 80)
                } else {
                    rgb(173, 181, 189)
                },
            );
        }
        self.center(
            label,
            y + 10,
            assets::HUD_VALUE,
            if focused {
                rgb(255, 255, 255)
            } else {
                rgb(0, 0, 0)
            },
        );
    }
    pub fn draw_startup_with_poll(&mut self, app: &App, poll: impl FnMut()) {
        // One editor geometry from boot onward: the first input edits the
        // highlighted digit rather than replacing a preview with a larger card.
        self.draw_credits_with_poll(app, poll);
    }
    fn credit_amount(&mut self, amount: &str, y: i32, focus: Option<u8>, first_digit: u8) {
        let data = self.data;
        // The 32px volume face contains only digits/%; the existing native 16px
        // bold money face also has currency punctuation. Scale that complete
        // source face 2x rather than silently dropping $, comma or decimal point.
        let font = assets::HUD_VALUE;
        let mut x = (W as i32 - text_width(amount, font) * 2) / 2;
        let mut digit = first_digit;
        for c in amount.bytes() {
            let Some(g) = font.iter().find(|g| g.c == c) else {
                continue;
            };
            let advance = g.advance * 2;
            if c.is_ascii_digit() {
                if focus == Some(digit) {
                    self.rect(x - 2, y - 2, advance + 4, 36, rgb(226, 244, 229));
                    self.rect(x, y + 37, advance, 2, rgb(67, 160, 71));
                }
                digit += 1;
            }
            let im = assets::IMAGES[g.image];
            let Some(bytes) = data.range(im.offset, im.w * im.h * 2) else {
                continue;
            };
            for row in 0..im.h {
                for column in 0..im.w {
                    let at = (row * im.w + column) * 2;
                    if u16::from_le_bytes([bytes[at], bytes[at + 1]]) != 0xf81f {
                        self.rect(
                            x + (g.x + column as i32) * 2,
                            y + (g.y + row as i32) * 2,
                            2,
                            2,
                            rgb(0, 0, 0),
                        );
                    }
                }
            }
            x += advance;
        }
    }
    pub fn draw_credits_with_poll(&mut self, app: &App, mut poll: impl FnMut()) {
        let ink = rgb(0, 0, 0);
        let muted = rgb(73, 80, 87);
        self.credit_card(118, 284);
        self.center("INSERT CREDITS", 131, assets::HUD_VALUE, ink);
        self.center("BALANCE", 155, assets::HUD, muted);
        self.center(
            credit_balance(app.game.credits).str(),
            170,
            assets::HUD_VALUE,
            ink,
        );
        self.rect(104, 191, 258, 1, rgb(222, 226, 230));
        self.center("AMOUNT", 199, assets::HUD, muted);
        poll();
        let mut buffer = [0; 16];
        let amount = app.credit_editor.display_amount_ascii(&mut buffer);
        self.credit_amount(
            amount,
            217,
            Some(app.credit_editor.focus()),
            app.credit_editor.display_first_digit(),
        );
        let mut words_buffer = [0; 128];
        let words = app.credit_editor.amount_words(&mut words_buffer);
        let (mut start, mut line) = (0, 0);
        while start < words.len() && line < 3 {
            let mut end = words.len();
            while text_width(&words[start..end], assets::HUD) > 278 {
                let Some(space) = words[start..end].rfind(' ') else {
                    break;
                };
                end = start + space;
            }
            self.center(&words[start..end], 266 + line * 13, assets::HUD, muted);
            start = (end + 1).min(words.len());
            line += 1;
            poll();
        }
        let notice = match app.credit_editor.notice() {
            crate::credits::Notice::AboveZero => "ENTER AN AMOUNT ABOVE ZERO",
            crate::credits::Notice::AdditionUnavailable if app.funding_ready() => {
                "BALANCE LIMIT REACHED"
            }
            crate::credits::Notice::AdditionUnavailable => "FINISH CURRENT PLAY",
            crate::credits::Notice::None => match app.credit_editor.focus() {
                crate::credits::INSERT => "LEFT: INSERT CREDITS",
                crate::credits::CANCEL => "LEFT: CANCEL",
                _ => "",
            },
        };
        self.center(notice, 306, assets::HUD, ink);
        self.credit_button(
            "INSERT",
            323,
            app.credit_editor.focus() == crate::credits::INSERT,
            true,
        );
        self.credit_button(
            "CANCEL",
            363,
            app.credit_editor.focus() == crate::credits::CANCEL,
            false,
        );
        poll();
        self.center(
            if app.credit_editor.focus() < crate::credits::DIGITS {
                "LEFT: +1   RIGHT: NEXT"
            } else {
                "LEFT: SELECT   RIGHT: NEXT"
            },
            415,
            assets::HUD,
            rgb(255, 255, 255),
        );
        self.center(
            "HOLD LEFT: PREVIOUS DIGIT",
            431,
            assets::HUD,
            rgb(255, 255, 255),
        );
        self.center(
            if app.screen == Screen::Startup {
                "HOLD RIGHT: SETTINGS"
            } else {
                "HOLD RIGHT: CANCEL"
            },
            447,
            assets::HUD,
            rgb(255, 255, 255),
        );
    }
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    #[inline(never)]
    fn overlay(&mut self, app: &App, now: u32) {
        if app.screen == Screen::Confirm {
            self.draw_buy_confirm(app, now);
            return;
        }
        self.panel(112, 272);
        match app.screen {
            Screen::MainMenu => {
                self.center("SALOON MENU", 120, assets::SANCREEK, GOLD);
                let version = concat!("v", env!("CARGO_PKG_VERSION"));
                self.text(
                    version,
                    394 - text_width(version, assets::HUD),
                    118,
                    assets::HUD,
                    rgb(173, 181, 189),
                );
                for (i, label) in MAIN_MENU.iter().enumerate() {
                    let y = 167 + i as i32 * 43;
                    let selected = app.selected == i;
                    if selected {
                        self.rect(72, y - 8, 322, 36, IVORY);
                        self.border(72, y - 8, 322, 36, GOLD);
                    }
                    self.center(
                        label,
                        y,
                        assets::HUD_VALUE,
                        if selected { rgb(20, 18, 14) } else { IVORY },
                    );
                }
                self.center("RIGHT: NEXT   LEFT: SELECT", 355, assets::UI, GOLD);
            }
            Screen::Menu => {
                self.center("SETTINGS", 120, assets::SANCREEK, GOLD);
                let version = concat!("v", env!("CARGO_PKG_VERSION"));
                self.text(
                    version,
                    394 - text_width(version, assets::HUD),
                    118,
                    assets::HUD,
                    rgb(173, 181, 189),
                );
                let selected_at = SETTINGS_ITEMS
                    .iter()
                    .position(|&i| i == app.selected)
                    .unwrap_or(0);
                let start = (selected_at / 7) * 7;
                for (at, &i) in SETTINGS_ITEMS.iter().enumerate().skip(start).take(7) {
                    let y = 156 + (at - start) as i32 * 26;
                    if i == app.selected {
                        self.rect(72, y - 1, 322, 25, IVORY);
                        self.border(72, y - 1, 322, 25, GOLD);
                    }
                    self.text(
                        MENU[i],
                        83,
                        y,
                        assets::UI,
                        if i == app.selected {
                            rgb(20, 18, 14)
                        } else {
                            IVORY
                        },
                    );
                    let mut val = Text::new();
                    let _ = match i {
                        1 => write!(val, "{}", money(app.game.bet() as u64).str()),
                        5 => {
                            let count = crate::app::AUTO_CHOICES[app.auto_choice];
                            if count == crate::app::AUTO_INFINITE {
                                write!(val, "INFINITE")
                            } else {
                                write!(val, "{}", count)
                            }
                        }
                        6 => {
                            if app.loss_choice == 0 {
                                write!(val, "OFF")
                            } else {
                                write!(val, "{}x", [0, 50, 100, 250, 500][app.loss_choice])
                            }
                        }
                        7 => {
                            if app.win_choice == 0 {
                                write!(val, "OFF")
                            } else {
                                write!(val, "{}x", [0, 10, 50, 100, 500][app.win_choice])
                            }
                        }
                        8 => write!(val, "{}", if app.game.turbo { "ON" } else { "OFF" }),
                        9 => write!(val, "{}", if app.sound { "ON" } else { "OFF" }),
                        10 => write!(val, "{}", if app.music { "ON" } else { "OFF" }),
                        11 => write!(val, "{}%", app.volume),
                        12 => write!(val, "{}", app.brightness),
                        _ => Ok(()),
                    };
                    self.text(
                        val.str(),
                        328,
                        y,
                        assets::UI,
                        if i == app.selected {
                            rgb(20, 18, 14)
                        } else {
                            GREEN
                        },
                    );
                }
                self.center("RIGHT: NEXT   LEFT: SELECT", 355, assets::UI, GOLD);
            }
            Screen::Volume => {
                let text = rgb(250, 250, 250);
                self.rect(63, 112, 340, 272, rgb(13, 13, 13));
                self.rect(84, 168, 298, 80, rgb(38, 38, 38));
                self.center("VOLUME", 130, assets::UI, text);
                let mut value = Text::new();
                let _ = write!(value, "{}%", app.volume);
                self.center(value.str(), 185, assets::SETTING_VALUE, text);
                self.center("LARGE: LOUDER", 271, assets::UI, text);
                self.center("SMALL: QUIETER", 298, assets::UI, text);
                self.center("HOLD RIGHT: BACK", 348, assets::UI, rgb(173, 181, 189));
            }
            Screen::Confirm => unreachable!(),
            Screen::History => {
                self.center("RECENT ROUND WINS", 126, assets::UI, GOLD);
                for n in 0..app.game.history_at.min(8) {
                    let i = (app.game.history_at - 1 - n) % 12;
                    let mut t = Text::new();
                    let _ = write!(
                        t,
                        "{}    {}",
                        app.game.history_at - n,
                        money(app.game.history[i]).str()
                    );
                    self.center(t.str(), 160 + n as i32 * 23, assets::UI, IVORY);
                }
            }
            Screen::Info => {
                let (title, lines) = match app.info_page {
                    0 => (
                        "PAYTABLE",
                        [
                            "3 / 4 / 5 MATCHES (TOTAL BET)",
                            "10,J,Q,K,A: 0.1 / 0.5 / 1x",
                            "SKULL,BANDIT: 0.5 / 2.5 / 5x",
                            "BAG,BOTTLE: 1 / 5 / 10x",
                            "CYLINDER: 2 / 10 / 20x",
                            "5 WILDS: 20x",
                            "15 LINES - LEFT TO RIGHT",
                        ],
                    ),
                    1 => (
                        "DUELREELS",
                        [
                            "VS EXPANDS IF IT CREATES A WIN",
                            "THE WHOLE REEL BECOMES WILD",
                            "THE WINNING OUTLAW ADDS A",
                            "2x TO 100x REEL MULTIPLIER",
                            "MULTIPLE REEL VALUES ADD",
                            "BEFORE MULTIPLYING THE LINE",
                            "DUEL AT DAWN: 10 FREE SPINS",
                        ],
                    ),
                    2 => (
                        "BONUS FEATURES",
                        [
                            "3 MATCHING SCATTERS TRIGGER",
                            "TRAIN: 10 FREE SPINS",
                            "ALL LANDED WILDS STAY STICKY",
                            "DEAD: COLLECT WITH 3 RESPINS",
                            "EACH PICKUP RESETS TO 3",
                            "THEN 3 SHOWDOWN SPINS USE",
                            "THE COLLECTED WILDS & MULTS",
                        ],
                    ),
                    3 => (
                        "CONTROLS",
                        [
                            "LEFT TAP: SPIN / CONTINUE",
                            "LEFT HOLD: AUTOPLAY / STOP",
                            "RIGHT TAP / HOLD: MENU",
                            "VOLUME: LEFT - / RIGHT +",
                            "BOTH HOLD 2 SEC: RESTART",
                            "MENU RIGHT: NEXT / HOLD BACK",
                            "MENU LEFT: SELECT / CHANGE",
                        ],
                    ),
                    _ => (
                        "SIMULATOR",
                        [
                            "OFFLINE RUST RECREATION",
                            "ORIGINAL REFERENCE ART & AUDIO",
                            "ROUND WIN LIMIT: 12500x",
                            "INCLUDES ALL 3 BONUS MODES",
                            "PROPRIETARY OUTCOME WEIGHTS",
                            "ARE UNKNOWN; RTP IS NOT",
                            "CALIBRATED TO THE ORIGINAL",
                        ],
                    ),
                };
                self.center(title, 125, assets::SANCREEK, GOLD);
                for (i, t) in lines.iter().enumerate() {
                    self.center(t, 177 + i as i32 * 24, assets::UI, IVORY);
                }
                self.center("RIGHT: NEXT   LEFT: CLOSE", 355, assets::UI, GREEN);
            }
            _ => {}
        }
        if app.screen != Screen::Volume {
            self.center("HOLD RIGHT TO RETURN", 400, assets::UI, IVORY);
        }
        if now < app.message_until {
            self.panel(219, 32);
            self.center(app.message, 223, assets::UI, GOLD)
        }
    }
}

// Retain the original nongeneric associated API for host callers.
impl Canvas<'_> {
    pub fn text_width(s: &str, font: &[Glyph]) -> i32 {
        text_width(s, font)
    }
}
fn text_width(s: &str, font: &[Glyph]) -> i32 {
    s.bytes()
        .map(|c| font.iter().find(|g| g.c == c).map_or(6, |g| g.advance))
        .sum()
}

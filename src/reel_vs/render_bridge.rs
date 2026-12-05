//! Draw-only integration with Canvas's optional retained backing pass.
//! Existing ordinary win/sticky/VS presentation owners remain separate.
use super::{
    native::Session,
    objects::{Handle, Retained, depth},
};
use crate::{
    asset_view::RenderAssets,
    game::{self, Game, Mode, Phase},
    render::{
        Canvas, PIXELS, REEL_HEIGHT, REEL_PITCH_X, REEL_PITCH_Y, REEL_WIDTH, REEL_X, REEL_Y,
        ReelEffects, STATIC_DX, STATIC_DY, SYMBOL_SIDE,
    },
};
/// Caller-owned scratch: backing pass emits <=35, registry scope must cover N.
/// Full actor/child meshes need their independent source compositor later.
pub struct Frame<'a, D, const N: usize, const E: usize> {
    pub session: &'a Session<N, E>,
    pub model: &'a Retained<N, 17>,
    pub data: D,
    pub sprites: Option<&'a [u8]>,
    pub inner: &'a mut dyn ReelEffects,
    pub camera: depth::Camera,
    pub parent: depth::Parent,
    pub draws: &'a mut [depth::Draw; 35],
    pub scope: &'a mut [Handle; N],
}
impl<D: RenderAssets + Copy, const N: usize, const E: usize> ReelEffects for Frame<'_, D, N, E> {
    fn poll(&mut self) {
        self.inner.poll()
    }
    fn replaced_symbols(&self) -> u32 {
        self.inner.replaced_symbols()
    }
    fn handles_wins(&self) -> bool {
        self.inner.handles_wins()
    }
    fn handles_sticky_foreground(&self) -> bool {
        self.inner.handles_sticky_foreground()
    }
    fn before_symbols(&mut self, p: &mut [u16; PIXELS], g: &Game, opacity: u8) {
        self.inner.before_symbols(p, g, opacity)
    }
    fn after_symbols(&mut self, p: &mut [u16; PIXELS], g: &Game, opacity: u8) {
        self.inner.after_symbols(p, g, opacity)
    }
    fn draw_backings(&mut self, pixels: &mut [u16; PIXELS], g: &Game, opacity: u8) -> bool {
        if !self.session.draw_coherent(g) {
            return false;
        }
        let Ok(n) = self
            .model
            .draw_order(self.camera, self.parent, self.draws, self.scope)
        else {
            return false;
        };
        // Validate EVERY holder before touching framebuffer. Failure returns to the
        // complete existing renderer, never a half-written retained backing pass.
        for d in &self.draws[..n] {
            let Ok(s) = self.model.state(d.object) else {
                return false;
            };
            if s.kind >= 17 || !s.pose.x.is_finite() || !s.pose.y.is_finite() {
                return false;
            }
        }
        let replaced = self.inner.replaced_symbols();
        let external = self.inner.handles_wins();
        let cells = self.model.freeze_visible();
        let mut c = Canvas {
            pixels,
            data: self.data,
            sprites: self.sprites,
        };
        for d in &self.draws[..n] {
            if !self.model.grid().cells().contains(&Some(d.object)) {
                continue;
            } // separate foreground belongs to inner owner
            let s = self.model.state(d.object).unwrap();
            if let Some(cell) = cells.cells.iter().position(|h| *h == Some(d.object)) {
                let mask = 1 << cell;
                let sticky = g.mode == Mode::Train && g.sticky & mask != 0;
                let won = !external
                    && !sticky
                    && g.phase == Phase::Award
                    && g.result.mask & mask != 0
                    && g.duels.mask() & (1 << (cell % 5)) == 0;
                if replaced & mask != 0 || (won && crate::animation::frame_count(s.kind).is_some())
                {
                    continue;
                }
            }
            // Local source centers use (.55,.5) world cells. The canonical native view
            // uses61×55 pixels at(81,111); its whole-reel offset is already in REEL_X/Y.
            let x = (REEL_X + STATIC_DX) as f64 + (s.pose.x / 0.55 + 2.) * REEL_PITCH_X as f64;
            let y = (REEL_Y + STATIC_DY) as f64 + (2. - s.pose.y / 0.5) * REEL_PITCH_Y as f64;
            if s.stenciled == Some(true) {
                c.sprite_clipped_alpha(
                    5 + s.kind as usize,
                    x as i32,
                    y as i32,
                    SYMBOL_SIDE,
                    SYMBOL_SIDE,
                    (REEL_X, REEL_Y, REEL_WIDTH, REEL_HEIGHT),
                    opacity,
                )
            } else {
                c.sprite_clipped_alpha(
                    5 + s.kind as usize,
                    x as i32,
                    y as i32,
                    SYMBOL_SIDE,
                    SYMBOL_SIDE,
                    (0, 0, crate::render::W as i32, crate::render::W as i32),
                    opacity,
                )
            }
            self.inner.poll();
        }
        true
    }
}
// Keep slot constants tied to production rather than hardcoded artwork IDs.
const _: u8 = game::BLANK;

/// Use one coherent owner snapshot for body and backing passes. Whole fallback
/// remains the previous renderer; known detached children alone returnNone.
pub struct Bodies<'a, const N: usize, const E: usize> {
    pub session: &'a Session<N, E>,
    pub model: &'a Retained<N, 17>,
    pub game: &'a Game,
}
impl<const N: usize, const E: usize> crate::vs_renderer::Placements for Bodies<'_, N, E> {
    fn placement(&mut self, outgoing: bool, index: usize) -> Option<crate::vs_renderer::Placement> {
        use crate::vs_renderer::Placement;
        if !self.session.draw_coherent(self.game) {
            return Some(Placement { dx: 0, dy: 0 });
        }
        let p = self.session.placement(self.model, outgoing, index)?;
        if !p.attached {
            return None;
        }
        let bx = REEL_X + i32::from(p.action.column) * REEL_PITCH_X;
        let by = REEL_Y;
        // Same positive-framebuffer truncation convention as this port's backing
        // projection. Fixed baked bodies cannot prove original subpixel GPU sampling.
        let dx = (bx as f64 + p.dx_world * REEL_PITCH_X as f64 / 0.55) as i32 - bx;
        let dy = (by as f64 - p.dy_world * REEL_PITCH_Y as f64 / 0.5) as i32 - by;
        Some(Placement { dx, dy })
    }
}

//! A draw-only view. Engine updates, mask events and native resume are owned by
//! App; neither of the exchange buffers can advance an animation clock here.
use crate::win_assets::{DeviceEffects, StickyStage};
use wanted_round::{
    app::App,
    game::{self, Mode},
    render::{self, Canvas, PIXELS, ReelEffects},
    sticky_presentation::StickyClocks,
};

pub struct Frame<'s, 'a, 'f> {
    pub assets: Option<&'s mut DeviceEffects<'a, 'f>>,
    pub clocks: &'s StickyClocks,
    pub data: &'s [u8],
    pub sprites: Option<&'s [u8]>,
    visible: bool,
}
impl<'s, 'a, 'f> Frame<'s, 'a, 'f> {
    pub fn new(
        assets: Option<&'s mut DeviceEffects<'a, 'f>>,
        app: &'s App,
        data: &'s [u8],
        sprites: Option<&'s [u8]>,
    ) -> Self {
        Self {
            assets,
            clocks: &app.sticky_clocks,
            data,
            sprites,
            visible: app.game.mode == Mode::Train,
        }
    }
}
impl ReelEffects for Frame<'_, '_, '_> {
    fn replaced_symbols(&self) -> u32 {
        if self.visible && self.assets.is_some() {
            self.clocks.draw_mask()
        } else {
            0
        }
    }
    fn after_symbols(&mut self, pixels: &mut [u16; PIXELS], _game: &game::Game) {
        if !self.visible {
            return;
        }
        let Some(assets) = self.assets.as_deref_mut() else {
            return;
        };
        // This bounded temporary is internal SRAM on main's configured128KiB minimum
        // stack. Copy an encountered frame run once, keeping repeated texture
        // reads out of the shared PSRAM/DMA path. No persistent arena grows.
        let mut words = [0u32; wanted_round::sticky_cache::MAX_WORDS];
        let mut staged = StickyStage::new(&mut words).unwrap();
        // Native row-major encounter order preserves source insertion order.
        // Do not regroup by frame to reduce reads: adjacent alpha glows overlap.
        for draw in self.clocks.draws() {
            if !assets.draw_sticky_staged(
                draw.frame as usize,
                draw.column,
                draw.row,
                255,
                pixels,
                &mut staged,
            ) {
                // A checked optional pack failure keeps the original static
                // WILD visible; no synthetic frame or flash is substituted.
                Canvas {
                    pixels,
                    data: self.data,
                    sprites: self.sprites,
                }
                .image_clipped(
                    5 + game::WILD as usize,
                    render::REEL_X
                        + i32::from(draw.column) * render::REEL_PITCH_X
                        + render::STATIC_DX,
                    render::REEL_Y + i32::from(draw.row) * render::REEL_PITCH_Y + render::STATIC_DY,
                    render::SYMBOL_SIDE,
                    render::SYMBOL_SIDE,
                    render::REEL_X,
                    render::REEL_Y,
                    render::REEL_WIDTH,
                    render::REEL_HEIGHT,
                );
            }
        }
    }
}

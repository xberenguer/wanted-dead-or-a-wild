//! A draw-only view. Engine updates, mask events and native resume are owned by
//! App; neither of the exchange buffers can advance an animation clock here.
use crate::win_assets::{DeviceEffects, StickyStage};
use wanted_round::{
    app::App,
    game::{self, Mode},
    render::{self, Canvas, PIXELS, ReelEffects},
    sticky_presentation::StickyClocks,
};

pub struct Frame<'s, 'a, 'f, D = &'s [u8]> {
    pub assets: Option<&'s mut DeviceEffects<'a, 'f>>,
    pub clocks: &'s StickyClocks,
    pub data: D,
    pub sprites: Option<&'s [u8]>,
    visible: bool,
    poll: Option<&'s mut dyn FnMut()>,
}
impl<'s, 'a, 'f, D: wanted_round::asset_view::RenderAssets + Copy> Frame<'s, 'a, 'f, D> {
    pub fn new(
        assets: Option<&'s mut DeviceEffects<'a, 'f>>,
        app: &'s App,
        data: D,
        sprites: Option<&'s [u8]>,
    ) -> Self {
        Self {
            assets,
            clocks: &app.sticky_clocks,
            data,
            sprites,
            visible: app.game.mode == Mode::Train,
            poll: None,
        }
    }
    /// Keep streaming audio serviced between bounded cell draws. This callback
    /// cannot advance the presentation clocks or change the retained draw order.
    pub fn with_poll(mut self, poll: &'s mut dyn FnMut()) -> Self {
        self.poll = Some(poll);
        self
    }
}
impl<'s, D: wanted_round::asset_view::RenderAssets + Copy> ReelEffects for Frame<'s, '_, '_, D> {
    fn poll(&mut self) {
        if let Some(poll) = self.poll.as_deref_mut() {
            poll();
        }
    }
    fn handles_sticky_foreground(&self) -> bool {
        true
    }
    fn after_symbols(&mut self, pixels: &mut [u16; PIXELS], _game: &game::Game) {
        if !self.visible {
            return;
        }
        // This bounded temporary is internal SRAM on main's configured128KiB minimum
        // stack. Copy an encountered frame run once, keeping repeated texture
        // reads out of the shared PSRAM/DMA path. No persistent arena grows.
        let mut words = [0u32; wanted_round::sticky_cache::MAX_WORDS];
        let mut staged = StickyStage::new(&mut words).unwrap();
        // Actual Train uses a separate sticky object (keepSymbolState=false)
        // over its still-visible backing. Its activated tier includes the
        // static face during the100ms delay. The literal camera/pass sort draws
        // equal-stage cells bottom-right to top-left, independent of tile frame.
        for cell in (0..25).rev() {
            if self.clocks.mask() & (1 << cell) == 0 {
                continue;
            }
            let column = (cell % 5) as u8;
            let row = (cell / 5) as u8;
            let drawn = match (
                self.clocks.frame(row as usize, column as usize),
                self.assets.as_deref_mut(),
            ) {
                (Some(frame), Some(assets)) => assets.draw_sticky_staged_clipped(
                    frame as usize,
                    column,
                    row,
                    255,
                    pixels,
                    &mut staged,
                    wanted_round::win_assets::Rect {
                        left: 0,
                        top: 0,
                        right: render::W as i32,
                        bottom: render::W as i32,
                    },
                ),
                _ => false,
            };
            if !drawn {
                // Pending playback or a checked optional-pack failure retains the
                // original static foreground face, above the visible backing.
                Canvas {
                    pixels,
                    data: self.data,
                    sprites: self.sprites,
                }
                .image_clipped(
                    5 + game::WILD as usize,
                    render::REEL_X + i32::from(column) * render::REEL_PITCH_X + render::STATIC_DX,
                    render::REEL_Y + i32::from(row) * render::REEL_PITCH_Y + render::STATIC_DY,
                    render::SYMBOL_SIDE,
                    render::SYMBOL_SIDE,
                    0,
                    0,
                    render::W as i32,
                    render::W as i32,
                );
            }
            if let Some(poll) = self.poll.as_deref_mut() {
                poll();
            }
        }
    }
}

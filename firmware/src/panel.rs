//! CO5300 QSPI driver. Native panel orientation, software CW90, RGB565 big-endian.
use crate::pack_strip::pack_strip;
use crate::round_panel_layout::{EFFECTS_TRANSFER, PIXELS, W, game_regions, native_rect};
use esp_hal::{
    Blocking,
    delay::Delay,
    dma::DmaTxBuf,
    gpio::Output,
    spi::master::{Address, Command, DataMode, SpiDma},
};
const DMA_BYTES: usize = 4096;
pub struct Panel {
    spi: Option<SpiDma<'static, Blocking>>,
    pixels: Option<DmaTxBuf>,
    spare: Option<DmaTxBuf>,
    on: bool,
    brightness: u8,
}
impl Panel {
    pub fn new(
        spi: SpiDma<'static, Blocking>,
        pixels: DmaTxBuf,
        spare: DmaTxBuf,
        reset: &mut Output<'static>,
    ) -> Self {
        let mut p = Self {
            spi: Some(spi),
            pixels: Some(pixels),
            spare: Some(spare),
            on: false,
            brightness: 0,
        };
        let d = Delay::new();
        reset.set_high();
        d.delay_millis(10);
        reset.set_low();
        d.delay_millis(200);
        reset.set_high();
        d.delay_millis(200);
        p.reg(0x11, &[]);
        d.delay_millis(120);
        for (reg, value) in [
            (0xfe, 0),
            (0xc4, 0x80),
            (0x3a, 0x55),
            (0x53, 0x20),
            (0x63, 0xff),
            (0x51, 0),
            (0x58, 0),
            (0x36, 0),
        ] {
            p.reg(reg, &[value]);
        }
        p.reg(0x20, &[]);
        p.reg(0x28, &[]);
        p
    }
    fn reg(&mut self, reg: u8, data: &[u8]) {
        self.spi
            .as_mut()
            .unwrap()
            .half_duplex_write(
                DataMode::SingleTwoDataLines,
                Command::_8Bit(0x02, DataMode::SingleTwoDataLines),
                Address::_24Bit(u32::from(reg) << 8, DataMode::SingleTwoDataLines),
                0,
                data,
            )
            .expect("CO5300 register write");
    }
    /// Diagnostic TE output only. Call after DISPON; this does not wait for
    /// TE or alter refresh, scan direction, or the programmable scan line.
    pub fn set_tear_output(&mut self, enabled: bool) {
        if enabled {
            self.reg(0x35, &[0x00]);
        } else {
            self.reg(0x34, &[]);
        }
    }
    pub fn set_brightness(&mut self, value: u8) {
        if self.brightness == value {
            return;
        }
        self.brightness = value;
        if self.on {
            self.reg(0x51, &[value]);
        }
    }
    pub fn present(&mut self, fb: &[u16; PIXELS], flipped: bool, poll: impl FnMut()) {
        self.present_logical_rect(fb, flipped, 0, 0, W, W, poll);
    }

    /// Transfer complete 96px ordinary/sticky canvases including GRID padding.
    pub fn present_effects(&mut self, fb: &[u16; PIXELS], flipped: bool, poll: impl FnMut()) {
        self.present_logical_rect(
            fb,
            flipped,
            EFFECTS_TRANSFER.x,
            EFFECTS_TRANSFER.y,
            EFFECTS_TRANSFER.width,
            EFFECTS_TRANSFER.height,
            poll,
        );
    }
    /// Effect canvases+HUD+optional uncovered bonus cap, using disjoint windows.
    pub fn present_game(
        &mut self,
        fb: &[u16; PIXELS],
        flipped: bool,
        bonus_header: bool,
        mut poll: impl FnMut(),
    ) {
        for rect in game_regions(bonus_header).into_iter().flatten() {
            self.present_logical_rect(
                fb,
                flipped,
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                &mut poll,
            );
        }
    }

    /// Transfer only a clipped rectangle in the logical buttons-up framebuffer.
    /// The first submission always fills GRAM before turning the AMOLED on.
    pub fn present_logical_rect(
        &mut self,
        fb: &[u16; PIXELS],
        flipped: bool,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        mut poll: impl FnMut(),
    ) {
        let Some(rect) = native_rect(x, y, width, height, flipped) else {
            return;
        };
        let rect = if self.on {
            rect
        } else {
            native_rect(0, 0, W, W, flipped).unwrap()
        };
        // One persistent native window. RAMWRC payloads advance its address
        // counter continuously across whole native rows, even across CS gaps.
        let xa = (rect.x + 6) as u16;
        let xb = (rect.x + rect.width + 5) as u16;
        let ya = rect.y as u16;
        let yb = (rect.y + rect.height - 1) as u16;
        self.reg(
            0x2a,
            &[(xa >> 8) as u8, xa as u8, (xb >> 8) as u8, xb as u8],
        );
        self.reg(
            0x2b,
            &[(ya >> 8) as u8, ya as u8, (yb >> 8) as u8, yb as u8],
        );
        self.reg(0x2c, &[]);

        let rows_per_strip = DMA_BYTES / (rect.width * 2);
        // Native bounds ensure width <=466 and thus at least four rows fit.
        let bottom = rect.y + rect.height;
        let mut active = self.pixels.take().unwrap();
        let mut spare = self.spare.take().unwrap();
        let first_height = rows_per_strip.min(rect.height);
        // Restore the full writable capacity explicitly before packing, even
        // after this buffer last carried a short final strip or smaller rect.
        active.set_length(DMA_BYTES);
        let n = pack_strip(
            fb,
            rect.x,
            rect.y,
            rect.width,
            first_height,
            flipped,
            active.as_mut_slice(),
        );
        active.set_length(n);
        poll();
        let spi = self.spi.take().unwrap();
        let mut transfer = spi
            .half_duplex_write_buffer(
                DataMode::Quad,
                Command::_8Bit(0x32, DataMode::SingleTwoDataLines),
                Address::_24Bit(0x003c00, DataMode::SingleTwoDataLines),
                0,
                n,
                active,
            )
            .unwrap_or_else(|(e, _, _)| panic!("CO5300 DMA {e:?}"));

        let mut y = rect.y + first_height;
        while y < bottom {
            let height = rows_per_strip.min(bottom - y);
            // The transfer exclusively owns SPI and the active SRAM buffer.
            // Only the independent spare is writable during this DMA. `fb`
            // stays immutably borrowed until the final payload is drained.
            spare.set_length(DMA_BYTES);
            let n = pack_strip(
                fb,
                rect.x,
                y,
                rect.width,
                height,
                flipped,
                spare.as_mut_slice(),
            );
            spare.set_length(n);
            poll();
            while !transfer.is_done() {
                poll();
            }
            let (spi, reusable) = transfer.wait();
            // No CASET/RASET/RAMWR here: preserve the window and continue its
            // GRAM address counter with the next complete row strip.
            transfer = spi
                .half_duplex_write_buffer(
                    DataMode::Quad,
                    Command::_8Bit(0x32, DataMode::SingleTwoDataLines),
                    Address::_24Bit(0x003c00, DataMode::SingleTwoDataLines),
                    0,
                    n,
                    spare,
                )
                .unwrap_or_else(|(e, _, _)| panic!("CO5300 DMA {e:?}"));
            spare = reusable;
            y += height;
        }
        while !transfer.is_done() {
            poll();
        }
        let (spi, active) = transfer.wait();
        self.spi = Some(spi);
        self.pixels = Some(active);
        self.spare = Some(spare);
        poll();
        if !self.on {
            self.reg(0x29, &[]);
            self.on = true;
            self.reg(0x51, &[self.brightness]);
        }
    }
}

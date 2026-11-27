//! CO5300 QSPI driver. Native panel orientation, software CW90, RGB565 big-endian.
use crate::round_panel_layout::{
    MAX_TILE_BYTES, PIXELS, TILE_HEIGHT, TILE_WIDTH, W, native_rect, pack_tile,
};
use esp_hal::{
    Blocking,
    delay::Delay,
    dma::DmaTxBuf,
    gpio::Output,
    spi::master::{Address, Command, DataMode, SpiDma},
};
const DMA_BYTES: usize = 8192;
const _: () = assert!(MAX_TILE_BYTES <= DMA_BYTES);
pub struct Panel {
    spi: Option<SpiDma<'static, Blocking>>,
    pixels: Option<DmaTxBuf>,
    on: bool,
    brightness: u8,
}
impl Panel {
    pub fn new(
        spi: SpiDma<'static, Blocking>,
        pixels: DmaTxBuf,
        reset: &mut Output<'static>,
    ) -> Self {
        let mut p = Self {
            spi: Some(spi),
            pixels: Some(pixels),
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
        let right = rect.x + rect.width;
        let bottom = rect.y + rect.height;
        for y in (rect.y..bottom).step_by(TILE_HEIGHT) {
            let h = TILE_HEIGHT.min(bottom - y);
            for x in (rect.x..right).step_by(TILE_WIDTH) {
                let w = TILE_WIDTH.min(right - x);
                let xa = (x + 6) as u16;
                let xb = (x + w + 5) as u16;
                let ya = y as u16;
                let yb = (y + h - 1) as u16;
                self.reg(
                    0x2a,
                    &[(xa >> 8) as u8, xa as u8, (xb >> 8) as u8, xb as u8],
                );
                self.reg(
                    0x2b,
                    &[(ya >> 8) as u8, ya as u8, (yb >> 8) as u8, yb as u8],
                );
                self.reg(0x2c, &[]);
                let mut buf = self.pixels.take().unwrap();
                buf.set_length(DMA_BYTES);
                let n = pack_tile(fb, x, y, w, h, flipped, buf.as_mut_slice());
                poll();
                buf.set_length(n);
                let spi = self.spi.take().unwrap();
                let transfer = spi
                    .half_duplex_write_buffer(
                        DataMode::Quad,
                        Command::_8Bit(0x32, DataMode::SingleTwoDataLines),
                        Address::_24Bit(0x003c00, DataMode::SingleTwoDataLines),
                        0,
                        n,
                        buf,
                    )
                    .unwrap_or_else(|(e, _, _)| panic!("CO5300 DMA {e:?}"));
                while !transfer.is_done() {
                    poll();
                }
                let (spi, buf) = transfer.wait();
                self.spi = Some(spi);
                self.pixels = Some(buf);
                poll();
            }
        }
        if !self.on {
            self.reg(0x29, &[]);
            self.on = true;
            self.reg(0x51, &[self.brightness]);
        }
    }
}

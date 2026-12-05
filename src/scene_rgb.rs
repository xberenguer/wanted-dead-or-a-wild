//! Bit-identical RGB565 scene dim. Build128 channel values once per frame,
//! then use three lookups per pixel instead of repeated multiplication/division.
//! This changes neither the original fade clock nor the native color policy.
#[derive(Clone, Copy)]
pub struct Dim {
    red: [u16; 32],
    green: [u16; 64],
    blue: [u16; 32],
    kind: u8,
}
impl Dim {
    pub fn new(numerator: u32, denominator: u32) -> Option<Self> {
        if denominator == 0 || numerator > denominator || numerator > u32::MAX / 63 {
            return None;
        }
        let mut out = Self {
            red: [0; 32],
            green: [0; 64],
            blue: [0; 32],
            kind: if numerator == 0 {
                0
            } else if numerator == denominator {
                1
            } else {
                2
            },
        };
        if out.kind == 2 {
            for i in 0..32 {
                let value = (i as u32 * numerator / denominator) as u16;
                out.red[i] = value << 11;
                out.blue[i] = value;
            }
            for i in 0..64 {
                out.green[i] = ((i as u32 * numerator / denominator) as u16) << 5;
            }
        }
        Some(out)
    }
    #[inline]
    pub fn pixel(&self, pixel: u16) -> u16 {
        match self.kind {
            0 => 0,
            1 => pixel,
            _ => {
                self.red[usize::from(pixel >> 11)]
                    | self.green[usize::from((pixel >> 5) & 63)]
                    | self.blue[usize::from(pixel & 31)]
            }
        }
    }
    pub fn apply(&self, pixels: &mut [u16]) {
        match self.kind {
            0 => pixels.fill(0),
            1 => {}
            _ => {
                for p in pixels {
                    *p = self.red[usize::from(*p >> 11)]
                        | self.green[usize::from((*p >> 5) & 63)]
                        | self.blue[usize::from(*p & 31)];
                }
            }
        }
    }
}

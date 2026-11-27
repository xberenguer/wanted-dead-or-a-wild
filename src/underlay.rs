//! Uncovered background spans beneath completed, opaque VS bodies.
//! A complicated row falls back to restoring its full original background.
pub const ROWS: usize = crate::layout::REEL_HEIGHT as usize;
pub const WIDTH: u16 = crate::layout::REEL_WIDTH as u16;
pub const MAX_SPANS: usize = 8;
const STRIDE: usize = 1 + MAX_SPANS * 4;
pub const BYTES: usize = ROWS * STRIDE;
pub struct Rows<'a> {
    data: &'a mut [u8],
}
impl<'a> Rows<'a> {
    pub(crate) fn new(data: &'a mut [u8]) -> Self {
        assert!(data.len() >= BYTES);
        let mut out = Self { data };
        for y in 0..ROWS {
            out.set(y, &[[0, WIDTH]]);
        }
        out
    }
    pub(crate) fn set(&mut self, y: usize, spans: &[[u16; 2]]) {
        assert!(y < ROWS && spans.len() <= MAX_SPANS);
        let row = &mut self.data[y * STRIDE..(y + 1) * STRIDE];
        row[0] = spans.len() as u8;
        for (i, [start, end]) in spans.iter().enumerate() {
            row[1 + i * 4..3 + i * 4].copy_from_slice(&start.to_le_bytes());
            row[3 + i * 4..5 + i * 4].copy_from_slice(&end.to_le_bytes());
        }
    }
    pub fn spans(&self, y: usize) -> impl Iterator<Item = (u16, u16)> + '_ {
        let row = &self.data[y * STRIDE..(y + 1) * STRIDE];
        (0..usize::from(row[0])).map(move |i| {
            (
                u16::from_le_bytes([row[1 + i * 4], row[2 + i * 4]]),
                u16::from_le_bytes([row[3 + i * 4], row[4 + i * 4]]),
            )
        })
    }
}

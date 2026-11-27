//! Exact completed-overlay cache: bake only binary-opaque body pixels.
//! Numeric pixels over transparent underlay are still composited live. Cleanup
//! alpha below255 retains the separate original body and numeric layers.
use crate::{
    body_player::{self, Frame},
    render::{PIXELS, W, copy_rgb565_le},
};
pub const SLOTS: usize = 5;
const RAW: usize = body_player::MAX_RLE_BYTES;
const WIDE: usize = RAW * 2;
const MASK: usize = (body_player::WIDTH as usize * body_player::HEIGHT as usize).div_ceil(8);
const ENTRY: usize = RAW + WIDE + MASK;
pub const BYTES: usize = ENTRY * SLOTS;
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub frame: u16,
    pub column: u8,
    pub winner: u16,
    pub loser: u16,
    pub row: u8,
    pub bottom_wins: bool,
}
pub struct Cache<'a> {
    arena: &'a mut [u8],
    keys: [Option<Key>; SLOTS],
    sizes: [usize; SLOTS],
    next: usize,
    epoch: u32,
}
impl<'a> Cache<'a> {
    pub fn new(arena: &'a mut [u8]) -> Option<Self> {
        if arena.len() < BYTES {
            return None;
        }
        Some(Self {
            arena,
            keys: [None; SLOTS],
            sizes: [0; SLOTS],
            next: 0,
            epoch: 0,
        })
    }
    pub fn find(&self, key: Key) -> Option<usize> {
        self.keys.iter().position(|&k| k == Some(key))
    }
    pub fn epoch(&self) -> u32 {
        self.epoch
    }
    pub fn for_action(&self, action: crate::duel::Duel) -> Option<usize> {
        self.keys.iter().position(|key| {
            key.is_some_and(|key| {
                key.column == action.column
                    && key.row == action.row
                    && key.bottom_wins == action.bottom_wins
                    && key.winner == action.winner
                    && key.loser == action.loser
            })
        })
    }
    pub fn reserve(&mut self, frame: &Frame<'_>) -> usize {
        let slot = self.next;
        self.next = (slot + 1) % SLOTS;
        self.keys[slot] = None;
        self.epoch = self.epoch.wrapping_add(1);
        let entry = &mut self.arena[slot * ENTRY..(slot + 1) * ENTRY];
        self.sizes[slot] = frame.rle().len();
        entry[..frame.rle().len()].copy_from_slice(frame.rle());
        let mask = &mut entry[RAW + WIDE..];
        mask.fill(0);
        frame.spans(|span| {
            let begin = usize::from(span.y) * usize::from(body_player::WIDTH) + usize::from(span.x);
            for i in begin..begin + span.indices.len() {
                mask[i / 8] |= 1 << (i % 8);
            }
        });
        slot
    }
    pub fn raw(&self, slot: usize) -> &[u8] {
        &self.arena[slot * ENTRY..slot * ENTRY + self.sizes[slot]]
    }
    pub fn mask(&self, slot: usize) -> &[u8] {
        &self.arena[slot * ENTRY + RAW + WIDE..(slot + 1) * ENTRY]
    }
    /// Called after the source body and all numeral layers were drawn at their
    /// actual GLOBAL coordinates into initialized private scratch. This avoids
    /// changing floating-point edge rounding by translating rasterization.
    pub fn bake(
        &mut self,
        slot: usize,
        key: Key,
        scratch: &[u16; PIXELS],
        origin_x: i32,
        origin_y: i32,
    ) {
        let size = self.sizes[slot];
        let entry = &mut self.arena[slot * ENTRY..(slot + 1) * ENTRY];
        let (raw, rest) = entry.split_at_mut(RAW);
        let wide = &mut rest[..WIDE];
        let mut source = 0;
        let mut target = 0;
        for y in 0..usize::from(body_player::HEIGHT) {
            let mut x = 0;
            while x < usize::from(body_player::WIDTH) {
                let op = raw[source];
                source += 1;
                let n = usize::from(op & 127) + 1;
                let word = u16::from(op & 127) | if op & 128 != 0 { 0x8000 } else { 0 };
                wide[target..target + 2].copy_from_slice(&word.to_le_bytes());
                target += 2;
                if op & 128 == 0 {
                    let at = (origin_y as usize + y) * W
                        + (origin_x + body_player::BODY_X_OFFSET) as usize
                        + x;
                    for color in &scratch[at..at + n] {
                        wide[target..target + 2].copy_from_slice(&color.to_le_bytes());
                        target += 2;
                    }
                    source += n;
                }
                x += n;
            }
        }
        debug_assert_eq!(source, size);
        debug_assert_eq!(target, size * 2);
        self.keys[slot] = Some(key);
    }
    pub fn blit(
        &self,
        slot: usize,
        dst: &mut [u16; PIXELS],
        origin_x: i32,
        grid: body_player::Rect,
    ) {
        let wide = &self.arena[slot * ENTRY + RAW..slot * ENTRY + RAW + self.sizes[slot] * 2];
        let mut cursor = 0;
        for y in 0..usize::from(body_player::HEIGHT) {
            let mut x = 0;
            while x < usize::from(body_player::WIDTH) {
                let op = u16::from_le_bytes([wide[cursor], wide[cursor + 1]]);
                cursor += 2;
                let n = usize::from(op & 0x7fff) + 1;
                if op & 0x8000 == 0 {
                    let left = origin_x + body_player::BODY_X_OFFSET + x as i32;
                    let begin = left.max(grid.left);
                    let end = (left + n as i32).min(grid.right);
                    if end > begin {
                        let count = (end - begin) as usize;
                        let source = cursor + (begin - left) as usize * 2;
                        let target = (grid.top as usize + y) * W + begin as usize;
                        copy_rgb565_le(
                            &mut dst[target..target + count],
                            &wide[source..source + count * 2],
                        );
                    }
                    cursor += n * 2;
                }
                x += n;
            }
        }
    }
}
pub fn opaque(mask: &[u8], origin_x: i32, origin_y: i32, x: usize, y: usize) -> bool {
    let local_x = x as i32 - origin_x - body_player::BODY_X_OFFSET;
    let local_y = y as i32 - origin_y;
    if local_x < 0
        || local_x >= i32::from(body_player::WIDTH)
        || local_y < 0
        || local_y >= i32::from(body_player::HEIGHT)
    {
        return false;
    }
    let bit = local_y as usize * usize::from(body_player::WIDTH) + local_x as usize;
    mask[bit / 8] & (1 << (bit % 8)) != 0
}

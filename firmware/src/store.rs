use esp_storage::FlashStorage;
use wanted_round::{
    app::App,
    save::{self, SIZE},
};
const BASE: u32 = 0xd60000;
#[repr(align(4))]
struct Record([u8; 1024]);
pub struct Store {
    slot: usize,
    sequence: u64,
    previous: [u8; SIZE],
    // A failed program may already contain a complete CRC-valid record.
    uncertain: bool,
    pub writes: u32,
    pub errors: u32,
}
impl Store {
    pub fn new(flash: &mut FlashStorage<'_>, now: u32) -> (Self, Option<App>) {
        let mut out = Self {
            slot: 15,
            sequence: 0,
            previous: [0; SIZE],
            uncertain: false,
            writes: 0,
            errors: 0,
        };
        let mut saved = None;
        let mut rec = Record([0; 1024]);
        for slot in 0..16 {
            if flash
                .read_nor(BASE + slot as u32 * 4096, &mut rec.0)
                .is_err()
            {
                continue;
            }
            let seq = u64::from_le_bytes(rec.0[SIZE..SIZE + 8].try_into().unwrap());
            let c = u32::from_le_bytes(rec.0[SIZE + 8..SIZE + 12].try_into().unwrap());
            if save::crc(&rec.0[..SIZE + 8]) != c {
                continue;
            }
            let b: &[u8; SIZE] = rec.0[..SIZE].try_into().unwrap();
            if let Some(a) = save::decode(b, now) {
                if seq > out.sequence {
                    out.sequence = seq;
                    out.slot = slot;
                    out.previous = *b;
                    saved = Some(a);
                }
            }
        }
        (out, saved)
    }
    pub fn update(&mut self, flash: &mut FlashStorage<'_>, app: &App) -> bool {
        let state = save::encode(app);
        if state == self.previous && !self.uncertain {
            return true;
        }
        let slot = (self.slot + 1) % 16;
        let mut rec = Record([0xff; 1024]);
        rec.0[..SIZE].copy_from_slice(&state);
        rec.0[SIZE..SIZE + 8].copy_from_slice(&(self.sequence + 1).to_le_bytes());
        let c = save::crc(&rec.0[..SIZE + 8]);
        rec.0[SIZE + 8..SIZE + 12].copy_from_slice(&c.to_le_bytes());
        let at = BASE + slot as u32 * 4096;
        if flash
            .erase(at, at + 4096)
            .and_then(|_| flash.write_nor(at, &rec.0))
            .is_ok()
        {
            self.previous = state;
            self.uncertain = false;
            self.slot = slot;
            self.sequence += 1;
            self.writes += 1;
            true
        } else {
            self.errors += 1;
            self.uncertain = true;
            false
        }
    }
}

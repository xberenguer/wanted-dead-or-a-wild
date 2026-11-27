//! Original countup fonts streamed through the existing cache-safe SRAM reader.
//! The append-only flash payload is installed separately and hash-verified by
//! the installer. No atlas allocation or flash write occurs in this adapter.
use crate::vs_assets::FlashReader;
use core::cell::RefCell;
use esp_storage::{FlashStorage, FlashStorageError};
use wanted_round::{
    body_player::ReadAt,
    countup_assets::{self, Player},
};

pub const FLASH_OFFSET: u32 = 0x1d12000;
pub const FLASH_BYTES: u32 = countup_assets::PACK_BYTES;
pub const FLASH_END: u32 = FLASH_OFFSET + FLASH_BYTES;
pub const ERASE_END: u32 = (FLASH_END + 4095) & !4095;
const HEADER: &[u8; 64] = include_bytes!("../../assets/countup/header.bin");
const _: () = {
    // Begin after the complete FX erase envelope, including its preserved tail.
    assert!(FLASH_OFFSET == 0x1d12000);
    assert!(FLASH_END == 0x1fc882a && ERASE_END == 0x1fc9000);
    assert!(ERASE_END <= 0x2000000);
};

pub type DeviceFonts<'a, 'f> = Player<FlashReader<'a, 'f>>;

#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    Read(FlashStorageError),
    Header,
    Pack,
}

/// Keep this scratch on the caller's internal-SRAM stack, never in PSRAM.
#[repr(align(4))]
pub struct Scratch(pub [u8; countup_assets::SCRATCH_BYTES]);
impl Scratch {
    pub const fn new() -> Self {
        Self([0; countup_assets::SCRATCH_BYTES])
    }
}

pub fn open<'a, 'f>(
    flash: &'a RefCell<FlashStorage<'f>>,
) -> Result<DeviceFonts<'a, 'f>, OpenError> {
    let mut reader = FlashReader {
        flash,
        base: FLASH_OFFSET,
        bytes: FLASH_BYTES,
    };
    let mut header = [0; 64];
    reader
        .read_exact_at(0, &mut header)
        .map_err(OpenError::Read)?;
    if &header != HEADER {
        return Err(OpenError::Header);
    }
    Player::new(reader).map_err(|_| OpenError::Pack)
}

//! Startup-only read window. Caller supplies internal-SRAM staging; the
//! resident loader copies to PSRAM only after read_nor's cache guard returns.
use esp_storage::{FlashStorage, FlashStorageError};
use wanted_round::{asset_bank::FILE_BYTES, body_player::ReadAt};
pub struct BootSource<'a, 'f> {
    pub flash: &'a mut FlashStorage<'f>,
}
impl ReadAt for BootSource<'_, '_> {
    type Error = FlashStorageError;
    fn len(&self) -> u32 {
        FILE_BYTES as u32
    }
    fn read_exact_at(&mut self, offset: u32, destination: &mut [u8]) -> Result<(), Self::Error> {
        let n = u32::try_from(destination.len()).map_err(|_| FlashStorageError::OutOfBounds)?;
        if offset
            .checked_add(n)
            .is_none_or(|end| end > FILE_BYTES as u32)
        {
            return Err(FlashStorageError::OutOfBounds);
        }
        self.flash.read_nor(0x800000 + offset, destination)
    }
}

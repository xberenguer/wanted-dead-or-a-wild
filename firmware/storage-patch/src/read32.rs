//! EXPERIMENTAL work-only ESP32-S3 4-byte READ implementation.
//! It never sends EN4B/EX4B and never writes flash/status/configuration data.
use crate::{maybe_with_critical_section, FlashStorage, FlashStorageError};
use procmacros::ram;
impl FlashStorage<'_> {
    /// Read via explicit 0x13 / 32-bit address user transactions into internal
    /// SRAM. The driver validates SRAM location before disabling either cache.
    /// Caller must drain unrelated tasks before using multicore_auto_park().
    pub fn read_4b_sram(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), FlashStorageError> {
        #[cfg(not(feature = "critical-section"))]
        return Err(FlashStorageError::NotSupported);
        self.check_alignment::<4>(offset, bytes.len())?;
        self.check_bounds(offset, bytes.len())?;
        if bytes.is_empty() {
            return Ok(());
        }
        let p = bytes.as_mut_ptr() as usize;
        if !p.is_multiple_of(4) {
            return Err(FlashStorageError::NotAligned);
        }
        let end = p
            .checked_add(bytes.len())
            .ok_or(FlashStorageError::OutOfBounds)?;
        // ESP-IDF esp32s3/soc.h SOC_DRAM_LOW / SOC_DRAM_HIGH.
        let mut stack_marker = 0u8;
        let stack = core::ptr::addr_of_mut!(stack_marker) as usize;
        if p < 0x3fc88000 || end > 0x3fd00000 || !(0x3fc88000..0x3fd00000).contains(&stack) {
            return Err(FlashStorageError::NotSupported);
        }
        self.multi_core_strategy.with(|| {
            maybe_with_critical_section(|| {
                // SAFETY: all buffers and the stack are internal SRAM; both caches
                // are suspended only inside this complete IRAM function. All SPI1
                // configuration registers modified by the transaction are restored.
                unsafe { read_4b_raw(offset, bytes.as_mut_ptr(), bytes.len()) };
                Ok(())
            })
        })
    }
}
#[ram]
unsafe fn read_4b_raw(mut address: u32, out: *mut u8, length: usize) {
    unsafe extern "C" {
        fn rom_Cache_Suspend_ICache() -> u32;
        fn rom_Cache_Suspend_DCache() -> u32;
        fn Cache_Resume_ICache(state: u32);
        fn Cache_Resume_DCache(state: u32);
    }
    let spi = esp_hal::peripherals::SPI1::regs();
    let ctrl = spi.ctrl().read().bits();
    let clock = spi.clock().read().bits();
    let user = spi.user().read().bits();
    let user1 = spi.user1().read().bits();
    let user2 = spi.user2().read().bits();
    let misc = spi.misc().read().bits();
    let ddr = spi.ddr().read().bits();
    let mosi = spi.mosi_dlen().read().bits();
    let miso = spi.miso_dlen().read().bits();
    let addr = spi.addr().read().bits();
    let cache = spi.cache_fctrl().read().bits();
    let instruction_cache = unsafe { rom_Cache_Suspend_ICache() };
    let data_cache = unsafe { rom_Cache_Suspend_DCache() };
    unsafe {
        spi.clock().write(|w| w.bits(0x00030103)); // 20 MHz; conservative 0x13 probe.
        spi.ctrl().write(|w| w.bits(0));
        spi.ddr().write(|w| w.bits(0));
        spi.misc()
            .modify(|_, w| w.cs0_dis().clear_bit().cs1_dis().set_bit());
        spi.cache_fctrl().write(|w| w.bits(cache | 2));
        spi.user().write(|w| {
            w.usr_command()
                .set_bit()
                .usr_addr()
                .set_bit()
                .usr_miso()
                .set_bit()
        });
        spi.user1().write(|w| w.usr_addr_bitlen().bits(31));
        spi.user2().write(|w| {
            w.usr_command_bitlen()
                .bits(7)
                .usr_command_value()
                .bits(0x13)
        });
        spi.mosi_dlen().write(|w| w.bits(0));
        let mut written = 0usize;
        while written < length {
            let n = if length - written > 64 {
                64
            } else {
                length - written
            };
            spi.addr().write(|w| w.bits(address));
            spi.miso_dlen()
                .write(|w| w.usr_miso_dbitlen().bits((n * 8 - 1) as u16));
            spi.cmd().write(|w| w.usr().set_bit());
            while spi.cmd().read().usr().bit_is_set() {
                core::hint::spin_loop()
            }
            let mut i = 0usize;
            while i < n / 4 {
                let value = spi.w(i).read().buf().bits();
                out.add(written + i * 4).cast::<u32>().write(value);
                i += 1;
            }
            address += n as u32;
            written += n;
        }
        spi.addr().write(|w| w.bits(addr));
        spi.miso_dlen().write(|w| w.bits(miso));
        spi.mosi_dlen().write(|w| w.bits(mosi));
        spi.cache_fctrl().write(|w| w.bits(cache));
        spi.misc().write(|w| w.bits(misc));
        spi.ddr().write(|w| w.bits(ddr));
        spi.user2().write(|w| w.bits(user2));
        spi.user1().write(|w| w.bits(user1));
        spi.user().write(|w| w.bits(user));
        spi.ctrl().write(|w| w.bits(ctrl));
        spi.clock().write(|w| w.bits(clock));
        Cache_Resume_DCache(data_cache);
        Cache_Resume_ICache(instruction_cache);
    }
}

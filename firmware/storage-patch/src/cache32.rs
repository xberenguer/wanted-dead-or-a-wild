//! WORK-ONLY reversible SPI0 cached READ4-QIO probe, not a persistent setting.
use crate::{maybe_with_critical_section, FlashStorage, FlashStorageError};
use procmacros::ram;
const DROM_BASE: usize = 0x3c000000;
impl FlashStorage<'_> {
    /// Read arbitrary flash bytes through reversible 4-byte QIO cache mappings.
    /// Each 64 KiB physical page is mapped only for its read. The old MMU entry
    /// and SPI0 profile are restored before ICache resumes. Unaligned offsets,
    /// lengths and SRAM destinations are supported; an empty in-bounds read is
    /// a no-op. Capacity is checked before any hardware change.
    ///
    /// MULTICORE: configure `multicore_auto_park()` or stop the other core first.
    /// Auto-park remains active across all chunks in this call. The other core
    /// must not be a competing owner of SPI0/SPI1/MMU or the esp-storage mutex.
    /// The current panel-only worker uses SPI2 and performs no flash/MMU read.
    /// This driver takes its own RawMutex, not a global HAL lock, and accesses
    /// only PAC/ROM routines until the other core is unparked.
    ///
    /// The entire destination and current stack must be internal SRAM. PSRAM
    /// is rejected because its cache is suspended. The critical-section feature
    /// must be enabled. Copy into PSRAM only after this call returns.
    pub fn read_cached_4b_sram(
        &mut self,
        offset: u32,
        bytes: &mut [u8],
    ) -> Result<(), FlashStorageError> {
        #[cfg(not(feature = "critical-section"))]
        return Err(FlashStorageError::NotSupported);
        self.check_bounds(offset, bytes.len())?;
        if bytes.is_empty() {
            return Ok(());
        }
        let mut stack_marker = 0u8;
        if !internal_sram_range(bytes.as_mut_ptr() as usize, bytes.len())
            || !internal_sram_range(core::ptr::addr_of_mut!(stack_marker) as usize, 1)
        {
            return Err(FlashStorageError::NotSupported);
        }
        self.multi_core_strategy.with(|| {
            maybe_with_critical_section(|| {
                let spi = esp_hal::peripherals::SPI0::regs();
                if profile32(
                    spi.ctrl().read().bits(),
                    spi.user1().read().bits(),
                    spi.user2().read().bits(),
                    spi.cache_fctrl().read().bits(),
                )
                .is_none()
                {
                    return Err(FlashStorageError::NotSupported);
                }
                let mmu = esp_hal::peripherals::MMU_TABLE::regs();
                let mut slot = None;
                for i in (0..511).rev() {
                    if mmu.entry(i).read().invalid().bit() {
                        slot = Some(i);
                        break;
                    }
                }
                let i = slot.ok_or(FlashStorageError::NotSupported)?;
                let entry = mmu.entry(i).as_ptr();
                let virtual_page = (DROM_BASE + i * PAGE) as u32;
                let mut current = offset;
                let mut remaining = bytes;
                while !remaining.is_empty() {
                    let n = page_chunk(current, remaining.len());
                    let (chunk, tail) = remaining.split_at_mut(n);
                    // SAFETY: the full destination passed the internalSRAM check;
                    // each chunk is disjoint and confined to one physical64KiBpage.
                    // Guarded ownership and all restoration invariants remain the
                    // same as the independently hardware-validated probe.
                    unsafe {
                        cache4b_probe_raw(current, entry, virtual_page, chunk.as_mut_ptr(), n)
                    };
                    current += n as u32;
                    remaining = tail;
                }
                Ok(())
            })
        })
    }
    /// Backwards-compatible probe entry point; the production wrapper now also
    /// covers page crossings and unaligned packed animation payloads.
    pub fn probe_cached_4b_qio(
        &mut self,
        offset: u32,
        bytes: &mut [u8],
    ) -> Result<(), FlashStorageError> {
        self.read_cached_4b_sram(offset, bytes)
    }
}
// Primary local SDK spi_flash_defs.h: CMD_FASTRD_QIO=EB, QIO_4B=EC,
// QIO_ADDR_BITLEN=24, QIO_DUMMY_BITLEN=6. IDF generic config_host_io_mode
// keeps the dummy cycles and adds8addressbits for an explicit4-byteopcode.
#[path = "cache32_profile.rs"]
mod cache32_profile;
use cache32_profile::{internal_sram_range, page_chunk, profile32, PAGE};
#[path = "cache32_copy.rs"]
mod cache32_copy;
use cache32_copy::copy_volatile_bytes;

#[ram]
unsafe fn cache4b_probe_raw(
    offset: u32,
    entry: *mut u32,
    virtual_page: u32,
    out: *mut u8,
    length: usize,
) {
    unsafe extern "C" {
        fn rom_Cache_Suspend_ICache() -> u32;
        fn rom_Cache_Suspend_DCache() -> u32;
        fn Cache_Resume_ICache(state: u32);
        fn Cache_Resume_DCache(state: u32);
        fn Cache_Invalidate_Addr(address: u32, bytes: u32) -> i32;
    }
    let spi = esp_hal::peripherals::SPI0::regs();
    let user1 = spi.user1().read().bits();
    let user2 = spi.user2().read().bits();
    let cache = spi.cache_fctrl().read().bits();
    let old_entry = unsafe { entry.read_volatile() };
    let instruction_state = unsafe { rom_Cache_Suspend_ICache() };
    let data_state = unsafe { rom_Cache_Suspend_DCache() };
    unsafe {
        entry.write_volatile(offset >> 16); // flash type=0, validbit14=0, full14-bitphysicalpage.
        Cache_Invalidate_Addr(virtual_page, PAGE as u32);
        // SPI0 QIO and all clock/PSRAM command/timing registers stay untouched.
        spi.user1()
            .write(|w| w.bits((user1 & !(63 << 26)) | (31 << 26)));
        spi.user2().write(|w| w.bits((user2 & !0xffff) | 0xec));
        spi.cache_fctrl().write(|w| w.bits(cache | 2));
        Cache_Resume_DCache(data_state);
        let source = (virtual_page + (offset & 0xffff)) as *const u8;
        copy_volatile_bytes(source, out, length);
        // The ICache has stayed suspended throughout. Return to the proven
        // cache profile before any instruction is fetched from external flash.
        rom_Cache_Suspend_DCache();
        spi.cache_fctrl().write(|w| w.bits(cache));
        spi.user2().write(|w| w.bits(user2));
        spi.user1().write(|w| w.bits(user1));
        entry.write_volatile(old_entry);
        Cache_Invalidate_Addr(virtual_page, PAGE as u32);
        Cache_Resume_DCache(data_state);
        Cache_Resume_ICache(instruction_state);
    }
}

//! ESP32-S3 adapter for pinned esp-bootloader-esp-idf0.6.0 APIs.
//! Invoke once after HAL init, BEFORE Psram::new or temporary MMU mappings,
//! with ordinary flash XiP and the sole core0 FlashStorage owner. This module
//! neither writes flash nor reads the OTA selector to identify the running app.
use crate::boot_identity::{Facts, ProbeError, read_mapped_elf};
use esp_bootloader_esp_idf::partitions::{PARTITION_TABLE_MAX_LEN, read_partition_table};
use esp_storage::FlashStorage;
use sha2::{Digest, Sha256};

#[repr(align(4))]
struct Table([u8; PARTITION_TABLE_MAX_LEN]);

#[cold]
#[inline(never)]
pub fn capture_flash_xip_before_psram(flash: &mut FlashStorage<'_>) -> Facts {
    let mut bytes = Table([0; PARTITION_TABLE_MAX_LEN]);
    // `PartitionTable::new` is PRIVATE in0.6.0. The public reader fills the
    // internal-SRAM buffer and validates the partition MD5 by default.
    let mapped = {
        let table = match read_partition_table(flash, &mut bytes.0) {
            Ok(table) => table,
            Err(_) => return Facts::failed(ProbeError::Table),
        };
        match table.booted_partition() {
            Ok(Some(entry)) => entry,
            _ => return Facts::failed(ProbeError::NoMappedApp),
        }
    };
    if mapped.raw_type() != 0 {
        return Facts::failed(ProbeError::NonApp);
    }
    let elf = unsafe { read_mapped_elf(crate::ESP_APP_DESC.app_elf_sha256().as_ptr()) };
    if elf.iter().all(|b| *b == 0) || elf.iter().all(|b| *b == 255) {
        return Facts::failed(ProbeError::EmptyElfHash);
    }
    // Digest actual captured3072bytes, including MD5 entry and padding. This
    // is not a compiled expected-table constant or a caller-selected image.
    let table_sha256: [u8; 32] = Sha256::digest(&bytes.0).into();
    Facts {
        offset: Some(mapped.offset()),
        subtype: Some(mapped.raw_subtype()),
        elf_sha256: Some(elf),
        table_sha256: Some(table_sha256),
        // This marker is a precondition of the audited startup entry point,
        // not a general PSRAM-XiP detector. Do not reuse for other build modes.
        xip_psram: Some(false),
        probe_error: None,
    }
}

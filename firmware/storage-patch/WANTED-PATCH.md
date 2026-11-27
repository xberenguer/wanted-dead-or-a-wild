# Local esp-storage 0.10.0 changes

This private crate copy starts from the installed official `esp-storage` 0.10.0 package. Its upstream revision, licenses, and attribution are recorded in [NOTICE.md](NOTICE.md). Cargo's `[patch.crates-io]` selects this directory only for this project; the installed package and other projects are unchanged.

Compared with the installed package, local code changes are confined to:

- `src/lib.rs`: registers the ESP32-S3-only `read32` and `cache32` modules.
- `src/mmu.rs`: declares the ROM `Cache_Invalidate_Addr` return type as `i32`, matching the added reader's declaration. Existing callers ignore that return value.
- `src/read32.rs`: adds an explicit `0x13`/32-bit-address SPI1 read into aligned internal SRAM. This is the retained conservative probe implementation; the Wanted animation reader uses the cached path below.
- `src/cache32.rs`: adds `read_cached_4b_sram` and its compatibility probe entry point. The routine temporarily maps one flash page and changes the validated SPI0 QIO read profile from `0xeb`/24-bit addresses to `0xec`/32-bit addresses. It restores the previous MMU entry and SPI0 profile before instruction-cache execution resumes. It sends no erase/program/status write, EN4B, EX4B, or bank-register command.
- `src/cache32_profile.rs`: checks supported QIO profiles, internal-SRAM ranges, and 64 KiB page boundaries before the temporary hardware changes.
- `src/cache32_copy.rs`: copies mapped bytes with aligned volatile word reads and byte-safe head/tail handling. The destination supports arbitrary byte alignment.

The cached method requires the `critical-section` feature and an internal-SRAM destination and stack. It rejects unsupported profiles and out-of-bounds requests. The caller must configure `multicore_auto_park()` or otherwise stop the second core, with no competing SPI0/SPI1/MMU or storage-lock owner. Wanted drains panel work before journal writes. Its upper-asset adapter stages reads through a 4 KiB internal-SRAM buffer and copies into PSRAM only after the temporary cache profile has been restored. The panel worker uses SPI2.

The added files began as isolated work probes; their introductory `work-only` comments describe that history. The production integration calls `read_cached_4b_sram` through `firmware/src/vs_assets.rs`. This is a board/profile-specific implementation, not a general 32 MiB flash driver for arbitrary ESP configurations.

Validation includes an isolated device comparison of 512 high-flash cases and 128 PSRAM handoffs before integration, followed by matching full VS-data readback hashes and application checks. The release verification record separates those observations from untested hardware configurations and optical display behavior. Pure profile/chunk/copy tests cover guard conditions and byte handling; successful host tests alone do not establish cache-off hardware safety.

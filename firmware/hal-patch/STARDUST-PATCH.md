# Imported esp-hal 1.2.2 changes

This directory was copied from the installed official `esp-hal` 1.2.2 package. Its preserved `.cargo_vcs_info.json` identifies upstream commit `915465df59aee91b627fe538f0b442e56c7f4fc9`, path `esp-hal`. Attribution and the matching upstream license files are in [NOTICE.md](NOTICE.md).

The local code differs from that installed package in two files:

1. `ld/esp32s3/esp32s3.x`: `.rwdata_dummy` reserves `ABSOLUTE(_rwtext_end) - ORIGIN(vectors_seg)` bytes. This accounts for the complete aliased IRAM span before DRAM `.data`, including alignment. The imported correction originated in an earlier board-support project that diagnosed overlapping IRAM/DRAM load ranges with the installed Xtensa linker. Addresses and memory-proof results from that earlier project are historical and are not current Wanted build evidence.
2. `src/i2s/master/mod.rs`: `TdmConfig::diagnostic_numbers` exposes seven primitive format, bit-width, channel-count, and WS-limit diagnostics. The change is diagnostic; the source note and public getter remain preserved.

The current Wanted build helper, `../../tools/build.py`, runs the configured offline firmware build, converts its ELF with esptool, and asserts that the resulting application is smaller than its `0x110000`-byte slot. It does not perform a separate ELF alias audit, stack-frame audit, or stack-size proof. The current `../.cargo/config.toml` requests a 131,072-byte main stack. The earlier project's `build/memory-proof.json` is not included here.

Current installation, functional checks, and measured performance belong to the Wanted release verification record. Successful compilation or the imported linker correction alone does not establish complete memory or device validation.

# UI candidate build identity review

PASS within read-only scope. The versioned binary, current source, embedded descriptor and actual ELF match the new build receipt. No build, Cargo test, serial/device access or production change was performed.

- App: **1,167,408 bytes**, SHA256 `0c24f2eef0a28ad8deb2bc6d179a84b1d21db04d026f50904d84c94e4c8cbe41`.
- Actual ELF SHA256: `978b60cc893f1d151c6d52ad46d902bfe8302cf542cbc5cdd601ccbdccebb588`.
- Receipt SHA256: `e989c21e81ced64c379b9111e6828d7978c833a8e12f9c54e25591e60f409666`.
- Post-rustfmt `src/render.rs`: `63bae141c9e15782a6fbb2c4c3c088d1d4f4639c3747fe4a9ddab18fab1a559e`.
- Observed Git HEAD: `bd75a41039fc3650522126b8b901b1f9f56cf479`.

All477 source fingerprints match the current files and exact current fingerprint inventory. Both package versions are0.2.8. Independently parsed the ESP32-S3 image header, all segment bounds, XOR checksum, exact image length, appended SHA256 and descriptor: chip9, magic0xabcd5432, version0.2.8, project wanted-waveshare, secure_version0, embedded ELF hash equals the independently hashed actual ELF.

The receipt targets OTA0 at0x200000 with0x570000 capacity. It leaves **4,534,224 bytes** in that slot, but exceeds the old0x110000 Wanted slot by **53,296 bytes**. This is a compiled-only candidate requiring the separately guarded OTA0 migration; this review does not establish installation or native acceptance.

Relative to the historical16505 candidate, build fingerprints change only `src/render.rs` and `src/reel_producer/native.rs`. The latter is an explanatory VS lifecycle comment only, verified from the Git diff. The binary grows112 bytes. The post-rustfmt UI source retains the reviewed ivory bet-control focus,2px dark outline/inset, contextual action hints and ivory/dark menu labels and values. The earlier visual review used pre-rustfmt hash7e4f216d… and remains preserved; this is its refreshed source/build pin, not a relabeling of its raw screenshots.

`work/v028-owner-review/REPORT.json` and `work/v028-integration/build.json` continue to describe the prior app16505ae1… / ELFad8c9d2a… candidate. They are historical and were not modified. The detailed independent checks and paths are in `build-review.json`. No device boot mapping, USB reset survival, audio, frame rate or optical acceptance was observed here.

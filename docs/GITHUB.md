# GitHub, builds and current artifacts

Repository: `xberenguer/wanted-dead-or-a-wild`, private by default. The user requested the initial upload now at the current v0.2.5 development checkpoint; future milestone releases remain every tenth patch version. [Release process](../RELEASE_PROCESS.md)

## Which build is current?

Use [release/current.json](../release/current.json) for current source, installed app/asset hashes, completed checks and pending work. [Changelog](../CHANGELOG.md) explains changes. A build, readback, native test and original-reference acceptance are different states.

**v0.2.5 development preview:** [firmware and release assets](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.5). The version-specific [wanted-waveshare-v0.2.5.bin](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/download/v0.2.5/wanted-waveshare-v0.2.5.bin) is **1,076,320 bytes**, SHA256 `396abab56d820f9549267bd47bbde5f6d652c615360e93a2e09445bf6f2fe5ef`, built from code checkpoint `c694345514754bfa8ed78b197bbd2100e09c5a9b`. Full app readback, native interface/credit/autoplay checks, 343 host tests and 33 standalone tests pass. [Current metadata](../release/current.json) records exact evidence and keeps the code/build checkpoint separate from the publication commit. This is a development image for the verified device layout, not a general first-time installer or full-fidelity game.

The generic local `release/wanted-waveshare.bin` is the preserved **v0.2.4 rollback**, not the current app. Its SHA256 is `12984dbad78d19526146ef2b7cec5b21670e8be51e2614e2064f9c0b00edccd8`. Development images and future GitHub attachments must be selected by their explicit build filename/hash and matching verification record. Do not offer the generic rollback file as “latest”.

The current target is the 32MB-flash Waveshare ESP32-S3-Touch-AMOLED-1.75C. Existing images assume this device's verified custom partition layout and separate base/upper/optional assets. This is not a generic clean-device installer. Flash instructions must list all required image offsets/ABIs and preserve unrelated partitions/save data; never use a full-chip erase as an ordinary update.

## Host build

From the repository root:

```sh
cargo +stable test --locked --all-targets
cargo +stable run --release --bin preview -- base preview.ppm
```

The preview also accepts `duel`, `train`, `dead`, or `menu`. It is the Rust canvas on the host, not a browser player or a device-performance test.

The included workflow uses Node24 for compare-only source fixtures, stable Rust for all host targets, Python for cache-cleanup tests, and standalone button/panel/worker/TE/frame-stream tests. It has read-only permissions and creates no releases. All literal Rust include paths were present in the repository during readiness review. [Host validation workflow and status](https://github.com/xberenguer/wanted-dead-or-a-wild/actions/workflows/host.yml) records checks on pushed commits.

## Firmware portability

The local firmware build is:

```sh
python3 tools/build.py
```

It is **not yet a verified clean-clone build**. Current configuration uses:

| Item | Current dependency | Needed for portable builds |
|---|---|---|
| Rust | Locally installed `roulette-esp` alias | Document/install the exact ESP toolchain revision |
| Linker | Absolute PlatformIO Xtensa GCC path | Configurable installed linker/PATH |
| Crates | Absolute external offline vendor directory | Reproducible vendoring or normal locked registry resolution |
| Conversion | Local Python/esptool defaults | Declared versions and portable overrides |
| Output | Workspace-relative external work directory | Explicit build-output argument |
| Assets/layout | Committed converted packs and this device ABI | Versioned image/partition manifest and guarded installer |

`ESP_PYTHON` and `ESPTOOL_PY` override conversion helpers. The build helper currently runs Cargo offline and assumes the 0x110000-byte app slot. HAL and storage patches are committed with upstream revisions/licenses. Firmware CI and a clean-machine proof remain work to do; host CI does not substitute for them.

## Assets and reproduction

Converted packs are committed, so current host/firmware compilation does not require rebuilding original assets. `tools/pack_assets.py` still points to a local browser cache and workspace references. Some source-replay/regeneration tools likewise need external original resources. This is a separate gap from compiling the committed packs.

A source export without game assets needs an explicit fixture/acquisition strategy: Rust `include_bytes!` tests and embedded resources currently require those files. Do not remove assets and still claim the current test command builds unchanged. [Attribution and asset scope](ATTRIBUTION.md)

## Capture and metadata policy

[Gameplay gallery](GAMEPLAY.md) · [Capture manifest](media/manifest.json)

Use actual framebuffer captures or recorded footage. Keep capture source version, checksums, conversion and whether a state was forced. A forced 25-sticky stress case can show renderer behavior, but it is not a naturally landed result or an odds demonstration. Do not stitch separate outcomes into an alleged recorded sequence.

Local release logs contain machine paths, serial-port names and some device identifiers. These are not credentials, but review/redact unnecessary identifiers before expanding distribution. The readiness scan found no supported private-key/PAT/API-key/Bearer pattern in the tracked snapshot; repeat it after staging the final changes. Backups, build caches and firmware binaries stay outside source history under the current ignore policy. Review nested release directories too: the current binary ignore rule covers top-level `release/*.bin` only.

Current source has no selected project-wide source-code license. Vendored driver licenses and original-game asset ownership remain separate. Private publication is not described as public asset clearance or a grant of a new license to the original materials.

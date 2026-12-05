# GitHub, builds and current artifacts

Repository: `xberenguer/wanted-dead-or-a-wild`. Preserve its existing visibility. The initial v0.2.5 preview was an authorized exception; milestone releases update source, firmware, README, guides, screenshots and animations every tenth patch, starting with v0.2.10. [Release process](../RELEASE_PROCESS.md)

## Which build is current?

Use [release/current.json](../release/current.json) for current source, installed app/asset hashes, completed checks and pending work. [Changelog](../CHANGELOG.md) explains changes. A build, readback, native test and original-reference acceptance are different states.

**v0.2.30 development checkpoint:** [firmware and complete flasher package](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.30). Normal app5,140,096bytes, SHA256 `b37aafd5854ef7b5eb1ae8f340e54cbfebdbe2d7fd99f4a3d866c09805815638`, from production commit `7e1ee29`. It is installed/readback verified on the Waveshare, with two fresh-start checks passed. Full native gameplay, audio, optical and performance acceptance remain pending. [Device evidence](evidence/v0.2.30-device-install/README.md). [Current acceptance](../release/current.json) · [Checkpoint evidence](evidence/v0.2.30-shared-runtime/README.md). The complete14-payload package supports the documented recognized32MB Waveshare bootloader/layouts with backup guards; see [installation](INSTALL.md). Normal win-parent/renderer takeover remains unfinished.

The generic local `release/wanted-waveshare.bin` is the preserved **v0.2.4 rollback**, not the current app. Its SHA256 is `12984dbad78d19526146ef2b7cec5b21670e8be51e2614e2064f9c0b00edccd8`. Development images and future GitHub attachments must be selected by their explicit build filename/hash and matching verification record. Do not offer the generic rollback file as “latest”.

The current target is the 32 MB-flash Waveshare ESP32-S3-Touch-AMOLED-1.75C. Existing images assume this device's verified custom partition layout and separate base/upper/optional assets. The [complete browser package](INSTALL.md) supports reviewed factory, Voxel Flight and Wanted layouts with recognized ESP-IDF bootloaders. It supplies all required asset banks, the generated partition table and the OTA0 selector. Unknown layouts or bootloaders are rejected. Manual app-only updates must preserve the matching assets and layout; never use a full-chip erase as an ordinary update.

## Host build

From the repository root:

```sh
cargo +stable test --locked --all-targets --features rng-self-test
cargo +stable run --release --bin preview -- base preview.ppm
```

The preview also accepts `duel`, `train`, `dead`, or `menu`. It is the Rust canvas on the host, not a browser player or a device-performance test.

The included workflow uses Node24 for compare-only source fixtures, stable Rust for all host targets, Python for cache-cleanup tests, and standalone button/panel/worker/TE/frame-stream tests. It has read-only permissions and creates no releases. All literal Rust include paths were present in the repository during readiness review. [Host validation workflow and status](https://github.com/xberenguer/wanted-dead-or-a-wild/actions/workflows/host.yml) records checks on pushed commits.

## Firmware portability

The local firmware build is:

```sh
python3 tools/build.py --app-slot ota0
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

The output is `release/wanted-waveshare-v<version>.bin` with a matching `.build.json` receipt. The generic recovery image is never overwritten. Existing differing versioned images require `--replace`; keep installed/rollback copies before replacing a development candidate. The helper checks both package versions, source/patch/asset fingerprints before and after compilation, and the explicitly selected partition capacity before promoting output. `--app-slot ota0` permits the larger legacy partition's capacity for a **separate guarded migration**; it does not install, change the partition table or establish that the image is booted there. The helper's legacy default is `ota1`, with a0x110000-byte capacity; v0.2.10 requires explicit`--app-slot ota0`. This is a build capacity check, never a flash command.

`ESP_PYTHON` and `ESPTOOL_PY` override conversion helpers; `CARGO_TARGET_DIR` overrides the SDK cache. Cargo runs offline with the lockfile. HAL and storage patches are committed with upstream revisions/licenses. Firmware CI and a clean-machine proof remain work to do; host CI does not substitute for them.

## Assets and reproduction

Converted packs are committed, so current host/firmware compilation does not require rebuilding original assets. `tools/pack_assets.py` still points to a local browser cache and workspace references. Some source-replay/regeneration tools likewise need external original resources. This is a separate gap from compiling the committed packs.

A source export without game assets needs an explicit fixture/acquisition strategy: Rust `include_bytes!` tests and embedded resources currently require those files. Do not remove assets and still claim the current test command builds unchanged. [Attribution and asset scope](ATTRIBUTION.md)

## Gameplay animations

The README embeds the guaranteed GitHub-compatible GIF format: [normal paid spins](media/host-paid-spins.gif), [Duel at Dawn](media/host-duel-at-dawn.gif), [Train sticky Wilds](media/host-train-sticky-wilds.gif) [Dead Man's Hand/Showdown](media/host-dead-mans-hand.gif), and [bonus return](media/host-bonus-return.gif). They are actual same-core host recordings,352×352, silent, with exact 12/22/18/21/4.2 second source durations and no speedup. Each GIF must remain below 10 MiB; exact encoded sizes and durations are recorded in the manifest.

[animations.json](media/animations.json) is separate from the native PNG manifest. It pins GIF and trace hashes, the unchanged native-build reference, production/recorder source, committed assets, seeded input flow, real stake/buy debits, frame counts and encoder settings. The native-build hash is a source-reference identity; it does not claim these host frames came from the physical binary. [Run the recorder](media/recorder/README.md)

No raw frame bank is committed or needed. Future recording updates should rerun the tool and verification rather than assembling a sequence from stills or relabelling old clips. Retain source-clock timing, disclose excerpt windows, and distinguish animated host examples from measured native performance.

## Capture and metadata policy

[Gameplay gallery](GAMEPLAY.md) · [Capture manifest](media/manifest.json)

Use actual framebuffer captures or recorded footage. Keep capture source version, checksums, conversion and whether a state was forced. A forced 25-sticky stress case can show renderer behavior, but it is not a naturally landed result or an odds demonstration. Do not stitch separate outcomes into an alleged recorded sequence.

Local release logs contain machine paths, serial-port names and some device identifiers. These are not credentials, but review/redact unnecessary identifiers before expanding distribution. The readiness scan found no supported private-key/PAT/API-key/Bearer pattern in the tracked snapshot; repeat it after staging the final changes. Backups, build caches and firmware binaries stay outside source history under the current ignore policy. Review nested release directories too: the current binary ignore rule covers top-level `release/*.bin` only.

Current source has no selected project-wide source-code license. Vendored driver licenses and original-game asset ownership remain separate. Repository visibility does not establish asset clearance or grant a new license to the original materials.

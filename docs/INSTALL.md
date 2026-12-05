# Install Wanted on a Waveshare

[Open the browser flasher](https://xn--sg8hhb.ws/flasher/?project=wanted-dead-or-a-wild&device=waveshare175c)

Use a **Waveshare ESP32-S3-Touch-AMOLED-1.75C** with **32 MB flash**, a USB data cable, and desktop Chrome or Edge. The installer delivers the development build. Gameplay, hardware performance, and reference fidelity are covered separately in the [release evidence](../release/current.json).

## Install over USB

1. Connect the Waveshare. Choose **Wanted Dead or a Wild** and open its installer.
2. Click **Install firmware** and select the Waveshare’s USB port. If the browser cannot see it, hold **BOOT** while reconnecting or resetting the board, then release **BOOT**.
3. Save the offered recovery backup before replacing another project or changing the partition layout. Keep the cable connected through verification and restart.
4. Press the large button at the overview screen to open the reels. A new session starts with zero play credits. See the [controls and walkthrough](../README.md).

The flasher checks the device and current layout before writing. If it reports an unsupported layout, stop there and keep the existing firmware. The installer also checks for a recognized Waveshare ESP-IDF bootloader and rejects encrypted or secure-boot devices.

## First install and updates

The first install writes the application, the asset banks, the matching partition table, and the OTA0 boot selector. It can replace the firmware in the enlarged application slot and existing data in sectors used by the new asset banks. The installer can back up the affected sectors before writing. Store a recovery file locally if you may want to restore the previous installation. For a layout migration, the backup also includes the future Wanted settings area for restore only. Installation does not write it.

The 64 KiB `wantedstore` partition at `0xd60000` is outside all installer write ranges. Wanted starts a fresh play session on every boot. Compatible settings recovered from a CRC-valid record are retained, including the saved volume. The first install uses the defaults if the partition has no valid compatible record. The installer also leaves the bootloader, NVS and calibration outside its install write ranges. Seeder, Stopwatch and Blackjack can be installed afterward through the same flasher, which restores their factory layout and retains the private Blackjack journals and Wanted graphics banks.

## Verify or rebuild the package

The release has a `flasher-release.json` manifest and `FLASHER-SHA256SUMS` alongside its original application download. The manifest identifies the release-record commit, the production compiler-input commit, the build receipt, and all 14 payload sizes, offsets, and hashes.

To recreate the v0.2.20 installer bundle, use the project checkout with full history and its exact release application binary. Put `wanted-waveshare-v0.2.20.bin` in `release/`, or pass its path with `--app`.

```sh
python3 tools/package_flasher.py --tag-commit "$(git rev-parse 'v0.2.20^{commit}')"
cd release/flasher-v0.2.20
shasum -a 256 -c FLASHER-SHA256SUMS
```

Packaging checks the committed source fingerprints and all assets, builds the ESP-IDF partition sector from the recorded CSV, and generates an OTA selector for slot zero. It builds files locally without connecting to USB. The current v0.2.30 app is installed/readback verified on the existing Waveshare, with two fresh-start checks. All11 installed asset payloads already matched the release; only the app was rewritten. [Current device evidence](evidence/v0.2.30-device-install/README.md). Full native gameplay/performance/audio acceptance and a physical first-install test remain pending.

# v0.2.10 — development preview

Offline Rust port for the Waveshare ESP32-S3-Touch-AMOLED-1.75C. Full-fidelity recreation remains unfinished.

- Full credit editor at boot. The first large-button press immediately increments the highlighted digit, without resizing or a redundant opening press. Insert adds simulated credits once and does not spin.
- Small version label in Menu. Large raises volume, small lowers it, small-hold goes back. Default10%; saved levels and mute survive reboot without a forced startup cap.1% steps through 10%, then 10% steps. The checked device is left at 10%, sound on/music off.
- Native AES-256 CTR-DRBG outcome service with fresh per-action entropy, transactional outcome failures and default primitive known-answer preflight. Forced-outcome/fault diagnostics are disabled in this normal image. Independent physical entropy qualification/certification and original odds parity are not established.
- Source-backed Base/Train reel ownership and VS callback/reset/next-spin work, retained rendering, preference-only persistence and clearer menu/buy focus. Feature-transition ownership gaps remain.
- README, feature guide and versioned native gallery updated. Four silent host GIFs show paid spins 12 s, Duel22 s, Train20 s and Dead Man's Hand/Showdown21 s. They are genuine continuous simulator recordings with disclosed seed/timing; they do not measure device FPS.

## Verification

**478 host tests /70 executables**,40 standalone firmware-module checks and separate source/tool/crypto sanitizer checks pass. The1,220,016-byte image has full staged-envelope readback and two fresh mapped-slot/ELF nonce proofs. No partition table, selector, asset or host journal writes occur in this app update. Protected full spans use native MD5 against prior raw/SHA256-verified backups; this is not a fresh whole-flash SHA256 read.

Native checks cover the actual cryptographic paid-spin path, disabled diagnostics, first credit-entry press, volume directions, hold-back and fresh-zero reboot at 10%. Both initial credit frames match 217,156 host pixels each; five menu/volume panels match 92,480 pixels each. These are framebuffer comparisons, not original GPU or optical/audio acceptance.

Earlier QA2 checks continued all three purchased features through the next paid Base spin. Its127-interval VS subset averaged 27.86 FPS, below target; Duel/Dead used the known unsupported ownership fallback. These observations retain their QA2 build identity and were not repeated across all features in the final normal image.

App SHA256: `f3279996e21a3e4ce8970b0ea80168a9cc82272685d385f8901e3e070527877d`.
Production source: `40912f058e3bf75736806387a473e84790cf66a9`. Exact asset/build/evidence hashes are in`current.json` and the build receipt.

## Limits and installation

The original weighted reel strips/server probabilities are unavailable. The provisional audit measured Base104.7073% and Train/Duel/Dead buy returns 14.3139%/56.5300%/202.0446%; these are simulator measurements, not original RTP. Ordinary-win/countup choreography, bonus/startup cinematics, Train scenery, lighting, wider sound synchronization and consistent 30 FPS remain unfinished.

The attached app requires the documented 32 MB custom layout, matching asset banks and an enlarged **OTA0 at`0x200000`** with capacity`0x570000`. It does not fit the old OTA1 app slot. This release is **not a clean-device installer**. Do not use full-chip erase as an ordinary update. The generic local`wanted-waveshare.bin` is the historical v0.2.4 rollback, not this release.

[Gameplay, captures and controls](https://github.com/xberenguer/wanted-dead-or-a-wild/blob/v0.2.10/docs/GAMEPLAY.md) · [Build/install scope](https://github.com/xberenguer/wanted-dead-or-a-wild/blob/v0.2.10/docs/GITHUB.md).

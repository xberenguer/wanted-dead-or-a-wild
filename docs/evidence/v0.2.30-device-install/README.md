# v0.2.30 installation and fresh-boot checks — 2026-12-05

Installed the exact published v0.2.30 app (SHA-256
`b37aafd5854ef7b5eb1ae8f340e54cbfebdbe2d7fd99f4a3d866c09805815638`)
over the identified Waveshare's v0.2.18 app at OTA0 `0x200000`. The full
programmed envelope has literal ROM readback equality. All11 external asset
payloads already matched30 and were left in place. The OTA0 selector was already
correct. No asset, selector, partition-table, NVS, journal, factory or rollback
write was issued. The journal/table also matched immediately before boot.

A complete32MiB recovery backup and original app envelope are retained privately
on the Mac, outside Git and release attachments. Their hashes are in the
preflight/plan; no backup or saved session is loaded during normal startup.
An initial read attempt was refused because its output was outside the guarded
private-run directory; no write occurred. The corrected physical backup then
completed. Offline table validation was corrected to pass its entire4096-byte
sector rather than only3072 content bytes, without rereading flash or writing it.
The existing same-open-MAC transport and app-only write allowlist were retained.

Two separate resets each produced a fresh mapped capability, a new nonce proof
for the exact ELF/table/OTA0 mapping, and native AES/DRBG known-answer success.
Both reported Splash/Base/Ready, credits0, history0, remaining0 and autoplay0;
reel ownership was usable with zero faults and startup error counters were0.
Saved volume100%, sound on, music off and $1 bet were retained.10% remains the
factory default, not an override of a saved setting. The final state is the
second fresh Splash; no wagers or test features were started.

[Installation/readback record](install.json) · [Boot-check scope](native-checks.json)
· [Raw native boot log](native-boot.log) · [Asset/backup preflight](preflight.json).

These are installation and boot checks. They do not establish normal gameplay,
all menu/bonus flows, physical audio/appearance, original-reference fidelity,
or sustained30FPS. The original compiled-preview qualification at publication
remains historical evidence; the latest-device pointer records this later
installation separately. Unreleased callback work is not part of this image.

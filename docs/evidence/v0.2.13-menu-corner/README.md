# v0.2.13 menu-corner update

The version is a small muted label in the menu’s upper-right corner, alongside
the heading. Its separate footer row is clear. All menu actions and hints keep
their existing layout. [Host preview](host-menu-corner.png),
[native first page](menu-page-0.png), [second page](menu-page-7.png),
[third page](menu-page-14.png).

All **541 host tests across 84 executables** pass, including 54 full/compact
screen comparisons that preserve every pixel outside the permitted utility-text
regions. All **40 fresh standalone firmware-helper tests** and nine updater
refusal tests pass. [Host results](host-checks.json), [log](host-tests.log),
[standalone](standalone-checks.json), [updater](updater-tests.log).

The normal app was flashed to the identity-matched Waveshare’s OTA0. Complete
app-envelope readback, all protected-region checks and two independent fresh
mapped-ELF/nonce boot proofs pass. No selector, asset or host journal writes were
made. [Installation](install.json), [build](firmware-build.log),
[committed source](compiled-source.json).

Native checks open the menu from fresh-zero startup with the physical hold
button equivalent, navigate all three pages and match 4,145 pixels per captured
frame against the host in the changed corner/footer regions. Saved audio and
stake preferences remain unchanged; no credits are inserted or spins played.
The device is left in the unfunded first menu page. [Native checks](native-checks.json),
[serial log](serial.log). These are framebuffer checks, not optical/FPS acceptance.

The audited local RTP model is unchanged from installed v0.2.12. Its 115-million
transaction estimates remain below 100% for Base and all three buys; the original
proprietary odds have not been recovered. The new payline cancellation actors
remain source integration and are not yet wired into the native Game gate.
Full feature gameplay was previously checked on v0.2.12, not rerun as a new
all-feature v0.2.13 native acceptance test.

Known completed Cargo caches were removed after preserving current v0.2.13 and
rollback v0.2.12 app/ELF pairs, the focused tests and prior complete host archive.
Raw references and recovery bytes remain available. No GitHub publication is
performed at this local checkpoint; the next scheduled one remains v0.2.20.

# Native captures and host recordings

The 24 PNG files are real device framebuffer captures. `manifest.json` retains each capture's build, sequence, raw CRC/SHA, PNG hash, conversion and scope.

Nine current **c4d5866b** frames show the corrected four-zero startup/header, credit entry, Insert/Cancel focus, zero rejection, two amounts ready to insert, the funded Base game and a real paid spin. Every full 434,312-byte raw frame passed source CRC/SHA. The PNGs use exact 5/6/5 bit replication with no resize, crop, mask or scene editing; reopening the PNGs recovers every original RGB565 word. Five full UI frames additionally match 217,156 host-reference pixels each. The paid spin preserves 942 original green title pixels; the HUD/badge proof matches 9,797 reference pixels.

Six earlier c89 credit captures and six earlier title/card captures retain their checkpoint identities. The replaced 396abab5 nine-frame set is recorded in manifest history at commit 894739f; its PNGs are not duplicated here. The source-fit Duel PNG is static. The historical VS image is diagnostic; a natural occurrence is not established. The 25-sticky image is a forced stress test.

None of these pictures is optical photography, a video, or proof of original odds, GPU identity or a frame-rate minimum. [Gameplay gallery](../GAMEPLAY.md) · [Current build](../../release/current.json) · [Per-capture manifest](manifest.json)

## Animated host recordings

The three GIFs are **host gameplay recordings**, not device captures. [animations.json](animations.json) and [the recorder guide](recorder/README.md) record their separate origin. They use unchanged Rust gameplay/native VS/sticky render adapters, real seeded spins and buys after genuine credit entry, 30 FPS source timing, 352×352 downscale and a 255-color no-dither GIF palette. Their exact 12/22/20 second durations are verified from encoded frame delays. They are silent and do not measure native FPS or demonstrate original odds.

The native PNG manifest remains separate and unchanged by animation recording.

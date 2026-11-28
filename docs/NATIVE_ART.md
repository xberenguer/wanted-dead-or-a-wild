# Real artwork sampler

`symbol_scene::art::Image` connects original atlas addresses to actual current
native image bytes. Static constructors use the matching asset; regular frames
are decoded from the explicit current catalog Tile; sticky frames retain and
check their selected pack ordinal, including checked cache restoration. No
elapsed-time guessing, animation advance or substitute art occurs in sampling.
Cache owners still associate restored bytes with the supplied index; the
retained ordinal is not an asset hash.

Atlas UV first becomes an original untrimmed canvas coordinate using the real
region/offset. The existing declared pixel projection then maps it into the
64-pixel static or 96-pixel animation canvas. Both use the same source scale.
Lookup is nearest on pre-filtered native bytes; outside the stored canvas is
transparent. Binary-key images expose their existing binary alpha; RGB565A8
sticky images retain the real stored alpha. This is not original GPU filtering.

The old runtime static map contained 17 images. The original catalog has 21.
Four distinct `DEAD_2`–`DEAD_5` variants now have a separate 32,768-byte readonly payload,
verified against their original atlas projection and existing PNGs. Source names
and native Game numbers remain distinct: native BLANK 16 must not become catalog
`DEAD_1`. No server-symbol mapping, outcome probabilities or new Game behavior is
inferred from these artwork additions.

Six new tests cover all 629 images with 10,064 independent coordinate/pixel
samples, 75 partial-alpha samples across every sticky frame, explicit errors,
ordinal/cache checks and actual retained Scene → Camera Packet → UV → shader
fetches over 22 animation definitions / 1,408 controlled updates. All 617 host tests
across 102 executables pass; no_std ESP32-S3 codegen passes with warnings denied.

The borrowed Image is 40 target bytes; checked Frame is 24. The three target sample
wrapper entry frames are 112 bytes each. Caller-owned regular RGB565 scratch is
18,432 bytes, sticky RGB565A8 scratch 27,648. No persistent scene arena is added;
full stack/runtime allocation and linked-image size still need native admission.
The new payload size is not a measured final firmware size change.

The existing static 64 crop was audited against a fresh original-atlas projection:
all 21 retain every pixel with alpha>=90, the current conversion threshold. This
does not prove preservation of all original partial-alpha detail. Palette and
RGB565 loss, binary alpha, projection pre-filtering and packed-image sampling
remain explicit hardware conversions. Original GPU precision/filter/LOD and
pixel identity are not established.

At this artwork checkpoint, triangle coverage and perspective interpolation
were still unfinished. The subsequent [software raster checkpoint](TRIANGLE_RASTER.md)
adds those stages and explicit RGB565 color storage. Full stencil/depth pass
ownership, complete scene/Game integration and physical 30 FPS remain open.
No new app SDK build, flash or GitHub push occurred. Last verified native build
is normal v0.2.14; public preview remains v0.2.10.

[Independent reference](../tests/fixtures/native_art/README.md) ·
[Validation and target evidence](evidence/v0.2.14-native-art/README.md).

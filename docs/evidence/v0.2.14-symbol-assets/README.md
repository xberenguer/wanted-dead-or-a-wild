# v0.2.14 original symbol assets

Four pinned original atlas/texture pairs add 168 frames: WILD, FS_TRAIN, FS_DUEL
and FS_DEAD, each 42 frames at 35 FPS. [Downloads/hashes](downloads.json),
[transcode log](transcode.log), [byte-identical regeneration](pack-compare.json).
The regular pack now has 14 sequences /583 authored frames and is 1,027,116 bytes.
Existing 415 low/high frames retain their payload bytes and decoded checksums.
The current metadata replaces the obsolete64-pixel pack description.

The conversion preserves the existing 96-pixel palette/RGB565/alpha-threshold 90
format; it is not original GPU or alpha8 identity. [Catalog/pipeline contract](../../SYMBOL_CATALOG.md).
The fallback now has a real awarded-WILD sequence. The packed bonus-symbol frames
do not alone activate every original scatter-landing or transition callback.

The [literal constructor capture](catalog-replay.json) yields 22 tile definitions
over 15 atlas sequences (including the pre-existing sticky pack), plus ten separate
Spine names. [Generation check](catalog-generation.json),
[verbatim source checks](source-functions.json),
[fixture contract](../../../tests/fixtures/symbol_catalog/README.md).
Shared data and distinct mutable descriptors are preserved. Native indexed-frame
keys are an explicit binding; original loader allocation/aliasing of duplicate
atlas regions is not proven here. Full material/scene and Spine playback remain
separate work.

![Host inspection of original packed frames](original-frame-contact.png)

[Animated host asset inspection](original-symbol-assets.gif) is not gameplay or
physical frame-rate footage. [Capture settings and hashes](inspection-media.json).
The decoded art was visually inspected for all four symbol families.

[All 572 host tests /95 executables pass](host-checks.json), including 168 new frame
checksums and all 415 old ones. [Full log](host-all-targets.log),
[focused log](focused-tests.log). [43 standalone helper tests pass](standalone-checks.log).
The [local model audit is unchanged](math-model-unchanged.json).

The normal v0.2.14 image is 1,552,224 bytes, SHA-256
`2f01e0289b67ca8768556717e11d687d5a64ac4081f9b81402bcd7d115a52c88`;
ELF SHA-256 is
`e6ee73ef6f708cbd66dd107adadcf4bf48e5eb9adcca44e2531db2a7b18c1421`.
[Build](firmware-build.log). It keeps the default primitive RNG self-test and
does not enable diagnostic features.

[Installation](install.json) verifies the matched Waveshare identity, complete
1,572,864-byte app envelope, protected-region native MD5 comparisons against
retained raw/SHA snapshots, and two fresh mapped-ELF nonce proofs. No selector
or asset-region writes occurred. [Install log](install.log).
[Menu checks](native-menu-checks.json) match all three native version/footer
regions against the v0.2.14 host; these are framebuffer checks, not optical tests.

![Native v0.2.14 menu framebuffer](menu-page-0.png)

[Generated native feature checks](native-feature-checks.json) exercise actual
public UI buys at a $1 stake: Train $80, Duel $200 and Dead $400 in simulated credits.
All continue through their features and automatic next paid Base spin with
infinite autoplay enabled, usable retained ownership, faults 0 and audio underruns 0.
Dead reaches Showdown and its summary. [Run log](native-feature-run.log),
[raw serial log](native-feature-serial.log).

Partial-transfer counter deltas in this run:

| Case | Partial-motion intervals | Mean FPS | VS subset mean FPS |
| --- | ---: | ---: | ---: |
| Train |983 |23.11 |— |
| Duel |1,893 |30.62 |26.40 over 728 intervals |
| Dead/Showdown |577 |34.85 |— |

These exclude transitions/full frames and do not establish optical, minimum or
all-scene performance. The 30 FPS target remains open, especially Train and VS.
Temporary 1% QA volume is restored to the saved 10% via actual UI; a fresh mapped
boot verifies sound on, music off, zero credits, no autoplay and $1 stake.
The device is left at Startup. No permanent QA volume cap is present.

Current, prior and rollback firmware plus the latest existing complete host
archive and four focused executables were [preserved and hash-verified](preserved-artifacts.json).
Completed Cargo caches were [removed](cache-cleanup.json), reclaiming 2,703,360,000
filesystem bytes and leaving 9,461,760,000 free at that check. Original assets,
decoded reference inputs, source and reports remain.

The full source-timed parent/renderer/Game connection, concrete drawing scene,
remaining effects/cinematics/audio and original server math are not established
by this asset update. [Current source fingerprints](checked-inputs.json) and
[compiled source identity](compiled-source.json) distinguish this image from
unwired library work. No GitHub upload was made; the next checkpoint is v0.2.20.

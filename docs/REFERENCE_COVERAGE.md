# Reference coverage

The target is the complete game presentation and behavior, rather than a fixed number of updates. This record distinguishes implemented reference material from remaining work. It must be updated as comparisons and device tests establish results.

| Area | Current evidence and remaining work |
| --- | --- |
| Cabinet and reel backdrop | Original artwork for all four modes. Complete opaque outlines fitted to the circle. |
| Static symbols | Original trim canvases and source-based projection. RGB565 raster conversion differs from the original GPU. |
| Regular win animation | All 415 source frames and original 35 FPS timeline retained. Additional original presentation filters and sequencing still need comparison. |
| Reel movement | Original normal/turbo curves, speed, stagger, and bounce. Offline readiness timing remains an explicit local policy. |
| VS presentation | v0.2.4 integrates all ten original row/side body variants, genuine numeric layers, full-grid overscan, source transforms/color/blending/order, sequential choreography, held poses and cleanup fade. Independent production-API tests cover all 1,300 body blocks, 1,640 samples, 26 textures and 80 numeric composites. Programmatic device checks pass: normal/Turbo/five-VS averages31.74/31.58/31.38FPS; worst100.382ms. Optical/reference acceptance remains open. |
| Train | Rules implemented; original25-frame30FPS sticky WILD art, clock and sound are integrated in v0.2.5 development. The persistent animated train car body and moving rails, plus introduction/exit choreography and focus layers, remain. The original Train reel overlay has no Base wooden frame; adding one would contradict the source. |
| Duel | Rules and original VS presentation/choreography are integrated in source. Introduction, other feature cinematics and completion presentation remain incomplete; normal/Turbo/five-VS and controlled restart checks pass; broader feature presentation remains unfinished. |
| Dead Man's Hand | Rules implemented; original card collection, counter panels, bullets, focus/glow, showdown, and completion presentation remain. |
| Win tiers | Original countup controller, formatting and both lossless font atlases are source-verified; font flash payload is installed/read back. Complete gameplay countup orchestration, mascot, explosion, splatter and fountain playback remain. |
| Audio | 38 original clips converted; cue queue and mixer implemented. v0.2.4 integrates VS cues, delays, cancellation and cleanup. Physical acceptance, remaining music layers, transitions, pitch, ducking and full-game synchronization still need reference/device checks. |
| HUD | Original HacksawUI faces, menu glyph, colors, monetary formatting, feature totals and counters. v0.2.3 is installed with user-authorized 16px amounts, 9px labels, adaptive fields and separate FREE SPINS badge; host checks passed and further user visual feedback remains open. |
| Menus and interaction | Right navigates and left selects in the Menu. The installed v0.2.3 Volume editor opens unchanged, then uses left tap/hold to lower 1%, right tap to raise 1%, and right hold to return unchanged. Device checks preserved the user's 1% setting. Broader original-menu styling and comparison remain. |
| Persistence | Versioned, CRC-protected journal implemented. v0.2.4 preserves VS rows/sides/action progress/speed with compatible migration and boundary checkpoints; startup rebase/retry handling is integrated. Controlled USB hard-reset entry/settings/award checks pass without another stake or duplicate payout; brownout/power-loss endurance and longer runs remain. |
| Original mathematics | Proprietary probabilities and reel weights are unavailable. Current weights are provisional; original RTP is not established. |
| Display behavior | Software strip cuts corrected. v0.2.3 measured 32 startup TE cycles, averaging 16.876 ms; TE was then disabled. v0.2.4 source uses one-window RAMWRC streaming with two 4 KB SRAM DMA buffers and exact copy/mask optimizations; host checks and device cadence checks pass; heavy numeric poses/cache boundaries retain100ms peaks and optical acceptance remains pending. Physical tearing is not established as fixed. |

The VS body uses 35 FPS palette/RGB565 samples with binary alpha. Numeric layers use RGB565+A8 textures and quantized affine metadata. Independent checks establish source-derived data and behavior within these conversions, not original GPU pixel identity. The offline generator uses provisional outcome weights and one VS action per column in local left-to-right order; original server action order is unknown.

The installed VS header/body/metadata/glyphs and matching partition table were independently read back and verified. The final app update also passed SHA readback. See [release/verification-v0.2.4.json](../release/verification-v0.2.4.json) for measured conditions, sample counts and limits. Zero software audio underruns and framebuffer captures do not establish physical sound quality or optical tearing.

The source audit now identifies genuine green distressed paylines, a25-frame30FPS pale-green sticky glow, non-looping normal win tiles, distinct Turbo flash behavior, and original serial/summarized/idle sequencing. The v0.2.5 sticky glow is active and its unmatched gold border is removed. Ordinary gold win blinks/solid lines remain a fallback until the complete retained win backend is connected. The original feature UI has separate per-spin WIN and cumulative TOTAL WIN; the compact native TOTAL WIN corresponds to the latter. v0.2.5 now retains the whole round WIN on return to Base, without duplicate credit settlement. Full server-supplied bet levels and ordered reel-strip arrays remain unavailable.

## Background, color, and lighting

These behaviors are confirmed in official client version 1.75.1. They are tracked work, not claims that all have been implemented:

- Persistent 10-second background brightness modulation, retained when the background texture changes.
- Reel anticipation dimming and restoration over 0.8 seconds.
- Symbol dimming, restoration, attention flashes, and win-specific scaling, with distinct normal/turbo timings.
- Win-tier ambient dimming and state-dependent restoration delays.
- One-second feature background overlay fades, followed by the original mode-specific reveal.
- Train splash, scene blackout, rails fade, moving train, shaking changes, and delayed reel reveal.
- Dead Man's Hand focus/glow, showdown ambient changes, and cabinet/reel pulse.
- Feature-result dimming, cabinet/reel fade-out, and the fade to base-game artwork.

Original focus-layer colors and parameters are known. Its animated shader pattern is still encoded; an invented replacement does not count as a match. The full source audit is retained in the development workspace with source hashes and offsets.

The first 25 roadmap entries are only the initial planning window. Any uncovered behavior extends the roadmap; it does not get omitted to meet a version count.

The v0.2.3 Dead counters use the genuine original atlas glyphs and fitted Sancreek label artwork at source-derived world positions. Their independent RGB565 fixtures also verify clearing long values and preserving the central logo.

The v0.2.5 sticky test cases measured39.59FPS for1glow and21.74FPS for25glows at1%volume/music enabled, with zero software audio underruns or FX/clock errors. Full retained presentation and a consistent30FPS heavy-effects rate are unfinished. Host fixtures and framebuffer captures establish declared CPU conversions; physical/reference comparison remains separate.

The Train scene audit confirms all217,156 pixels of the static bank against official artwork, with no clipped opaque overlay pixels. The original carriage and moving-rails actors persist into free-spin gameplay and still need integration; see [the source audit](../assets/train-scene-audit.json).

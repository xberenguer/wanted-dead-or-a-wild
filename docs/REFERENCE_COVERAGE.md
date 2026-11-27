# Reference coverage

The target is the complete game presentation and behavior, rather than a fixed number of updates. This record distinguishes implemented reference material from remaining work. It must be updated as comparisons and device tests establish results.

| Area | Current evidence and remaining work |
| --- | --- |
| Cabinet and reel backdrop | Original artwork for all four modes. Complete opaque outlines fitted to the circle. |
| Static symbols | Original trim canvases and source-based projection. RGB565 raster conversion differs from the original GPU. |
| Regular win animation | All 415 source frames and original 35 FPS timeline retained. Additional original presentation filters and sequencing still need comparison. |
| Reel movement | Original normal/turbo curves, speed, stagger, and bounce. Offline readiness timing remains an explicit local policy. |
| VS presentation | Full original body animation, overscan, and numeric attachment data prepared and independently checked. Device integration remains pending. |
| Train | Rules implemented; original train, rails, introduction, sticky-wild presentation, and exit choreography remain to be integrated. |
| Duel | Rules implemented; introduction, full original VS presentation, and completion choreography remain. |
| Dead Man's Hand | Rules implemented; original card collection, counter panels, bullets, focus/glow, showdown, and completion presentation remain. |
| Win tiers | Original count-up, mascot, explosion, splatter, and fountain layers need complete sequencing and playback. |
| Audio | 38 original clips converted; cue queue and mixer implemented. Remaining music layers, transitions, pitch, ducking, and exact synchronization need reference/device checks. |
| HUD | Original HacksawUI faces, menu glyph, colors, monetary formatting, feature totals, and counters. The v0.2.3 source uses 16px bold amounts, 9px labels, adaptive fields, and a separate FREE SPINS badge as user-authorized readability changes. Targeted host checks passed; physical acceptance remains pending. |
| Menus and interaction | Right navigates and left selects in the Menu. The v0.2.3 Volume editor opens unchanged, then uses left tap/hold to lower 1%, right tap to raise 1%, and right hold to return unchanged. Its large percentage and directional behavior have host coverage; device checking and broader original-menu comparison remain. |
| Persistence | Versioned, CRC-protected journal implemented. Broader interrupted-phase and long-run tests remain. |
| Original mathematics | Proprietary probabilities and reel weights are unavailable. Current weights are provisional; original RTP is not established. |
| Display behavior | Continuous-strip software cuts corrected. Physical tearing and TE timing still need device measurement. |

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

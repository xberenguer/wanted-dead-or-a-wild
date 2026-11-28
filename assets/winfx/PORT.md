# Original-art win presentation modules

This pack and the new `src/win_assets.rs` / `src/win_presentation.rs` modules are source-backed components. Exporting them does not select a presentation, change a payout, draw a line, start a clock, alter saves, or flash a device. Renderer/game/firmware orchestration and device validation are owned by the root integration. At the handoff, full serial/summarized/count-up/idle orchestration and the source timer adapter remain unimplemented by these modules. No VS baseline, existing asset bank, version or release metadata was changed by this port.

## Artwork and arenas

The original client is Wanted Dead or a Wild1.75.1. Source bundle SHA256: `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`. Canonical layout SHA256: `381b2f317ac7cba0f0c53c08f4766233a2e2cab5858b10e62a28f5da9ea38d8f`.

| Payload | Bytes | Contents |
| --- | ---: | --- |
| `sticky.bin` | 245,864 | 25 genuine projected96×96 RGB565A8 frames; source350×350 canvas,30FPS |
| `winline.bin` | 28,896 | Genuine709×34 distressed green texture, compressed one native row at a time |
| Total | 274,760 | Remains in flash; not automatically copied into the immutable asset/audio slice |

The frozen `metadata.json` SHA256 is `13ec5775ba7b7d92a41549fd368e740445848c2918d621c9302118954c820b85`. Pack and source/fixture hashes are recorded in `provenance.json`. `validation.json` is the historical prototype proof; its old work paths are provenance notes, not build/runtime dependencies.

Caller-owned arenas:

| Arena | Bytes |
| --- | ---: |
| Sticky dictionary | 13,479 |
| One decoded sticky RLE frame | 13,488 |
| Shared compressed staging | 10,574 |
| Two native line rows | 4,254 |
| Total with two-row line cache | **41,795** |
| Eight native line rows instead | 17,016 |
| Total with eight-row line cache | **54,557** |

These are raw data bytes before allocator alignment, metadata, clocks or an outer header. A second optional sticky RLE cache adds13,488bytes. Neither player allocates. Hardware readers must stage any cache-suspended flash reads through appropriate SRAM and restore caches before touching PSRAM; that is the firmware adapter's responsibility.

`win_assets::ReadAt` is the production `body_player::ReadAt` (u32 pack-relative offsets); the player reuses the production checked LZ4 decoder. Each `Player` owns a lightweight reader for its own bounded flash view. Give sticky and line players separate reader views, serialize device reads, and do not alias mutable data arenas. Source player code embeds no payload with include_bytes. Test binaries embed fixtures only.

## Raster API

```rust
Player::open(reader, &mut dictionary) -> Result<Player, Error>
player.decode(index, &mut compressed, &mut decoded) -> Result<Frame, Error>
player.decoded_len(index) -> Option<usize>
player.decoded_frame(index, &decoded[..exact_len]) -> Result<Frame, Error>
player.reader() -> &R
```

`decoded_frame` revalidates the exact decoded length and RLE shape without flash or decompression. The caller must keep the correct cached frame index with those bytes. Its ephemeral view avoids self-referential cache structures. `reader()` permits read-only access to a counting adapter. In the line pack, payload offsets begin at472; a successful row-cache miss performs one compressed payload read, distinct from header/table reads.

For sticky art, call `Frame::draw(dst,stride,height,sticky_origin(column,row),GRID,opacity)`. Clip to the overall grid, not an individual61×55cell. The authentic canvas is approximately75.817×75.195 physical pixels inside the96px cache canvas, with origin delta−17,−21 and shared target anchor31,27.

WILD_STICKY is `overlay=false` and already includes the WILD artwork. Once its source clock returns a frame, suppress that cell's ordinary static WILD and paint the genuine frame over the cabinet/reel backdrop. Before delayed playback starts, keep the existing static tile. Drawing the static WILD again beneath the animated frame changes partially transparent edges.

For future source-directed paylines, `payline_segments([rows;5])` returns all four segments across the complete five-column line, including a three/four-symbol win. Call `draw_line_segment` with `LinePose { progress, direction }` and a two/eight-row `RowCache`. Reveal uses direction+1/progress0→1; erase uses direction−1/progress1→0. `line_quad` derives the normal in source world coordinates before anisotropic61/.55 and55/.5 projection. This is not a flat vector stroke or a rotated pre-scaled strip.

The exact decoded HXSL shader has smoothness1/256, including its Y factor and half-alpha extreme edges. Its full630-byte AST, original parser replay and240 equation checks are retained in `winline-source-audit.json`. RGB565A8 conversion, fixed8 bilinear sampling, float32 CPU geometry and integer alpha blending are explicit target policies; original GPU filtering/color-space identity is not established.

## Tile clocks and natural reset

`TileClock` uses engine-delta accumulation and original update ordering:

- `TileClock::sticky(super_turbo)` selects25frames/30FPS/looping, with.1s delay except0 for superturbo.
- `TileClock::regular(symbol,column,idle_or_multiplier)` supports existing regular-symbol IDs1..10. Low symbols have42frames, high symbols41frames, at35FPS/nonlooping. Normal delay is0. The corrected full-width convenience uses .05s×(column+1) for idle/multiplier; `regular_masked` uses the actual mask’s occupied-column rank, including the first selected column. The original `ReelGridConf` counts occupied coordinates rather than zero-based absolute indices. The earlier .05s×column statement was incorrect. This helper does not establish the full retained SymbolAnimator/presentation lifecycle.
- `advance(delta_seconds)` runs once per engine update. `frame()` returns the currently displayed original frame, or None for the existing static tile. `pending()`, `active()` and `alive()` distinguish queued, playing and finished/cancelled state.
- When a queue delay expires, the source advances the newly played animation by the **full current delta**, not just the delay overshoot. A looping cycle discards overshoot and leaves its final rendered frame visible until the next update. A nonlooping clip naturally resets to its original static tile at41/35s or42/35s; it does not hold the final animation frame or restart by modulo.
- A.8s normal ordinary-symbol presentation gate does not cancel the clip. The clip may continue after that gate until natural reset. Turbo ordinary wins select their original flash instead of these normal regular clips.

The old `win_assets::sticky_frame(age_us,...)` is an ideal phase convenience helper retained from the raster prototype. It is not the source queue/loop accumulator and is not the production clock contract; use TileClock.

## Turbo flash

`FlashState::new(actual_rgb,actual_scale)` and `advance(delta_seconds)` reproduce the isolated ordinary-Turbo registration. Read its `rgb()`, `scale()` and `active()`; its.1s presentation gate is separately exposed and does not cancel its tweens.

| Property | Target | Authored delay | Duration | Curve |
| --- | --- | ---: | ---: | --- |
| RGB rise | 2.5 | .1s | .1s | quadraticOut:−t(t−2) |
| RGB fall | 1 | .2s | .1s | same quadraticOut |
| XY scale | 1.05 | 0 | .2s | authored ping-pong quadraticInOut, peak halfway, return to initial scale |

All three source tweens have `from=null`. The current vector is captured when the tween becomes active, not forced to RGB1/scale1. The helper accepts the actual initial vectors. Source `Nt.update` removes an activated scheduled item while incrementing its array index, so the shifted fall can skip that update; `Nt.setupTween` captures the vector and cancels the previous active tween on the same axes. These cadence details are reproduced and tested against the actual source methods. The table contains authored delays/durations, not a claim that every displayed frame changes at exact wall-clock.1/.2/.3boundaries.

The helper models this isolated registration. It does not arbitrate unrelated concurrent color/scale tweens or decide eligibility. The original ordinary flash filter requires turbo=true and excludes sticky assets through the symbol registration; do not automatically flash every winning symbol, expanded DUEL overlay or sticky WILD.

## Source future contracts, without an invented round schedule

`LineLifecycle` mirrors one Winline's trigger/showTrigger/completeTrigger:

1. `completion_gate()` resolves the configured start-completion gate. It does not imply full reveal or erasure.
2. `start_effects_complete(natural_gate)` signals all start tweens finished; natural_gate=true only when the variant has no override timer.
3. `request_end()` requests original end handling. It returns begin_erase only once and only after start effects completed. This preserves `Winline.end` waiting on showTrigger.
4. `end_effects_complete()` returns remove_instances only after all end tweens/column staggers finish, once.

`ShowWinGate` tracks one `ReelGridRenderer.showWin` call, not a whole round. Assign bits only to non-null selected presentation start futures. Call complete_start for each. When dispatch_end is returned, invoke those presentations' actual end handlers. Ordinary Wins resolves its presentation immediately after dispatching ends; Idle waits for non-null end futures. Mark absent/immediate end futures complete immediately. Completion is emitted once. The source's suppress-end argument is explicit. The caller must also handle the ReelActor's separate onWin callback and serial/summarized sequencing.

Seven original line variants are encoded as `LineVariant::config()`:

| Context | Reveal/erase | Column start/end stagger | Gate override |
| --- | --- | --- | --- |
| Normal, not multiplier presentation | .1/.1s | .1/.1s | .1s |
| Superturbo | 0/0 | 0/0 | .2s |
| Turbo result, not Train | .2/.2s | 0/0 | .1s |
| Turbo Train | 0/0 | 0/0 | .2s |
| Normal multiplier presentation | .15/.15s | .1/.1s | natural |
| Turbo multiplier presentation | 0/0 | 0/0 | natural |
| Manual IdleState | .15/.15s | .1/.1s | natural |

A duration override is a future gate, never an erase instruction. `reveal_bound`/`erase_bound` are mathematical scheduled bounds across four segments, not exact browser frame timestamps. Actual tween futures should signal lifecycle changes. No500ms line rotation or250ms cell blink follows from this source.

The original phase arrays are GridInit(empty)→Init→Wins→Exit(empty)→GridExit(empty). Init contains the original RGB→1 linear.1s tween; new win effects begin after that future. Base ordinary wins use Summarized with zero inter-group delay; multiplied Base uses Serial unless superturbo. Train normal uses Serial plus.25s trailing delay, turbo/super uses Summarized. Individual Some(false) presentations and final Some(true) amount text have opposite gates. Their original numeric text/count-up and actor sequencing are not implemented by this module and cannot be replaced by an invented universal Award lifetime.

Manual idle is separate: initial1.6s if not a large countup win,1s if large; full natural clips with.05s per-column delay; source cycle interval1s. Feature/autoplay suppress the ordinary manual idle loop. Do not turn a nonlooping35FPS symbol clip into a continuously looping Award animation.

## Order and alpha overlap

Source `mapCellsByMask` enumerates flat index0..24, mapping column=index%5 and row=floor(index/5): row-major creation/presentation order. `showStickies` uses that order. Its provided action mask is distinct from newly-added mask; do not invent a server mask or start/restart all existing loops on every draw/spin. Start or restart only when an actual presentation command requires it. The offline generator's choice to turn newly landed WILDs into such commands remains a separate simulator policy.

The original default TopLeftToBottomRight sort index is `(H−1−row)*W+(W−1−column)`. Symbol z adds sortIndex×MIN_DEPTH_PRECISION (about.000015259), active presentation+.001, and sticky grid+.002. Winline segment z is−.010+segment×.001; text has separate positive offsets. Thus the source's line transforms place them behind ordinary symbol planes, not in an unconditional topmost CPU pass. The source's sort comparator truncates small z differences with `|0`, preserving insertion ties; exact final GPU alpha/depth sorting has not been reproduced. Row-major CPU draw order initially preserves proven insertion order but is an explicitly declared target conversion limit. Keep order stable and do not regroup sticky cells by cached frame ID: their75px canvases overlap61×55cells and regrouping changes alpha.

## Timer and save integration still required

Advance clocks exactly once per engine update, not once per cell, dirty rectangle, framebuffer copy or rendered pass. They expect the same engine delta as the original client. Its source timer starts1/60s, smooths with.95, retains its previous delta for gaps≥.5s, and pauses engine updates for document.hidden. The source timer adapter from the separate background work has not been wired into these modules or firmware. Plain now−birth wall-clock sampling is not equivalent at queue/loop boundaries.

Each sticky has its own creation/restart clock. Preserve it across spins while the same sticky asset survives. `TileSnapshot`/restore preserve pending delay, clip remaining time, last displayed frame, loop count and alive state; fields are checked before accepting a restored clock. These support native saves, not a claim about the web server's restoration packets. If native save serialization omits them and restarts loops at boot, that must remain an explicit resume limitation. Flash/tween and line lifecycle/gate/segment states also need preservation if exact mid-presentation native resume is implemented. Restoring visuals must never apply the already committed award a second time. No save schema or game accounting changes were made here.

HUD audit correction: source FS feature total is the current server event.awa through accumulatedWin. Current native FS TOTAL WIN uses bonus_win, not round_win. Actual feature-event payloads were not obtained, so whether intermediate awa includes the triggering Base award is unresolved; no switch between native fields is justified from event names. Final Base WIN after Summary separately receives SDK final-round latestWin. This module changes neither binding nor ledger.

## Portable proof and reproduction

`tests/win_assets.rs` preserves1,286 independent sticky full-frame raster CRCs,140 independent green-line raster CRCs,25 projected sticky frames and the full709×34 texture reconstructed from34rows. It also tests checked cached-frame reuse without flash/decompression, bounds and row-cache behavior. `tests/win_presentation.rs` compares six source tile-clock traces and four source flash traces, plus lifecycle/arena/input behavior. Both focused suites pass:8+6tests. The library compiles no_std and uses no allocator; this does not prove device FPS or GPU pixel identity.

All fixtures are relative repository files in `tests/fixtures/winfx`. `tools/replay_source.cjs` replays pinned literal official methods and regenerates tile/flash binary fixtures into an explicit output directory. It has no absolute workspace dependency, network, browser or device access. Optional final argument verifies an externally supplied original main.js against the recorded SHA. The full unmodified client and native350px PNG artwork are external source inputs, not required to build or run the frozen Rust tests.

```sh
cargo +stable test --manifest-path Cargo.toml --test win_assets --test win_presentation
node assets/winfx/tools/replay_source.cjs /path/to/work/source-replay [/path/to/original/main.js]
python assets/winfx/tools/pack_reference.py --source-art /path/to/original/pngs --client-bundle /path/to/original/main.js --layout assets/round-layout.json --output /path/to/work/rebake
python assets/winfx/tools/golden_line.py --source-art /path/to/original/pngs --output /path/to/work/rebake
```

The independent art generators need Pillow, NumPy and lz4 from their reputable Python packages. They require an explicit work output directory and do not alter the frozen production packs automatically. Source PNG inputs contain `wild_sticky/000.png`..`024.png` and `misc/winline.png`; exact official URLs and decoded/source hashes remain in the audit metadata. `presentation-source-evidence.json`, `source-extra.json` and the copied HXSL audit retain literal source anchors. `provenance.json` pins the portable files. Historical metadata paths describe where evidence was collected and are not required runtime locations.

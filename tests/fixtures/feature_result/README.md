# Original feature-result timing and opacity

`source.json` contains unchanged function bodies from official client 1.75.1, SHA256 `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`: Wc, DialogConfig, TweenConfig and all three feature-exit scene transitions. Each body also has its own SHA256.

`node tests/fixtures/feature_result/probe.cjs` executes those functions with scene/resource/future boundaries instrumented. It checks 113 observations without modifying expectations:

- All three modes request 250 ms reel/scene exit tweens and dim the background to 0.65.
- The shared dialog enters over 500 ms, with curve `Math.random()*t*(1-t)+t`, and requests 250 ms on close.
- Nonzero result countTo duration is 2 seconds; zero duration is 0. The numeric view has alpha 1→1, independently of the dialog.
- 105 curve samples execute the original closure with controlled random inputs. These are source-code observations, not original GPU image goldens.

The first fixture was explicitly created with `--write`; that flag is not used in CI. Normal runs compare only. Rust tests compare the source observations with the production curve and timing, check zero/nonzero continuation without changing the ledger, and compare alternating partial canvases against whole-frame renders.

The original browser's random sequence is unavailable. Runtime cosmetic sampling uses a reproducible clock hash, never the outcome RNG. Integer opacity/RGB565 conversion remains approximate. Original reel-actor fades and full scene-exit/audio integration are separate unfinished work. The compact 700 ms Train-result CRC in `../compact/result-entry-v0.2.19.tsv` is an intentionally changed simulator diagnostic; it is not an original-game screenshot or an overwritten older golden.

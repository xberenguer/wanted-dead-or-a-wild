# Reproduce the gameplay recordings

These are continuous silent host recordings of the Rust simulator with its actual native sticky/VS adapters and original converted assets. They are not camera footage, original casino footage or device-FPS measurements. Deterministic seed `0x20261127` is a disclosed recording input, separate from native outcome entropy.

For the v0.2.30 checkpoint, from the repository root:

```sh
python3 docs/media/recorder/checkpoint_v030.py --target-dir work/recording-build --release-record release/current.json
```

FFmpeg, stable Rust and the locked dependencies are required. The driver streams frames to FFmpeg, retains no raw-frame bank, uses nonincremental compilation and checks a2GiB disk reserve before each clip. It records352×352 GIFs from466×466 RGB565 canvases, using explicit Lanczos downscaling and255 palette colors. GIF output is not lossless RGB565.

## Input workflow

All scenarios start with `App::fresh_boot(seed,None)` and zero credits. At frame0 a left tap continues to unfunded reels; frame1 opens credits. Left taps at frames2,5,10,15,20 bring the selected digit to$5,000. Right taps at30,35,40,45,50,55 move to INSERT. Left at60 inserts once, with zero wagers asserted. At75, normal play holds left for infinite autoplay; bonus scenarios call public `Game.buy` at the displayed$2 stake, charging80×/200×/400×. At84, a left hold enables automatic bonus continuation.

The clock is `floor(frame*1000/30)` milliseconds. Each update calls the engine, advances source effects with the actual delta, and drains/logs cues. Rendering uses the current native adapters; external VS art is composed before scene opacity. No grids, wins, multipliers, feature counters or RNG state are hand-set. Every warmup frame before a capture window is rendered; the model may continue afterward to verify natural feature completion.

## Windows

| Recording | Continuous source window | Duration |
|---|---|---:|
|Paid spins|2.4–14.4s after fresh boot|12s|
|Duel entry and VS|2.4–24.4s|22s|
|Train sticky Wilds|22.5–40.5s|18s|
|Dead collection/Showdown|27–48s|21s|
|Duel result and Base return|Starts100ms before the first Summary observed in the freshly generated Duel trace|4.2s|

The fifth window repeats the same public input sequence from boot, then records one continuous result/return segment. The first Duel excerpt's exact trace is archived as `traces/duel-excerpt.ndjson`; the return window uses `traces/duel.ndjson`. No outcomes or separate segments are stitched together. Total source time is77.2seconds.

GIF delays have10ms granularity, so30 source FPS uses30/40ms delays and identical frames may merge. The driver parses every GIF and requires its duration to equal the source window exactly, without speedup. Source-clock FPS is not runtime render performance.

## Provenance and limits

[animations.json](../animations.json) binds each GIF, encoder log and action/frame trace by SHA256. `production_source_commit` identifies the native compiler inputs; `recorder_snapshot_commit` separately identifies the exact later recorder files. The native build hash is a compiled-reference binding, not a flash/readback or hardware pass. Old device captures retain their own version and provenance.

A curated deterministic seed explains mechanics; it does not establish outcome frequency or original server odds. The simulator uses its disclosed local model. Audio is not recorded. CPU filtering, palette conversion, unported actors/cinematics/audio and physical acceptance remain limits. Earlier checkpoint drivers remain historical; use their matching Git snapshot and release record to reproduce earlier media.

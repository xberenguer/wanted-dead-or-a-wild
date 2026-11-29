# Reproducible host gameplay recordings

This standalone Rust tool records the actual port through `App::fresh_boot`, physical-button APIs, `App.tick`, the source effect clock and the native Canvas/VS/sticky adapters. Root Cargo manifests and firmware/game code are not modified. No hardware is accessed.

## Current v0.2.18 correction

The original shared result layout now counts winnings for two seconds. The Dead excerpt therefore uses27.000–48.000seconds from fresh boot (21seconds), keeping natural Summary→Base continuation visible. The other windows and all public button/funding actions are unchanged.

```sh
python3 docs/media/recorder/checkpoint_v018.py --target-dir target/gameplay-recorder
```

This bounded streaming driver uses the same recorder, seed,352px/255-color encoding and exact source clock. It reserves2GiB before compiling and before each clip, writes no raw-frame bank, disables incremental build caches and stops if the reserve is unavailable. This permits recording on a low-space Mac;10GiB remains the preferred workspace target. The generic historical driver below retains its10GiB admission rule and earlier Dead window.

## Reproduce the historical windows

Prerequisites: stable Rust, Python3, FFmpeg/ffprobe on PATH, and the committed game asset packs. Python uses only its standard library. From the repository root:

```sh
python3 docs/media/recorder/record.py normal duel train dead --size 352 --dither none
```

The tool builds its own Cargo package with a path dependency on `wanted-round`. Default build output is `target/gameplay-recorder`, not a committed frame bank. `--target-dir` overrides it. It checks for 10GiB free space before building/encoding.

By default the production context comes from `release/current.json`. `--release-record PATH` can name a pending checkpoint's source/firmware context without changing the published pointer. All recorded production fingerprints must match before and after each clip; newer working source cannot silently be labelled as an older release.

RGB565 frames are expanded by exact bit replication and piped as RGB24 straight into FFmpeg. No raw-video or PNG frame bank is written. FFmpeg may buffer a bounded clip in memory while generating its palette. Final GIFs, action/frame traces and encoding logs are the retained outputs. Current settings are352×352 Lanczos downscale,255-color no-dither palette,30source frames/second and silent infinite looping.

## Input and clock contract

All examples use the documented deterministic replay seed `0x20261127`. The replay generates every symbol, win and multiplier. It is separate from the native cryptographic outcome service and does not establish the original game's odds. Historical GIFs keep their original source commit and input trace; the actions below describe the current recorder.

| Frame | Source time | Actual action |
|---|---:|---|
|0|0ms|Left Select continues the original overview to unfunded reels.|
|1|33ms|Left Select opens the four-leading-zero credit editor.|
|2|66ms|Left Select increments the thousands digit to$1,000, without funding.|
|5,10,15,20|166–666ms|Four more left taps bring the draft to$5,000.|
|30,35,40,45,50,55|1,000–1,833ms|Six right taps move focus to INSERT.|
|60|2,000ms|Left Select inserts$5,000; asserts zero wagers have occurred.|
|75|2,500ms|Normal: physical hold starts infinite autoplay. Features: public `Game.buy` charges80×/200×/400× at the displayed$2stake.|
|84|2,800ms|For purchased features, physical hold enables ordinary infinite continuation.|

The source clock is `floor(frame_index*1000/30)` milliseconds, with 33/34ms model deltas. Each update delivers its declared action, calls `App.tick`, advances source effects once when 25ms elapsed, then drains/logs every Game cue. No grid/results/multipliers, mode, remaining count, RNG state, turbo flag or presentation progress is hand-set. No QA commands or manual animation skips are used.

Every warmup frame is rendered through the unchanged native wrappers, retaining their real caches before the selected window. Only RGB/CRC/output is suppressed during warmup. Model simulation may continue after an excerpt to verify natural feature completion; those later frames are not claimed to be shown by the GIF.

| Clip | Continuous source window | Recorded frames / duration |
|---|---|---|
|Normal paid spins|2.400–14.400s from fresh boot|360 /12s|
|Purchased Duel at Dawn|2.400–24.400s from fresh boot|660 /22s|
|Purchased Train sticky Wilds|22.500–40.500s from fresh boot,20–38s after purchase|540 /18s|
|Dead Man's Hand collection finale and Showdown|25.000–46.000s from fresh boot|630 /21s|

The Train window includes the first naturally awarded sticky Wilds. The Duel window includes the original static intro and a complete genuine VS action. These are continuous excerpts; they do not silently compress an entire bonus into18seconds.

GIF has10ms delay granularity, so source 30FPS is encoded as repeating 30/40ms delays. The wrapper parses the resulting GIF and requires the exact original window duration. All current input frames are retained; no playback speedup is applied.

## Provenance and limits

[animations.json](../animations.json) records exact GIF/trace/log hashes, native-build reference hash, raw SHA256 of the production fingerprint record, recorder/source hashes, seed, actions/debits, frames, source window, encoder arguments, palette/downscale and frame delays. `traces/*.ndjson` contains every model frame's phase, grids, RNG state, balance, multipliers and drained cues.

`native_build_sha256` identifies the production firmware named by the capture context and is explicitly reference-only. Historical v0.2.5 GIFs name the c4d build. These GIFs are rendered on the host; they are not physical-device footage, native FPS measurements, real-time host benchmarks or original casino recordings. GIF palette/downscaling is not lossless RGB565. The format is silent; game cues are traced but an audio mixer is not recorded.

The host flash object supplies exact committed pack bytes to the production SRAM-staging adapters. It does not emulate or measure physical flash/cache timing. Original sticky/VS assets, cell order, overscan and fallback paths are reused without a parallel hand-written renderer. The source game's missing scenery/cinematics and provisional mathematics remain visible limitations of the current port.

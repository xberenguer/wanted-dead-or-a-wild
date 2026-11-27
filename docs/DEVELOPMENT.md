# Local development

The latest published and installed release remains [v0.2.5](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.5). Its exact app, native checks and media are recorded in [current.json](../release/current.json). New source development continues while the Waveshare is unplugged. Physical checks and flashing are queued.

## v0.2.6 — compiled and locally checked, unflashed

- Save only the nine retained preferences: sound, music, volume, brightness, actual stake, Turbo, autoplay option and both limit selections. Fresh-zero boot still resets the game session.
- Use the existing record decoder, CRCs, journal addresses and rotation. A separate compatible zero-credit record supplies settings commits without changing the running App.
- Retry failed writes after two seconds, including when the user returns to the last acknowledged setting. Both admission and Store retain uncertainty because a failed write can already contain a complete CRC-valid record.
- Keep panel draining and audio pumping around actual save I/O. Ordinary gameplay changes no longer admit journal writes.
- Read display counters as one coherent snapshot with a bounded, nonblocking read. Report raw cumulative interval totals and mark retained samples when publication races a read.
- Separate save-gate, panel-drain, Store and standalone audio-pump time. Count actual commit attempts, failures and invalid settings in the existing periodic status report.

The complete candidate is **1,086,624 bytes** (27,488 bytes below the app limit), SHA256 **87cdbf0195f36e16cee1d241dfb8e4332f02d35c5a225c4f4b730e7656586ef0**. **362 host tests and 40 standalone firmware tests pass**, together with three compare-only Node source replays and four cleanup-safety checks. The existing SDK warnings remain. [Build and check evidence](../release/development-v0.2.6.json)

The 17 preferences tests use production Store and include 12,000 game updates without mock flash writes, all nine settings, legacy/current stake compatibility and interrupted-write prefixes. Seven new diagnostic tests cover coherent concurrent publication, bounded reads, counter wrapping, cadence admission and disjoint save accounting. These are host fault-injection and correctness checks. Native timing, audio and physical restart checks remain pending.

Full host results, independent source reviews and exact SDK source fingerprints are retained. Release metadata/media continue to name their actual captured build. The publication checker remains a release gate: this development branch must not be published using the older installed v0.2.5 evidence as if it verified v0.2.6. No new device FPS or flash-endurance result is claimed.

## v0.2.7 — local source integration, unflashed

The compact asset route is integrated locally with an active original background cache, translated retained images/fonts/audio, explicit original buy/intro packs and matching native rendering adapters. The original flash bank is unchanged. The aligned layout increases planned spare PSRAM from 96,868 to 1,399,800 bytes: a net 1,302,932 bytes after the active cache. This is checked allocation arithmetic, not physical high-water measurement.

All 39 new portable regression cases pass. They cover 54 diagnostic full-screen fixtures, source title/HUD/counter/credits oracles, real VS/underlay and sticky fallbacks, all backgrounds, and malformed assets. Diagnostic fixtures are simulator regression targets, not 54 original screenshots. A synthetic shifted-background case also preserves the legacy opaque color-key behavior. Audio settings now apply before the first background-loader audio poll; actual Mixer checks cover quiet/muted startup.

The first complete compact SDK prototype built an image of 1,119,376 bytes, exceeding the existing app slot by 5,264 bytes. It is not a flashable candidate. Code-size reduction is in progress with the drawing behavior, assets and partition map preserved. The final full suite and matching SDK proof follow that change.

Runtime mode-background loads have separate count/error/total/worst timing fields. Their I/O time is outside render_us but still advances the existing wall-clock model on the next tick. Startup clocks are rebased after loading. Runtime transition latency and its animation effect require native measurement; no authored-clock pause or new FPS result is claimed.

A separate opt-in prototype caches all 25 decoded sticky frames, with no additional sticky reads/decodes in its repeated host drawing tests. It remains isolated pending code-size closure and production integration. Its footprint and checks do not establish native speed.

Future GitHub checkpoints remain every tenth patch version. The [roadmap](../ROADMAP.md) continues through v0.2.30 and beyond.

# Local development

The latest published and installed release remains [v0.2.5](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.5). Its exact app, native checks and media are recorded in [current.json](../release/current.json). New source development continues while the Waveshare is unplugged. Physical checks and flashing are queued.

## v0.2.6 — in progress, unflashed

- Save only the nine retained preferences: sound, music, volume, brightness, actual stake, Turbo, autoplay option and both limit selections. Fresh-zero boot still resets the game session.
- Use the existing record decoder, CRCs, journal addresses and rotation. A separate compatible zero-credit record supplies settings commits without changing the running App.
- Retry failed writes after two seconds, including when the user returns to the last acknowledged setting. Both admission and Store retain uncertainty because a failed write can already contain a complete CRC-valid record.
- Keep panel draining and audio pumping around actual save I/O. Ordinary gameplay changes no longer admit journal writes.
- Tighten diagnostic sampling and separate save stalls from render/display work. Timing integration is in progress; no new native frame-rate result is available.

The preferences change has an SDK-compiled candidate and 17 portable tests against production Store. Tests include 12,000 game updates without mock flash writes, all nine settings, legacy/current stake compatibility and interrupted-write prefixes. These are host fault-injection and correctness checks. Native timing, audio and physical restart checks remain pending.

The full host suite and independent integrated-source review are retained with build evidence before this version is queued for flashing. Release metadata/media must continue to name their actual captured build. The publication checker remains a release gate: this development branch must not be published using the older installed v0.2.5 evidence as if it verified v0.2.6.

## v0.2.7 — isolated memory prototype

An isolated prototype removes four background rasters from permanent RAM residency while retaining the original flash bank. It reclaims 1,737,248 bytes before allocating one active background cache. Image/audio identity, neutral background pixels and phase-arena ownership have host checks; Canvas/Speaker integration is in progress. This has no device performance result yet.

Future GitHub checkpoints remain every tenth patch version. The [roadmap](../ROADMAP.md) continues through v0.2.30 and beyond.

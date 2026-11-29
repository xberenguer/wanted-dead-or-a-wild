# Local development

The current checkpoint is [v0.2.17](https://github.com/xberenguer/wanted-dead-or-a-wild/releases/tag/v0.2.17). Exact source/build/install/media facts are in [current.json](../release/current.json). Development is paused at the user’s request after this checkpoint; [HANDOFF.md](HANDOFF.md) records resume priorities. All sections below are historical records, not current installed-status claims.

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

## v0.2.7 — installed and smoke-tested

The app is **1,110,944 bytes**, SHA256 **400c3ac84e602a09d6f504ff37b047d5ec56abfa964530ada1a73a1b3b0dc47c**, with 3,168 bytes spare in the unchanged app slot. Full app readback and boot pass. No asset bank, partition or selector migration was performed.

- Compact immutable assets and one active original background cache preserve original converted image/font/audio data.
- All 25 original sticky frames are resident. Repeated host animation checks need no additional sticky reads/decodes. The selected layout reports 969,272 bytes spare PSRAM; this is not a measured high-water mark.
- Cold constructor/decoder/warmup size optimization makes the complete build fit while retaining the existing hot rendering/mixer optimization settings and gameplay logic.
- All **410 host tests**, **40 standalone firmware tests**, three compare-only source replays and five cleanup-safety tests pass. Frozen simulator scene checks, independent original ROI/atlas oracles, malformed-input cases and cache/streaming comparisons have distinct scope.
- Native reboot retains **volume 1%, sound on, music off**, starts at credits 0/Startup/auto off, warms 25 frames and performs no boot preference write. All 217,156 startup pixels match the reference UI target. That startup/funding UI is the approved custom device interface; the original mascot/preloader remains unfinished.

The old device journal contained higher audio settings at installation. They were restored to the requested quiet settings and verified after a controlled reset. Native gameplay FPS, optical quality, audible acceptance and runtime mode-transition latency still require further checking. Background I/O is counted separately from render_us but still follows the existing wall-clock model. No authored-clock pause is claimed.

The original probabilities and all documented missing presentation features remain open. The latest public/private GitHub release remains v0.2.5; publication checkpoints continue every tenth version.

Release verification now checks the recorded Git source and recorder snapshots independently of later working code. The default check verifies the published v0.2.5 evidence and separate installed v0.2.7 record; `--match-source ` still refuses publication with mismatched working versions or source. Fourteen provenance regression tests pass under normal and optimized Python. An independent read-only review found no blocker. These are tooling checks, separate from firmware/device tests; no additional firmware was flashed. [Checks and review](../release/provenance-v0.2.7/REPORT.md)

## v0.2.8 — compiled and host-checked, not installed

The retained backing owner, source pool/depth/margin callbacks and Canvas pass are connected in the native build. **433 host tests in 61 executables**, **40 standalone firmware tests**, three source replays, 11 builder tests, 14 provenance tests and five cleanup-safety checks pass. The unchanged App/Game sources preserve the existing provisional math and ledger behavior.

The image is **1,167,296 bytes**, SHA256 **16505ae1e5b157d34dae4844387cef5374c3b1f9b118714ba0c3b5f35b7dec74**. All 477 build fingerprints match source commit **c02f42285e75986135e8a39679712d5d1f989843**. This exceeds the old app slot by 53,184 bytes; it requires the separately guarded existing ota0 partition at 0x200000. No new image has been flashed. The actual device remains on v0.2.7.

The new arena uses 77,544 bytes and leaves 891,728 bytes spare PSRAM by layout. Existing effects continue through the composed adapter. Unsupported/faulted retained sessions use the full existing renderer for the remainder of the boot. This is an intermediate backing implementation; feature/fast-stop/ordinary actor lifecycles and native performance acceptance remain unfinished. [Candidate evidence](../release/development-v0.2.8.json), [lifecycle and limits](REEL_LIFECYCLE.md).

Current and recovery binaries, ELF and logs were archived before deleting the completed host cache. Cleanup reclaimed 1,310,720,000 filesystem bytes in that observation and left 11,878,400,000 bytes free; subsequent work can change free space.

Future GitHub checkpoints remain every tenth patch version. The [roadmap](../ROADMAP.md) continues through v0.2.30 and beyond.

# Native full-size symbol test — pixel parity, insufficient speed

The device matched **all 217,156 pixels** of the captured 466×466 encoded-atlas
symbol frame in all four passes. This is a complete canvas of the selected tile
pass, **not a complete original-artwork/gameplay frame**. Every pass checks the
whole actual PSRAM output against the original linked shader's independent GPU
readback, including transparent regions. The checksum is additional evidence.

| Pass | FMA path | Complete test CPU time, µs |
|---|---|---:|
|0|Software|934,217|
|1|Hardware|458,413|
|2|Hardware|457,575|
|3|Software|933,891|

Means **934,054 → 457,994 µs**, 49.03% of the reference time. This remains far above
the 33.3 ms budget for 30 FPS even before complete artwork/Game/panel work. It is
**not ready for live rendering** and was not adopted in Game. No gameplay FPS
is inferred from these numbers. Two samples per path are not a timing guarantee.

The timed scope includes RGBA clearing, decoding 25 source uniform sets, original
vertex equations, 50 triangles, 138,140 CPU fragments, 50,733 encoded texel writes,
and 671 audio-service polls. The synthetic atlas uses NEAREST/CLAMP with opaque
texels; the declared source bounds and scissor still apply. Actual artwork
filtering, tint/later passes, arbitrary clipping and Game/lifecycle are excluded.
These are CPU workload counts; GPU fragment-invocation counts were not queried.
All 217,156 final pixels are compared outside timing. FCR stays 0; FSR is restored.

Rendering and audio run on **core 0** in the current app. Core 1 owns panel SPI/DMA.
The diagnostic runs on core 0 after the panel exchange drains, so it does not
measure normal rendering/panel-transfer overlap. All observed audio underruns,
reel-owner faults and runtime error counters remain zero. Normal RNG self-test
stays enabled. The record is a single controlled 25-object local paid-snapshot
pose and declared round fit, not original server outcomes or full moving parity.

[Native checks](native-checks.json), [full serial](native-serial.log),
[progress log](native-measure.log), [kernel](kernel.rs),
[hardware-profile input](cases.bin), [actual GPU output](golden.rgba).
The progress printer observed pass 0 before its line finished; the full serial and
parsed checks preserve all complete pass records. The raw log is not rewritten.

## Exact restoration

The finite driver installed private `0.2.16-raster.1` only on the matching
Waveshare, then restored every byte of its **3,080,192-byte** before-envelope,
including actual old tails. SHA256
`4f397bf359dc8828cd60f8b7e480c307a4d03b28b3fb0249b1c2f7cd53fd0259`.
Both operations rechecked all 12 protected spans before/after and obtained two
fresh mapped boot proofs. Zero selector, asset or host-journal writes.
[Restoration](flash-restoration.json), [normal runtime](restored-checks.json),
[normal serial](restored-serial.log), [finite run](run-result.json).

The freshly verified normal image is v0.2.16 at saved 10% volume, sound on/music
off, zero-credit Game/Base/Ready, auto off and diagnostics off. This describes
handback after this trial. A later trial must preserve its own new evidence.
The private build compiled with 15 warnings; compilation was not warning-free.

## Next measured candidate

The work-only cache study reuses a reciprocal only when its input bits are
identical. All 802,757 callback coordinate/UV values and their order match the
reference across 223 admitted cases; 122 clipping cases are rejected identically.
In this selected scene, 135,386 of 138,140 divisions can reuse an exact result:
98.0067%. This is a potential optimization, **not a native speed result**.
[Study output](cache-study.log). Native measurement remains necessary.
The known wider GPU-profile case 202 address difference and 19 one-channel-level
artwork differences remain; this selected-frame result does not remove them.

## Reproduce the host preflight

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-native-raster/host/Cargo.toml --target-dir /tmp/wanted-raster-preflight
```

The host substitutes libm for the target instruction and checks both branches
against the full captured GPU frame. It does not reproduce device timing. The
private software profile is a frozen copy with only its FMA backend replaced;
its bounds, arithmetic, errors and callback order remain the comparison model.

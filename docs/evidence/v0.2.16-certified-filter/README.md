# Bounded opaque filtering: wide-integer experiment

The integer candidate matches every tested output pixel, but it is **slower**
on this Waveshare. It remains diagnostic. The existing sampler and live Game
are unchanged. This is a symbol-pass comparison, not gameplay FPS.
[Measurements](measurements.json) · [Native checks](native-checks.json) · [Serial log](native-serial.log).

| Path | Native render times, ms | Mean, ms |
|---|---|---|
| Separate Float32 sampler/blend | 460.287 / 460.262 | 460.27 |
| Combined Float32 sampler/blend | 446.799 / 446.765 | 446.78 |
| Wide integer certificate with float fallback | 474.653 / 474.582 | 474.62 |

Order is 0/1/2/2/1/0, with two observations per path. Combined float uses 2.93%
less CPU time than the separate path; the wide integer candidate uses 3.12%
more than the separate path and 6.23% more than combined float. These are
same-image observations, not a ranking across all scenes. Absolute times from
other images are not combined into a cumulative speed claim.

All paths set up the same 25 objects, execute 138,140 fragment callbacks,
shade 50,733 samples, read 202,932 logical taps and pump audio 1,030 times.
They compose complete rows and include final RGB565 conversion. Outer cycle
and time counters agree with 240 MHz. Comparison/SHA run afterward; no pixel
timers are inserted. The panel is idle, with no Game/outcome calls.

All six 217,156-pixel RGB565 outputs match the original-shader-derived result,
SHA256 `a5cb1a1e9daebea1ed102b132e94bd5649f029d13fb2b8f59a8ff89effa5404c`.
A separate untimed check also compares all three complete RGBA8 frames before
RGB565: **651,468 pixels, zero differences**. This prevents device-format
conversion from hiding a one-channel difference.

## Certificate and checks

The candidate computes the same Float32 sampling coordinates and preserves
all four source callbacks, their order and texel errors. It accepts exact Q24
fractions only. Four opaque taps use an exact Q48 integer bilinear value when
all RGB channels are safely away from a rounding boundary. Partial alpha,
inexact fractions and near ties retain the original Float32 calculation.
Four zero-alpha taps retain the destination. No fraction is rounded to force
acceptance; there is no tint, gamma or blend-mode substitution.

The bounded Float32 error is less than 0.000076056 of a raw byte. The certificate
excludes a larger 1/4096 neighborhood around each half integer. Exact-rational
checks validate the stated RNE argument, alpha rounding and u64 overflow bounds.
This is a bounded profile argument, not certification of arbitrary compilers,
GPUs or scenes. [Argument](PROOF.md) · [Executable bounds](proof.py) · [Result](proof.json).

In the actual frame, 40,034 samples use the opaque certificate, 7,962 retain
transparent destination bytes, and 2,737 use Float32 fallback. High coverage of
the shortcut did not produce a speed improvement.

Host checks compare **4,261,375 pixel cases**, **200,010 sampler entry/error
cases** and **16,777,229 Q24 cases**. The latter include every Q24 tick and
selected inexact/non-finite fractions, not every Float32 number. Near-tie
neighborhoods and early texel failures are included. [Host properties](recorded-properties.log).

The S3 independently passes **30,455 arithmetic cases** and four FP-admission
checks, including callback changes to FCR. All source/error routes match the
host; mismatches and environment errors are zero. FCR remains zero and the
saved FSR is restored. FP status flags are outside the byte-output contract.
[Native self-test](native-checks.json) · [Host scene/self-test](recorded-host-scene.log).
The public Float32 sampler, original preblend captures and source-page API
are unchanged. No new full 654-test run or mathematics simulation is claimed.

## Device restoration and limits

This finite run restored the exact **4,259,840-byte** before envelope, including
its real tail, with literal full-byte readback. Each install/restore phase
checked twelve protected spans using calibrated native MD5 against retained
snapshots. There were zero selector, asset or journal writes. Fresh mapped-ELF
nonce proofs and normal runtime checks pass. Handback was normal v0.2.16,
zero-credit reels, autoplay off, saved 10% volume, sound on and music off.
[Restoration](flash-restoration.json) · [Normal checks](restored-checks.json).

No normal-version bump or publication occurs. Full source scene/asset ownership,
moving animation fidelity, additional texture formats, UV rotation, eye-plane
crossings and sustained 30+ FPS remain unfinished. A narrower exact-weight
implementation is a separate experiment; it must earn its own native result.

## Reproduce output checks

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-certified-filter/host/Cargo.toml --bin properties --target-dir /tmp/wanted-certified-filter
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-certified-filter/host/Cargo.toml --bin scene --target-dir /tmp/wanted-certified-filter
```

The native core, candidate and kernel are frozen. Portable include/dependency
paths change only. Exact native main/scripts are retained separately under
recorded names. Host timing is not physical-device timing.
[Provenance](provenance.json) · [Build receipt](diagnostic-receipt.json).

# Exact-artwork rendering performance

The temporary Waveshare benchmark reduced the declared original-RGBA8 symbol
pass from **1,124.57 ms to 497.70 ms**, or **55.74% less CPU time**, in one
image. All ten complete 466² frame comparisons match every original-shader
pixel and SHA256. This remains experimental: the panel stayed idle, live Game
was not involved, and 497.70 ms exceeds the 33.3 ms budget for 30 FPS.
[Measurements](measurements.json) · [Native checks](native-checks.json) · [Raw serial log](native-serial.log).

| Mode | Source lookup | Destination conversion | Two unprofiled renders, ms | Mean, ms | Less time than mode 0 |
|---|---|---|---|---|---|
| 0 | Sparse binary search | Runtime division | 1124.734 / 1124.399 | 1124.57 | — |
| 1 | Sparse binary search | Exact 256-word table | 1068.039 / 1068.031 | 1068.04 | 5.03% |
| 2 | Original resident pages | Runtime division | 555.766 / 556.027 | 555.90 | 50.57% |
| 3 | Original resident pages | Exact 256-word table | 497.721 / 497.681 | 497.70 | 55.74% |

The unprofiled order is 0/1/2/3/3/2/1/0. Each path performs the same 138,140
fragment callbacks, 50,733 shaded fragments, 202,932 source fetches, 50 triangles
and 671 audio polls. Full pixel comparison and SHA hashing run outside render
timing. Two observations per path are a scoped comparison, not a sustained
performance distribution. The older 1.24-second probe is a different binary;
the percentage above uses only this experiment's own baseline. The bounded
functions here also avoid the Xtensa literal-range linker failure encountered
when all six diagnostic kernels were inlined into main.

## Exact data and adopted changes

The normalization table stores the separately rounded Float32 result of each
byte divided by 255, preserving the previous operation's value. It does not
multiply by a rounded reciprocal. Native runtime division matches all 256 table
words. The host also checks 1,181,952 destination/source/alpha combinations,
non-finite rejection and all complete output pixels. The control-register
guard, source clamp, separate blend arithmetic and round-to-even conversion
remain in place. This table uses 1,024 bytes.

The borrowed page view validates an internal `WTPAGE01` format and reads exact
RGBA8 source bytes directly from 16x16 resident pages. The diagnostic contains
1,770 complete original source pages, a 32,768-byte directory and 1,812,480-byte
payload: **1,845,272 bytes total**, stored in flash. Every one of the 453,120
resident source texels was checked against the authenticated original atlas.
All 79,688 sparse texels also agree. An unresident page is an explicit error,
never a guessed transparent texel. [Page provenance](pages.json) · [Whole-page verification](source-pages-verified.json).

This is a resident source subset for the declared workload, not a complete
Game asset backend or an implemented cache loader/eviction policy. It adds no
texture-page PSRAM allocation; the existing 868,624-byte RGBA8 PSRAM output
frame is reused. Complete directory validation is included equally in every
render, including the sparse control. The normal packed asset banks are not
changed.

Equivalent helpers are adopted in the experimental source sampler. Its real
artwork scene again matches all 217,156 pixels after adoption.
[Adopted scene check](adopted-scene-preflight.log).
Both default and opt-in configurations pass 33 focused checks each, including
the unchanged original preblend/encoded-frame oracles, all 256 normalization
words, permuted and partial pages, cross-page LINEAR taps, missing pages and
malformed files. This is 66 focused checks, not a repeated complete 654-test
suite. [Default](default-tests.log) · [Opt-in](feature-tests.log).
The existing 115M-round [math gate still passes](math-unchanged.json); no new
simulation or probability/entropy change is claimed.

## Where time remains

Two additional runs instrument mode 0 and mode 3 with the CPU cycle counter.
The 8,192 empty timer pairs measured min 1, mean 1.5011 and max 25 cycles.
Instrumented frames take 1171.576 and 562.295 ms: **4.18% and 12.98% more**
than the corresponding unprofiled means. This overhead includes counter
reads, bookkeeping and generated-code differences; no guessed subtraction is
used to present counter-free stage timings.

The raw inclusive counters and explicitly derived difference buckets are in
[measurements.json](measurements.json). They establish that sparse source
search was the largest cost, and that the direct-page path still spends
substantial time in filtering, coverage/interpolation, blending and UV mapping.
For example, the instrumented direct-page run records 50,073,098 cycles in
sampling, including 21,588,762 in source reads. These nested values must not be
added as independent costs. The 240 MHz cycle/time comparisons pass and no
measured render approaches the cycle counter's wrap period.

Next work is exact filtering/conversion and row-oriented composition with
preserved draw order and source ownership, followed by runtime asset/memory
admission and sustained native Game/panel/audio measurements. Other texture
formats, eye-plane crossings, UV rotation, full-scene coverage and original
animation integration remain open.

## Device handback

The finite runner restored all **5,636,096 bytes** of the actual pre-test
application envelope, including its real tail. Both phases verified twelve
protected spans, with zero selector, asset or journal writes. Protected checks
use calibrated native MD5 against retained verified snapshots; the full app
envelope has literal byte readback. Fresh mapped-ELF nonce proofs and normal
runtime checks pass. The device is back on normal **v0.2.16**, zero-credit reels,
autoplay off, saved 10% volume, sound on and music off.
[Restoration](flash-restoration.json) · [Fresh normal check](restored-checks.json).
No new normal release or GitHub checkpoint is claimed; the next scheduled
publication remains v0.2.20.

## Reproduce the output checks

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-artwork-speed/host/Cargo.toml --target-dir /tmp/wanted-artwork-speed
cargo +stable test --locked --offline --lib --test gpu_profile --test gpu_profile_rows --test gpu_clipping --test gpu_artwork --test gpu_paged --target-dir /tmp/wanted-artwork-speed
```

The first command retains the measured core in a small frozen dependency,
including the division baseline; later production changes cannot silently
redefine it. It checks all four modes and both profiled kernels on the host.
Host timings are not hardware measurements. The exact native kernel, build
receipt, scripts and inputs are preserved separately with `recorded-` names.
[Provenance](provenance.json) · [Diagnostic receipt](diagnostic-receipt.json) · [Original shader oracle](../v0.2.16-artwork-profile/README.md).

`rebuild_pages.py --help` describes reconstruction from the original atlas and
the checked sparse fixture. It requires atlas SHA256
`c4cd138999a52ea6b1ca2b4f23cb16183a5d2d7f75d7d59359f0a79d19ad26a9`,
rejects output collisions and confines writes to an explicit existing work
root. [Rebuild check](rebuild-pages.log). No shader, texel, original oracle,
pixel-specific correction or reference timing is changed.

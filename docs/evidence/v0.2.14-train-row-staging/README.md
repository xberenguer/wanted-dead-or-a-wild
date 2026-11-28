# Rejected Train destination-row staging experiment

The prototype preserved the existing CPU RGB565 output but took **15.55% longer**
than the direct path in a paired native CPU benchmark. It was not adopted.
The production v0.2.14 renderer, gameplay probabilities and animation clocks are
unchanged. This result does not establish gameplay FPS or original GPU parity.

## Why this was measured

The previous normal v0.2.14 generated Train trace showed median Spin render costs
of 24,416 us with no sticky cells and 47,574 us with thirteen. The panel-transfer
median was approximately 12.9 ms. Those uncontrolled samples motivated a controlled
sticky-draw comparison; different natural outcomes cannot establish a regression.
Train's previously measured partial-motion average remains 23.11 FPS, below the
30FPS target. Full frames/transitions and optical timing were outside that count.
[Original normal-build checks](../v0.2.14-symbol-assets/native-feature-checks.json).

## Actual device comparison

The private `0.2.14-train-row-profile` build used the existing validated resident
source frames and the same internal-memory source stage. The candidate copied
one clipped destination span into a caller-owned 192-byte scratch array, ran the
same alpha blend, and copied that span back. No persistent PSRAM was added.
It preserved reverse cell order, clipping, opacity, source alpha and per-cell
audio polling. Reading opaque pixels adds work compared with the direct path.

At unfunded Startup, with panel transfers idle, each of the 25 authentic frames
was drawn over 25 cells in the order direct/staged/staged/direct. Background
reset, source-stage copies, checksum work and logging were outside the measured
windows. Both paths serviced audio after each cell. Each path performed 1,250
draws in total. This is an in-image CPU microbenchmark, not a comparison between
the full production game and a separately compiled replacement.

| Measured path | Total time | Mean per 25-cell pass |
| --- | ---: | ---: |
| Direct | 1,580,791 us | 31,615.82 us |
| Destination-span scratch | 1,826,600 us | 36,532.00 us |

Every frame's paired staged total was slower. All four output CRCs agreed for
every frame. The final status after benchmark completion still showed Startup,
zero credits, autoplay off, volume 10%, sound on/music off, and zero audio
underruns or recorded rendering/storage errors.

[Native results](native-benchmark.json) · [Unaltered UART record](native-serial.log) ·
[Diagnostic build receipt](diagnostic-build.json) · [Exact source patch](diagnostic.patch).
The diagnostic app SHA256 is
`69c0a51fb2c3ff01a6a638f587c5516ae00c60d8fbc7f71bcd293faf085e4e8e`.

The first collector admitted a partial UART line before its newline and failed
with a missing field. The device benchmark itself completed normally. Results
were recovered from all 25 complete lines and the post-completion status in the
same retained UART record; the benchmark was not rerun.
[Original collector error](collector-original-error.json). The raw-record hash
and recovery method are retained in the corrected result.

## Pixel checks and reproduction

All nine existing sticky-cache tests pass through the staged path, including
1,286 frozen independent reference raster CRCs, all opaque RGB565 colors,
variable alpha/opacity, malformed destinations, extreme coordinates and ordered
mixed-frame overlaps. The standalone probe was then reproduced from this
repository's evidence directory and passed the same nine tests.
[Initial checks](host-tests.log) · [Reproduced checks](reproduction-tests.log).

From the repository root:

```sh
cargo +stable test --locked --offline \
  --manifest-path docs/evidence/v0.2.14-train-row-staging/probe/Cargo.toml \
  --target-dir /tmp/wanted-train-row-probe
```

The native patch applies to source commit
`7d082d434b9b2b90659a47087c17d495b41f46d7` in an isolated copy using
`git apply --unidiff-zero diagnostic.patch`. It adds the private
USB P benchmark and a distinct diagnostic version. Build with
`python3 tools/build.py --app-slot ota0 --feature diagnostics`. This build command
does not flash hardware; installation requires the device/partition-bound updater.
The patch is evidence, not a production change or a public-release firmware.

## Normal image restored

The exact normal v0.2.14 app was restored, with full 1,572,864-byte programming-
envelope readback, protected-region checks and two independent fresh mapped-image
proofs. A further fresh boot verified Startup, zero credits, autoplay off,
volume 10%, sound on/music off, healthy retained ownership, the native RNG
known-answer test and diagnostics disabled. No selectors or assets were written.
The factory and saved volume policies were not changed.

[Restoration verification](normal-restoration.json) ·
[Final normal state](normal-final-state.json) · [Final UART](normal-final-serial.log).

Completed SDK/host Cargo caches were removed after retaining and hash-checking
the diagnostic image/ELF, normal/rollback images and focused host executables.
The two cleanup passes reclaimed 737,280,000 bytes. Sources, assets, raw evidence
and the current and rollback firmware were preserved. This experiment did not
create a new release version or a GitHub upload; the next scheduled checkpoint
remains v0.2.20.

# Native complete symbol-draw trial

**The experimental source renderer is still too slow for the 30 FPS target.** On
the actual Waveshare, one selected local paid-round symbol scene drew in 346.1 ms
with whole-region mapping, versus 4,009.1 ms using the reference path. Both paths
matched every expected framebuffer pixel. Normal v0.2.14 was restored exactly
and freshly verified afterward, with saved volume 10%, sound on and music off.
This trial did not install the source renderer into the playable Game loop.

| ABBA pass | Path | Draw time (µs) | Pixel mismatches |
| --- | --- | ---: | ---: |
| 0 | Reference | 4,009,094 | 0 |
| 1 | Region | 346,010 | 0 |
| 2 | Region | 346,103 | 0 |
| 3 | Reference | 4,009,067 | 0 |

The mean reduction is 91.37%, or 11.585× the reference speed for this case. The
346,056.5 µs mean still exceeds the 33,333.3 µs budget, even before full-game work.
These are **symbol-only CPU drawing times**, including target clear, 25 bindings,
projection/coverage, sampling, blending and audio pumping. Golden verification
is outside timing. No HUD, cabinet/background composition, panel transfer,
scene/actor updates or running-game FPS is included. The normal RAM sprite cache
is used; an extra 434,312-byte private PSRAM framebuffer keeps the experiment
separate from both display exchange slots. Core1's panel queue is drained first.

[Native checks](native-checks.json), [native serial](native-serial.log),
[timed summaries](timing-summary.json), [build receipt](diagnostic-receipt.json)
and [build log](diagnostic-build.log) record what was measured. The diagnostic
was 0.2.14-region-profile, 2,133,824 bytes, app SHA-256
`7a5063a8facbf31f38563742851e57ef5c5956aa06535e7ddb56a5f2d43cb94a`,
ELF SHA-256 `48e196eba9f8a6ca0708104d86f10ea69f40c9826ecec2eae696dd99d476e9b1`.
It retained the ordinary RNG self-test and used an explicit diagnostics feature.
The golden binary is included in the build source fingerprints.

## Identity and correctness

The dataset comes from the checked host fixture's genuine **local simulator**
paid round, seed 1/time 2410 ms. It retains all 25 source-transformed packets, actual
sort order, camera/f64 bits, material identities and stencil-derived scissors.
That camera includes the previously declared round fit; this is not a claim to
reproduce the entire original live fitter or original GPU precision/filtering.
The selected scene is static, ordinary and single-texture/white. It is not an
unbiased animation workload, a benchmark of all 629 images on hardware, or an
estimate of original-game odds.

Both native paths emitted 138,140 fragments/50 triangles. All 50 region plans
admitted, with zero fallback fragments. Each pass checked **all 217,156 output
pixels** against the host golden, as well as the full-frame checksum. The actual
17-image native RAM sprite span matched the exported identity. Money stayed 0,
autoplay 0, and volume/sound/music were unchanged; native error counters were 0.
The kernel has no Game/RNG action or actor clock. No per-fragment geometry or
texture is replaced by a hand-positioned grid.

The [public exporter](../../../examples/source_region_dataset.rs) reproduces the
frozen cases, image span, golden and metadata byte-for-byte. [Provenance](dataset-provenance.json),
[reproduction comparison](reexport-check.json), [host preflight](host-preflight.log)
and [public kernel reproduction](public-repro.log) are retained. This fixture
exposes its already-captured packets/camera/order; existing draw/state checks are
unchanged and its 9 raster integration tests pass. The preceding 643-test full
source suite is recorded with the [region implementation](../../REGION_MAPPING.md).

## Restoration and remaining work

[Restoration checks](flash-restoration.json) prove the exact 2,162,688-byte old
programming envelope was restored, including its actual tail—not app bytes plus
invented erased padding. Before/after SHA-256 is
`8b212d9b770d35aed13f14b28ef4f19961643034a1f52044934384d1a682b43a`.
All 12 protected-region checks passed before/after both operations. There were
zero selector, asset or host-journal writes. Fresh mapped normal-image proofs,
normal RNG KAT/owner health and startup preferences are in
[restored checks](restored-checks.json), [serial](restored-serial.log) and
[finite driver result](run-result.json). Raw flash backups/journals remain private.

The case completed on native hardware, but complete linked stack peak and future
arena admission are not proved. Full live source-scene/Game/linked-stage
integration, all moving animations, optical acceptance and sustained 30+ FPS remain
open. Next profiling separates plan setup, row coverage and pixel/blend work;
this combined measurement does not establish which dominates. The faster path
remains experimental rather than being adopted based only on a relative gain.

From repository root, reproduce the dataset and host kernel (not native timing):

```sh
mkdir -p /tmp/wanted-region-dataset
CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 \
cargo +stable run --locked --offline --example source_region_dataset \
  --target-dir /tmp/wanted-region-host -- /tmp/wanted-region-dataset
cargo +stable run --locked --offline \
  --manifest-path docs/evidence/v0.2.14-native-regions/host/Cargo.toml \
  --target-dir /tmp/wanted-region-host
```

The host kernel uses a simulated clock and validates image identity, complete
pixel equality, fragment counts, admission counts and audio-poll accounting.
It cannot reproduce the native times from a desktop clock.

[Summary checks](checks.json) distinguish the successful fixed-case native test
from the unmet frame budget and remaining integration/stack work. [Cleanup](cleanup.json)
removed only stopped trial Cargo caches after preserving current/rollback
firmware, the diagnostic app/ELF, focused host executables and source evidence.

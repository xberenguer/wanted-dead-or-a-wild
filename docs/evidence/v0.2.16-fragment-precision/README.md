# Original-shader fragment precision

All **359 complete frames, 77,959,004 pixels**, now match the unchanged original
linked-shader readbacks on the host. This closes the three adjacent-texel errors
at cases186/202/210 recorded by the earlier [clipping comparison](../v0.2.16-gpu-clipping/comparison.json).
The oracle, captured uploads and declared control matrices have not changed.
[Current comparison](comparison.json) · [Original GPU fixture](../../../tests/fixtures/gpu_clipping/README.md).

## Correction and scope

The fragment interpolation plane now evaluates `a*x + (b*y + c)` as separate
Float32 multiplies/adds. Its previous fused outer multiply-add rounded
differently. Vertex transforms and viewport setup retain their separately
verified fused operations. No coordinate offset, fitted coefficient,
case-specific correction, texture change or altered expected pixel is used.

Modified-fragment diagnostics independently exposed the raw reciprocal-w and U
domain bits for all28,660 covered fragments in the six triangles of the three
failing cases. Separately rounded plane evaluation matches both bit streams at
every fragment; retaining the outer FMA does not. Direct division and mixed
fused/unfused variants do not resolve the discrepancy.
[Variant counts](raw-domain-variants.log) · [Reciprocal-w capture](raw-denominator-capture.log).
These modified shaders explain the correction; **unmodified original-shader
images** remain the fidelity oracle, since recompilation can change optimization.
The earlier raw U diagnostics are retained [with the original clipping evidence](../v0.2.16-gpu-clipping/README.md).
The numeric policy is measured for the recorded Chrome158 ANGLE/SwiftShader
profile, rather than asserted for every GPU or a particular upstream build flag.

All13 focused checks pass under each of default and opt-in FMA builds:
12,420 original vertex words, every359-frame pixel, callback/UV/error parity,
maximum extent, scissors and windings. The row-control-flow reference retains
the pre-row implementation while adopting the measured fragment arithmetic;
the historical fully fused source remains unchanged in older evidence.
[Default](default-tests.log) · [Opt-in](feature-tests.log).

The first345 cases contain recorded uploaded words, including a declared local
paid-board camera fit and source world/repeat cases. The other14 are declared
six-plane control matrices. These are not359 original gameplay frames or
original server outcomes. This comparison uses a synthetic encoded NEAREST
atlas; artwork filtering/blending and full scene ownership are separate gates.
Positive finite w remains required; eye-plane crossings and UV rotation remain
unsupported. Live Game integration, the measured20 one-channel
artwork differences with the existing sampler and sustained30+FPS remain unfinished.

## Native framebuffer verification

A finite private diagnostic ran on the MAC-matched Waveshare ESP32-S3. All359
complete PSRAM framebuffer SHA256s match the unchanged original GPU readbacks,
including transparent regions. The same binary also reproduces the three old
fully fused frame hashes, each previously measured with one wrong texel. All
captured vertex words are recomputed and compared before drawing. The full-frame
hash is calculated from actual little-endian PSRAM bytes; no alleged comparison
based only on counters or selected sample pixels is used.
[Native checks](native-checks.json) · [Complete serial log](native-serial.log).
The progress log can contain partial lines observed during serial streaming;
the final checks parse the complete serial stream and require every unique case.

The panel worker was idle, the diagnostic owned no live Game updates/outcomes,
and rendering and digest time were measured separately. SHA verification adds
about345ms per frame and is not a gameplay workload or FPS claim. Both floating
control/status registers were preserved, and native owner/audio/storage/error
checks passed. The private2198352-byte image retains normal RNG self-tests and
uses an extra868624-byte PSRAM diagnostic buffer; it is not the normal release.
The retained private app SHA256 is
`1288fe0e0eb0de1971c19566cae0c72eed07708fd6086fdf28a312d5865b6369`.

The finite runner restored the exact prior2228224-byte application envelope,
including its actual tail, then verified fresh normal boot proofs and healthy
zero-credit Game. Saved10% volume, sound/music and preferences were preserved;
the installed image is normalv0.2.16, not the diagnostic. The12 protected spans
matched before/after both installs, with zero selector/asset/journal writes.
Protected-region checks use calibrated on-device MD5 against retained verified
snapshots; the application envelope has a full byte readback.
[Restoration evidence](flash-restoration.json) · [Fresh normal checks](restored-checks.json).

## Remaining artwork gate

A separate host rerun retains the original RGBA8 atlas and the existing
LINEAR-sampler/blend implementation. Its old fully fused result reproduces the
historical19 differing pixels exactly. Corrected fragment interpolation with that
same sampler differs at20 pixels, each by at most one channel level, with equal
nonzero-alpha coverage. **This is not pixel-perfect artwork.** Separating the
sampler's multiply/add operations also leaves those20 differences; that research
variant is not adopted. [Actual rerun](artwork-check.log) · [Filtering check](filter-rounding.log).
The source reference is [SwiftShader's sampler](https://github.com/google/swiftshader/blob/master/src/Pipeline/SamplerCore.cpp);
its current upstream revision is not asserted to be the recorded browser build.
Sampler/conversion/blend investigation remains required; no rounding offset or
per-pixel patch is applied to hide it. The [existing115M-round mathematics audit](math-unchanged.json)
was fingerprint/statistics checked, not rerun or retuned.

## Reproduce

From the repository root:

```sh
cargo +stable test --locked --offline --test gpu_profile --test gpu_profile_rows --test gpu_clipping --target-dir /tmp/wanted-precision-tests
cargo +stable test --locked --offline --features gpu-profile-s3-fma --test gpu_profile --test gpu_profile_rows --test gpu_clipping --target-dir /tmp/wanted-precision-tests
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-fragment-precision/host/Cargo.toml --target-dir /tmp/wanted-precision-tests --bin preflight
```

The last command runs the exact native diagnostic kernel on the host: all359
corrected frames and the three frozen fully fused regressions. It compares every
pixel with the unchanged RLE oracle and hashes the entire RGBA framebuffer.
[Host output](host-preflight.log). The packaged host harness has also been run
from this final evidence location. The native kernel owns no Game clock,
outcome service, artwork or panel submission.

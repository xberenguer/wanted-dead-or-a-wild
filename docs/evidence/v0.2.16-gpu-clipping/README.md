# Experimental original-shader clipping

The new `gpu_profile::clipping::Primitive` renders all 345 recorded cases,
including 122 previously excluded viewport crossings. Across 74,918,820 captured
pixels, **coverage matches everywhere**. Three pixels still select an adjacent
texel: cases 186/202/210. The earlier fully visible comparison already contained
202; 186 and 210 are newly measured. The fidelity gate remains **false**.
[Complete comparison](comparison.json).

Fourteen additional declared controls, using the original linked shader with
explicit diagnostic matrices/UVs, match **every pixel**. They cover all six clip
planes, combinations, fully outside polygons and exact near/far boundaries.
They are not captured original gameplay poses. Together the 359 frames compare
77,959,004 pixels; the stored readbacks are losslessly encoded in
[the fixture](../../../tests/fixtures/gpu_clipping/README.md).

WebGL1 and WebGL2 agree byte-for-byte across all 345 captured frames. All223
previously admitted readbacks also match their earlier captures. The browser is
Chrome 158.0.8127.88, ANGLE/SwiftShader/Vulkan with four subpixel bits. This is the
measured software graphics profile, not a universal GPU precision guarantee.
[WebGL1](webgl1-checks.json), [WebGL2](webgl2-checks.json),
[controlled inputs](controls-checks.json).

## Implementation and limits

Coverage is clipped in homogeneous coordinates against six half-spaces.
Interpolation planes retain the original triangle's uploaded outputs and
quantized projected vertices; they are not rebuilt from clipped UVs. A shared
row evaluator retains the strict Triangle path's callback/error behavior.
Fully clipped polygons emit no fragments. Input/storage bounds remain explicit.
This follows the [OpenGL ES clipping model](https://registry.khronos.org/OpenGL/specs/es/3.0/es_spec_3.0.pdf)
and the measured [SwiftShader clipper](https://github.com/google/swiftshader/blob/master/src/Device/Clipper.cpp)/
[setup structure](https://github.com/google/swiftshader/blob/master/src/Pipeline/SetupRoutine.cpp).
Upstream master is not asserted to be the exact revision bundled in Chrome.
Apache-2.0 attribution is retained in the repository.

This API requires positive finite clip w. Eye-plane crossings remain rejected.
Viewport extent is bounded to 1024; original projected coordinates have a finite
65536-pixel guard band. UV rotation, depth/stencil, real artwork filtering,
tint/blend/pass ownership and complete Game integration remain outside scope.
The earlier 19 one-channel artwork differences are not resolved by coverage work.
No pixel-specific output correction or altered expected oracle is used.

**26 focused checks pass**:13 under default and 13 under opt-in FMA, including
frozen-profile callback/UV/error checks, all 359 GPU frames, maximum viewport,
scissors, empty spans and both windings. The three known address differences
are a regression characterization, not a passing full-fidelity gate.
[Default checks](default-tests.log), [FMA checks](feature-tests.log).
S3 no_std compilation succeeds and the stored Primitive state is256 bytes;
[this target check](target-codegen-checks.json) proves compilation/layout,
not stack peak, runtime pixel parity or gameplay FPS.

No device write or new normal release was made. Last normal build remains
v0.2.16; the preceding native row trial restored it at saved 10% volume.
The clipping path remains experimental and outside live Game. The previous
287.3 ms row measurement does not measure this new path or establish 30 FPS.
The current local probabilities and entropy implementation are unchanged.

## Reproduce

```sh
cargo +stable test --locked --offline --test gpu_profile --test gpu_profile_rows --test gpu_clipping --target-dir /tmp/wanted-clip-tests
cargo +stable test --locked --offline --features gpu-profile-s3-fma --test gpu_profile --test gpu_profile_rows --test gpu_clipping --target-dir /tmp/wanted-clip-tests
```

With `playwright-core` installed and Chrome available, make a fresh work directory
and set `WANTED_CAPTURE_ROOT` to it before running `capture.cjs`. Optional
`WANTED_PLAYWRIGHT_CORE` and `WANTED_CHROME` select their installed paths.
`--webgl2` captures the second context; `--controls --webgl2` captures the 14
controls. Outputs stay below the selected work root; existing outputs reject.
The script uses an isolated local canvas and never opens the online game.
Packaged inputs retain the exact uploaded words and original linked shader.

The archived raw-UV/domain diagnostics intentionally modify fragment output and
disable blending. They suggest further interpolation investigation but are
**not** unmodified-shader parity evidence. Recompilation can change optimization.
The actual original-shader images remain the oracle used by the Rust tests.

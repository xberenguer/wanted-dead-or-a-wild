# Triangle pipeline reference

The literal GL emitter/material/bit-state functions in `source.json` come from
[original client 1067/1.75.1](https://static-live.hacksawgaming.com/1067/1.75.1/main.js),
SHA256 `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
Offsets are Unicode string offsets. `verify_client.py ORIGINAL_MAIN_JS` checks the
whole downloaded blob and all three exact function slices. The full client is
not included in this fixture.

`driver.cjs` evaluates those functions with spies at GL calls, without replacing
the branches being checked. It compares 256 target/handedness/face/depth/write-mask
states with `driver.tsv`. It also confirms the literal vertex emitter remaps
source Z to `2Z-W`, making the six source clipping inequalities X/Y in [-W,W],
Z in [0,W]. Always disables DEPTH_TEST; an enabled depth-write mask then causes
no depth writes. This follows the [OpenGL depth-mask semantics](https://github.com/KhronosGroup/OpenGL-Refpages/blob/main/gl4/glDepthMask.xml).
The spy does not execute shaders, stencil or a GPU.

`reference.py` uses exact Python Fractions, convex-polygon coverage and independent
interpolation to compare 72 seeded rational triangles, 389 reference fragments
and 125 outer-edge ties. Rust checks non-tie coverage and values against this
reference; exact shared-edge ownership has separate full-quad tests for both
winding orders and both explicit native tie policies. These are software geometry
checks, not original GPU edge/precision goldens. The policies follow the point-center,
single-owner and perspective interpolation framework of the
[OpenGL ES specification](https://registry.khronos.org/OpenGL/specs/es/3.0/es_spec_3.0.pdf).

From repository root, compare only:

```sh
node tests/fixtures/triangle_raster/driver.cjs
python3 tests/fixtures/triangle_raster/reference.py
cargo +stable test --locked --offline --test triangle_raster
```

The scripts refuse to overwrite existing fixtures with `--write`. Rust also
checks varying-W perspective interpolation versus screen-linear depth, clipping
a negative-W vertex before division, scissor/degenerate/error behavior, all
65,536 opaque RGB565 round-trips, zero-alpha preservation and a real local paid
snapshot through retained scene objects, source UV/shader and native artwork.
The snapshot is selected for supported static symbols, not an unbiased outcome
recording or a complete game-animation implementation.

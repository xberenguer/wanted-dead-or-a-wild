# Original tile texture mapping

`symbol_scene::uv` connects current Scene/Packet material slots to original
atlas regions, retained UV properties and source shader uniforms. All 629
static/animation regions retain the actual trim coordinates, dimensions and
offsets. There is no guessed region or replacement art for unknown keys.

Properties retain nullable vector components, signed zero and non-finite
numbers. calculateUV updates only X/Y and preserves the remaining components
and repeat vector. Independent fixed width/height control margins and trim
offsets. Uniform construction follows the actual source repeat/wrap branch,
half-texel clamp bounds, domain intervals/offsets, rotation matrix and fit flag.
Explicit non-unit repeat bypasses the source Mirror rejection. Invalid numeric
metadata is preserved; it is not silently rewritten as a usable image.

`resolve` takes the actual read-only Surface slot and explicit prior property
and actor settings. Constructor defaults apply only to unchanged constructors.
A null diffuse returns no tile mapping; it does not prove a mesh is invisible
or erase other shader state. The full material mutation/shader lifecycle remains
with its owner. This adapter is not a new animation clock or Game scheduler.

Four new tests check the literal loader for all 629 keys, 1,013 source material
cases, independent Surface slots/nulls and all 22 real retained tile-animation
definitions over 1,408 controlled updates. Their actual materials pass through
the compact Scene, world/camera Packet sampler and UV resolution read-only.
All 606 host tests / 100 executables pass. Target no_std compilation passes with
warnings denied. [Exact fixture boundary](../tests/fixtures/symbol_uv/README.md).

The target has 20-byte Region records, 352-byte nullable Properties, 240-byte
Uniforms and a 616-byte Mapping. Generated region records total 12,580 bytes;
this is not a measured final firmware image-size change. Resolve/Packet wrapper
entry frames are 656 bytes, not full call-stack peaks. The API adds no persistent
scene arena; streamed scratch and actual complete material lifetimes still need
native admission. [Target layout and logs](evidence/v0.2.14-symbol-uv/README.md).

[The decoded tile shader equations](TILE_SHADER.md) now pass a separate original-code oracle. Actual GPU execution/filtering/precision, RGB565 packed-canvas
projection, raster alpha/depth/culling/stencil, full scene composition and Game
completion gates remain open. These are uniform/state comparisons, not original
GPU pixels, physical-device results or 30 FPS acceptance. No new SDK build or
flash occurred; installed normal v0.2.14 is unchanged. Public preview remains
v0.2.10 until the next scheduled v0.2.20 checkpoint.

# Source tile shader equations

`symbol_scene::shader` now implements the active vertex/fragment equations from
the original serialized MultiTileTextureShader. It accepts actual material
uniform snapshots, returns source varyings, resolves sample addresses and
combines callback RGBA values. It does not advance animation or scene state.

Rotation uses the original GLSL vector/matrix order and rotation-fit factor.
Each target has independent domain intervals, offsets and repeat. Fragment
sampling repeats within that domain, tests inclusive atlas-region bounds, then
clamps to the half-texel interior. Outside contributes zero RGBA without an
invented atlas-edge sample or fragment discard. Two targets use the source
RGBA Mix weighted by the second alpha; incoming pixelColor multiplies the result.

[Real native packed-art sampling](NATIVE_ART.md) now supplies the sampler callback. Original GPU texture/filter/LOD behavior remains separate. One/two contiguous
diffuse slots and shared shader globals must come from the actual material;
holes must not be silently packed into another slot. A mismatched varying set
or failed native texture read returns an error rather than fabricated pixels.
The full material shader lifecycle and other linked shaders remain separate.

Verification uses two independent decoders: Python consumes the entire original
2,290-byte payload, and the captured original JS parser agrees on all 70
variables, 12 functions, types, signatures and expressions. The actual GLSL
emitter and name generator settle matrix direction. A complete AST interpreter
matches native vertex, address/fetch order and RGBA across 1,536 cases. Five new
Rust tests also cover boundary/modulo behavior, the RGBA Mix distinction, error
propagation and 22 actual retained animations over 1,408 controlled updates.
That integration reads real compact Scene → Camera Packet → UV → shader state;
its texture leaf is controlled. This is not artwork/raster/GPU acceptance.

All **611 host tests across 101 executables** pass. No_std ESP32-S3 compilation
passes with warnings denied. Target sizes: Globals48B, Varyings72B, borrowed
Program56B. Wrapper entry frames: vertex160B, shade192B. These are not full stack
peaks, runtime allocations or per-pixel timing measurements.

The current implementation uses f64 equation arithmetic and target libm;
original GPU shader precision/rounding, varying interpolation and real texture filtering
are unverified. Packed 64/96 canvas conversion, triangle coverage, actual
stencil/depth/culling/blending, linked scene shaders, full Game completion and
native sustained 30 FPS remain open. [Captured original GL material selection](../tests/fixtures/scene_order/draw/source.json) also flips
culling according to render target and camera handedness; Back alone is not a
complete backend culling rule. Do not infer raster identity from these checks.

No SDK app build, flash, sound/RNG/math change or GitHub push occurred. The last
verified native image remains normal v0.2.14; public preview remains v0.2.10.

[Portable original-code fixture](../tests/fixtures/tile_shader/README.md) ·
[Validation, target layout and logs](evidence/v0.2.14-tile-shader/README.md).

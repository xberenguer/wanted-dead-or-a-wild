# Tile scene to projected draw packets

`symbol_scene::sampler` reads actual compact/unshared scene children, materials
and retained-object pose into projected quad packets. It does not move symbols,
advance clocks, allocate or change membership. Full raster/native Game wiring
remains unfinished; the installed image stays normal v0.2.14.

Transforms preserve the original quaternion operations, nonuniform/reflected
scale, source matrix multiplication order, absolute/follow/position-follow and
default matrices. Holder position, Z, visibility, attachment and emission come
from the retained object. Actor-owned rotations/scales/follow/default fields
must be supplied explicitly in Extras; constructor defaults are not an override
for active actors. No cell-center substitution or missing-texture art is used.

The sampler distinguishes parent traversal from own-mesh static visibility,
projects the original centered unit quad and UVs through the supplied Camera,
and retains actual material/pass state. Alpha depth differs from projected Z
behind the camera. Per-scene sorting uses actual layer/depth, real holder
emission and child order; prepended pass order survives exact ties. Cross-scene
scheduling, stencil assignment and texture/shader semantics stay with their
actual owners. Native symbol BLANK is not catalog DEAD_1.

All 320 original-code world/camera cases match, including bit-exact world
matrices (maximum absolute error zero). Nine JavaScript rounding cases, 512
visibility cases, original quad/UV/indices and both camera sort directions pass.
Actual retained pose/visibility/Z/emission and compact scene integration are
checked read-only. Full suite: 602 tests across 99 executables, zero failures.
These tests establish state/geometry/order, not complete pixel identity.

ESP32-S3 no_std codegen with warnings denied reports a 360-byte Packet, 32-byte
sort Key, 536-byte actor Extras and unchanged 46,360-byte compact Scene. The
sample wrapper entry frame is 1,088 bytes, sort wrapper 32; these are not full
stack peaks. Packets can be streamed rather than retaining one full packet per
mesh. Full sort scratch/lifetime capacity must be admitted before native use.

The original square-camera oracle is not a replacement for the actual round
screen fit. [Original atlas/UV property and uniform mapping](SYMBOL_UV.md) now passes a separate literal-source oracle. Shader execution, packed 64/96 canvas conversion, alpha/depth/
culling/stencil raster behavior, prototype clone/reset/blur, Spine/text/line/
tween/action composition, real completion gates and sustained 30 FPS remain
open. No SDK build, device flash, RNG/math change or GitHub publication occurs
in this source checkpoint.

[Oracle and reproduction](../tests/fixtures/symbol_sampler/README.md) ·
[Logs, target layout and source fingerprints](evidence/v0.2.14-symbol-sampler/README.md).

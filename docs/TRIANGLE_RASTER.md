# Software tile raster

`symbol_scene::raster` turns current source scene packets into RGB565 fragments.
It reconstructs homogeneous vertices from Packet world geometry and Camera,
clips all six source planes before division, applies the original quad/index/UV
sequence, resolves source culling, and interpolates source shader varyings with
perspective correction. Window depth is screen-linear. No renderer clock, RNG,
payout, retained binding or animation is advanced by drawing.

Clip storage is bounded to nine vertices per polygon. Shared clipped endpoints
use one evaluation order; triangle edges use point centers with an explicit
TopLeft or BottomLeft policy. Sink errors and nonfinite geometry are explicit;
an error can follow partial output, so callers must discard that incomplete
frame. Zero-alpha fragments still reach the caller. Actual stencil/depth/discard
state remains owned by the pass, before color commit.

The original Alpha/Always pass enables its depth-write *mask*, but the original
GL driver disables depth testing for Always. Thus it causes no actual depth
writes. This does not authorize ignoring stencil or other passes. The readonly
RGB565 color target applies normalized source-alpha RGB blending, clamps to
[0,1] and rounds to the nearest 5/6/5-bit channel. This is an explicit native
conversion; original GPU precision, subpixel coverage and framebuffer identity
are not established. [Source and independent reference](../tests/fixtures/triangle_raster/README.md).

`examples/source_raster_frame.rs` captures a genuine local paid-round static
snapshot. Actual retained ObjectState, original construction/materials, captured
square Camera and source Alpha order feed real static art through UV, shader,
raster and color target. A declared post-projection round fit preserves W/depth
and sets the native reel pitch. Existing Canvas supplies the background, cabinet,
HUD and circular mask. This is not the full original dynamic layout fitter.
Win actors are suppressed for this static snapshot; the original runtime/Game
completion lifecycle is not connected by this example.

The example renders twice and checks identical pixels plus unchanged money, RNG,
round win and visible bindings. The captured seed is selected for supported
ordinary symbols; no production odds are changed. Generate a host snapshot with:

```sh
cargo +stable run --locked --offline --features rng-self-test \
  --example source_raster_frame -- /tmp/wanted-raster-capture
```

The scalar f64 reference path has not been admitted to native frame-time, full
stack or runtime memory budgets. A complete animated scene/material coordinator,
Spine/linked shaders, stencil, production Game wiring and physical 30+ FPS remain
open. No SDK build or device flash is implied by source tests or target codegen.
[Checkpoint evidence](evidence/v0.2.14-triangle-raster/README.md).

The subsequent [bound tile painter](TILE_PAINTER.md) connects real images and
material slots to this pipeline, with exact packed-color storage for unmodified
single-texture output and full RGBA fallback for tint/two-texture cases.

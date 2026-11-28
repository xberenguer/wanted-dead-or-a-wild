# Bound tile painter and exact packed color

`symbol_scene::paint::packet` connects the existing source geometry, material UV,
real artwork, shader and triangle raster stages. It accepts the current Packet,
Camera, one/two bound material mappings and matching images. Missing, extra,
wrong-image or holey diffuse slots fail before drawing; bindings are never
compacted and no frame is selected from elapsed time.

The pixel callback supplies the actual incoming pixelColor. A single texture
with exactly white input can retain its native RGB565/alpha8 sample. Tinted
pixels, modified alpha and two textures retain the existing complete tile-shader
RGBA operations. In particular, the source second-texture RGBA Mix is not
replaced by ordinary source-over. Later linked shader stages still belong to
the caller; packed output can be normalized when a later stage requires it.

The sink receives every covered fragment, including zero alpha, plus its depth,
coordinates, facing and interpolated varyings. The caller applies actual pass
stencil/depth/discard tests and any remaining shader stages before committing
color. `Color::blend` only writes RGB565 color. The painter does not invent pass
state, draw order, scene membership, animation updates or a Game completion
callback. An error may follow partial output, so discard the incomplete frame.

The packed color optimization changes no texture address or coverage arithmetic.
For source channel S, destination D, maximum M (31 or63) and stored alpha A:

```
round(((S/M)*(A/255) + (D/M)*(1-A/255))*M)
    = floor((S*A + D*(255-A) + 127)/255)
```

The integer numerator divided by odd255 cannot land on a half-integer. Products
fit u32, and exhaustive comparisons against the previous normalized f64 path
cover all1,572,864 source/destination/channel/alpha combinations. Alpha0 preserves
the destination; alpha255 copies the original word. This is exact equivalence
to the declared native RGB565 color policy, not recovery of original GPU color
precision or filtering.

`Image::sample_packed` retains real stored color/alpha before normalization.
Independent packed-art fixtures check all629 images through10,064 sample points
and75 partial-alpha points across all25 sticky frames. The single-texture address
specialization is also checked against the original AST fixture addresses; two
textures and inconsistent varyings are rejected by that specialization.

The actual paid-round host snapshot now runs both the previous floating color
path and the production painter. All466×466 RGB565 words and all138,140 covered
fragments agree, and repeated drawing leaves money, RNG and retained bindings
unchanged. Controlled real-art tests also retain per-fragment tints/alpha,
partial-alpha two-texture mixing, all zero-alpha fragments and explicit errors.

The painter has no persistent arena and does not own image decode scratch. It
borrows the existing material uniforms without per-slot copies and retains the
existing scalar f64 geometry path.
Original GPU filtering/precision, full linked shaders, complete scene/Game
lifecycle, native stack/memory admission and sustained physical30+FPS remain
unverified. This source optimization has not been flashed.

[Checks, target assembly and frame evidence](evidence/v0.2.14-packed-painter/README.md).

The subsequent [exact row traversal](SPAN_RASTER.md) reduces coverage work while
retaining full fragment bits and uses the painter's existing image/shader path.

An opt-in [bounded native sampler](BOUNDED_SAMPLING.md) encloses image coordinates
with f32 arithmetic, retaining the reference lookup at every uncertain boundary.

An experimental [whole-region address path](REGION_MAPPING.md) reuses proven
integer texture mappings for eligible white, single-texture color-only draws.
The default full-fragment painter remains available for actual metadata and
linked-shader/pass ownership; native timing of the new batch path is pending.

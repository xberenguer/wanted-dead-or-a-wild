# Exact native row color composition

`paint::packet_blend_white_regions` is an experimental direct color compositor.
It uses the existing prepared triangle, exact row coverage, real image binding
and whole-region address certificate. It does not select an animation frame,
advance a clock, change a pose or invent a texture coordinate.

This entry is eligible only for the original INITIAL_PASS, one texture and an
unchanged white incoming pixel, with no material or inherited stencil effects
and no other linked color stage. Local incompatible pass/stencil/binding state
is rejected before drawing. The caller must establish the remaining pipeline
ownership and draw order. Use the full painter for actual fragment callbacks,
depth/stencil operations, tints or linked shaders. The existing callback APIs
retain every covered fragment, including transparent samples.

For an eligible color-only draw, transparent output has no target effect.
A certified covered row is intersected with its exact shader mask and stored
native image canvas. Offsets use checked integer ranges; each image/target row
is validated before access. The image format is selected once per row, rather
than repeating mask/address/format/target checks for every covered pixel:

- Native words and byte-pairs copy opaque colors and preserve destinations for
  the original 0xf81f transparency key.
- RGB565A8 keeps the stored alpha. Its 0xf81f color is valid opaque artwork when
  alpha 255, not a color key. Alpha 0 preserves the target; partial alpha uses the
  same exhaustively checked integer channel operation as scalar composition.

No large row cache or persistent arena is added. Audio polling remains bounded
by the covered row work; no per-pixel event callback is part of this API. Logical
geometry/admission counts include every covered fragment, including color no-ops.
If the address certificate fails, the exact existing Fragment/shader/image lookup
and scalar color blend are used. An error still requires discarding the frame.

All 629 real images are checked against scalar composition, including repeated,
rotated, projective and clipped cases, on a varied-color target. Additional
checks cover exact raw key/A8 behavior, invalid row ranges and unsupported pass/
stencil/target ownership before writes. The full 647-test suite and unchanged
historical paid-round framebuffer verify output and state preservation. This is
native RGB565-policy equivalence, not original GPU filtering/precision identity.

The linked diagnostic Image::blend_row has a 48-byte entry and only integer pixel
instructions. Its three indirect error calls resolve to slice_index_fail; it
has no floating helper on the pixel path. This leaf inspection is not a complete
stack-peak or frame-time proof. Native comparison/restoration evidence is recorded
in [the row trial](evidence/v0.2.14-row-compositor/README.md).

The source pipeline still needs native frame-budget validation across moving
animations, complete linked-stage/scene/Game integration, stack/memory admission
and optical acceptance before being adopted in the playable build.

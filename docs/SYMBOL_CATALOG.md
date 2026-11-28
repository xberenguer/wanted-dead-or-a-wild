# Original symbol frames and retained catalog

The regular native frame pack now contains 14 original atlas sequences and 583
timeline frames: the existing 415 low/high frames plus 168 WILD and free-spin
symbol frames. All existing low/high frame bytes and decoded pixel checksums are
preserved. MULTIPLIER uses the WILD sequence, as in the original client. DUEL's
zero-scale placeholder and the native BLANK sentinel stay out of the ordinary
frame painter.

`symbol_catalog::Catalog` supplies the mutable descriptor/definition bank for the
retained SymbolAnimator. The literal original getAnimations capture defines its
22 tile entries, shared atlas sequences, separate descriptor objects, style flags
and ten separate Spine names. `texture(Tile)` maps retained animation-frame keys
to the actual regular frame/index or the existing streamed sticky frame/index.
Static materials, scene element identities, transforms and Spine playback stay
with their owners; this is not a complete drawing scene.

The existing Canvas frame painter can now render an awarded WILD from the real
sequence instead of leaving it static. The three free-spin sequences are packed
and available; adding their frames does not by itself implement all original
scatter-landing or transition callbacks. Full source-timed parent/renderer/Game
integration remains pending. The fallback elapsed-time painter still has its
existing end-hold behavior.

The conversion matches the existing pack: reconstruct original 350×350 trim
offsets, use the declared fractional projection to a 96×96 canvas, quantize to
255 palette colors plus transparency, convert to RGB565 and threshold alpha at 90.
This preserves the existing renderer's format; it is not original GPU or alpha8
identity. The separate sticky/payline texture path retains its own alpha format.

`assets/symbol-projection.json` is the canonical current metadata.
`assets/win-animations.json` now agrees with it instead of describing the obsolete
64-pixel/493,200-byte pack. The current pack is 1,027,116 bytes. Source URLs and
hashes for the additional textures and atlases are recorded in the projection
metadata and checkpoint evidence.

```sh
# With the pinned KTX2/atlas files transcoded to the declared RGBA inputs:
python tools/extend_symbol_pack.py /path/to/reference
node tests/fixtures/symbol_catalog/probe.cjs
python3 tools/generate_symbol_catalog.py
```

Both generators compare by default; --write adopts reviewed output. The base
pack is hash-pinned and preserved before append. Full symbol reprojection requires
`tools/project_symbols.py --additional-reference` so it cannot silently discard
the extra sequences. Regeneration needs Pillow; the checked run used 13.0.0.

[Original constructor fixture](../tests/fixtures/symbol_catalog/README.md) and
[v0.2.14 evidence](evidence/v0.2.14-symbol-assets/README.md) distinguish source
capture, pixel checks, host asset inspection, compiled firmware and device checks.

The new [tile-scene owner](SYMBOL_SCENE.md) supplies concrete local node/material and child-order storage for this catalog. It is source-only; combined native memory, world rendering and full Game integration remain pending.

# Original atlas addresses to native packed art

`reference.py` independently decodes the current static RGB565, palette/RLE
regular animation and dictionary-LZ4/RLE RGB565A8 sticky packs. It does not call
Rust. Exact original region metadata comes from the adjacent symbol_uv fixture.
Projection inversion uses the existing declared round-layout cell pitches and
512 source pixels per world unit. Static64 and animation 96 share the same source
pixel scale; their canvas centers/crops differ. They are not scaled by64/96.

The 10,064 coordinate/pixel samples cover all 629 images (21 static,583 regular,
25 sticky),16 pixel centers each. Additional 75 samples choose partial-alpha
pixels in every sticky frame. These compare real converted asset bytes, not
original GPU texture filtering or framebuffer rasterization. Native lookup is
nearest on already-prefiltered packs. Static/regular art retains the existing
palette/RGB565/binary-alpha policy; sticky samples preserve stored RGB565A8.

The four extra static `DEAD_2`–`DEAD_5` images are separate original variants, not aliases
of `DEAD_1`. `tools/pack_static_extra.py` uses a dependency-free, CRC-checked PNG
reader to compare their packed bytes against the checked-in projected PNGs.
The source-atlas/raw-RGBA hashes, region geometry, projection and PNG hashes are
recorded in assets/static-extra.json. All four were additionally compared with
a fresh projection from the frozen original RGBA atlas during adoption.

Commands from repository root compare without modifying any goldens:

```sh
python3 tools/pack_static_extra.py
python3 tests/fixtures/native_art/reference.py
cargo +stable test --locked --offline --test native_art
```

The reference writer refuses to overwrite existing sample files. CLI output
separates nonzero/partial-alpha coverage. Compare-only commands are included in
the local host CI workflow; a remote CI result is not implied.

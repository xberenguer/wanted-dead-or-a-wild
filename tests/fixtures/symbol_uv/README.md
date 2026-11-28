# Original tile-material UV oracle

The pinned original 1.75.1 client SHA256 is
2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d.
Eight literal functions cover atlas-item loading, nullable backing/vector
conversion, TileRenderProperties, calculateUV and updateShaderValues.
`probe.cjs` checks their hashes and evaluates those actual functions.

`atlas.json` preserves exact downloaded bytes/hashes/URLs for 16 atlases and
629 regions: 21 static symbols plus 608 animation frames. The source loader
converts bottom-relative atlas offsets into top-relative dy. All captured
regions are unrotated; generation rejects changed rotated/multipage formats.
Native keys are explicit catalog IDs, not original GPU texture identities.
`regions.tsv` is produced by the literal loader, not by the Rust generator.
`routes.tsv` independently checks every animation key against the actual catalog.

The 1,013 cases cover every region at original 350x350 fixed dimensions and
384 property variants: independent null/zero/negative/fractional/NaN/infinite
dimensions, clamp/repeat/mirror, explicit repeats, rotation/fit and nullable
Z/W components. calculateUV rewrites only X/Y; Z/W and all repeat components
survive. Source mirror checking is bypassed when explicit repeat is non-unit.
No cleanup or numeric normalization is inferred from a rendering error.

Each cases.tsv row contains 19 inputs, 20 nullable property values and either
an error marker or a success marker plus 30 uniform values (70 columns for success). Finite values
are checked within 1e-14*(1+abs(expected)); zero/infinity signs and null presence
are exact, NaNs are classification-compared. Trig comes from target libm.

Controlled leaves: plain vector/point constructors, atlas subtexture storage, property-map traversal and shader
uniform storage. The original shader's execution, texture filtering, UV rotation
fit sampling, alpha discard, GPU raster/depth/stencil and packed RGB565 canvas
conversion are outside this oracle. A uniform match is not a pixel comparison.

From the repository root:

```sh
node tests/fixtures/symbol_uv/probe.cjs
python3 tools/generate_symbol_uv.py
cargo +stable test --locked --offline --test symbol_uv
```

Optionally verify original downloads without network access:

```sh
python3 tools/generate_symbol_uv.py --client /path/to/main.js \
  --atlas-dir /path/to/atlas-directory --atlas-dir /path/to/another-directory
```

Default generation compares. Only --write changes generated Rust metadata;
the JavaScript writer refuses to overwrite existing golden files. Replays are
included in the host CI workflow. A workflow edit is not a remote CI run.

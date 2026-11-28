# Original tile world/camera oracle

`source.json` captures 12 literal functions from the pinned original 1.75.1
client (SHA256 2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d).
`probe.cjs` checks their hashes and compares all checked-in expected bytes.

The 320 cases cover non-unit quaternions, nonuniform/reflected scales, ordinary,
absolute, follow, position-follow and default transforms. Each TSV row contains
87 input fields followed by 40 world/origin/depth/vertex/projection outputs.
Matrices are supplied synchronized; history/velocity update is outside scope.
The square Camera matrix comes from the adjacent original-code camera fixture;
it is an oracle input, not the admitted physical round-screen projection.

Nine rounding cases preserve JavaScript negative-half/negative-zero behavior.
Two alpha-sort cases cover normal/reversed camera depth; pass entries are
prepended before the literal original sort. `visibility.tsv` evaluates all 256
low flag patterns with computingStatic off/on, distinguishing child traversal
from the mesh's own emission. Static parents can traverse while their own mesh
is suppressed. Primitive fixtures use the original centered quad, UVs/indices.

Controlled leaves: primitive storage, synchronized source matrices, flag/pose
inputs, child/mesh emission spies. This does not validate a GPU, texture shader,
UV atlas transform, depth buffer, raster coverage or complete Game scheduling.

From the repository root:

```sh
python3 tools/capture_symbol_sampler.py --client /path/to/original/main.js
node tests/fixtures/symbol_sampler/probe.cjs
cargo +stable test --locked --offline --test symbol_sampler
```

Capture compares by default. `--write` explicitly captures source; the JavaScript
writer refuses to overwrite existing golden output. Native tests consume the
same TSV bytes through actual compact scene and retained object state.

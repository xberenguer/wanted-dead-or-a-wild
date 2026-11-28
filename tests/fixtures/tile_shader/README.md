# Original MultiTileTextureShader oracle

The frozen 1.75.1 client SHA256 is
2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d.
`shader-audit.json` retains its complete serialized shader and independent
decode: **2,290 bytes, 70 variables, 12 functions**. The decoder consumes every
byte and compares every variable, qualifier, type and expression. The literal
original JS parser independently agrees, including function signatures/arguments,
parent links and complete bodies. This does not initialize the original game.

The original GLSL emitter and global-name generator also execute. They emit
`p *= mat2(column0, column1)` for the real vector/matrix type pairing. GLSL's
column constructor and row-vector multiply therefore determine rotation; the
sampler does not guess a matrix transpose. Normative semantics:
[Khronos GLSL specification](https://registry.khronos.org/OpenGL/specs/gl/GLSLangSpec.1.40.pdf).
`shader-readable.txt` is a compared decoded view, not new original source.

`eval.cjs` evaluates the complete decoded AST with local value scopes and source
helper calls. `cases.cjs` obtains uniforms from the separately frozen literal
TileMaterial functions, then exercises 64 material configurations, one/two
textures and 12 UV inputs: **1,536 cases**. Expected data retains vertex outputs,
texture-fetch order/coordinates and final RGBA. The texture callback is an
explicit analytic leaf; these are not original-art pixels. Rust compares finite
values within 2e-13*(1+abs(expected)). Arithmetic is double, not GPU float32 parity.

The source uses GLSL floor-based Mod within each domain, inclusive tile bounds,
then half-texel clamp. The second texture uses Mix on all RGBA with its own alpha
as the weight, followed by incoming pixelColor multiplication. This differs from
ordinary source-over alpha. The tile fragment does not itself add discard,
framebuffer blending, stencil/depth writes or filtering. Linked material/scene
stages remain separate.

Controlled leaves: enum/type/storage constructors, parser byte input, GLSL
keyword storage and variable names, vector arithmetic/GLSL builtins in the AST
interpreter, analytic texture fetches. Original source functions and payloads
are captured verbatim and hash-checked. Actual GPU linking/execution, precision,
interpolation, filtering/LOD, art sampling, raster coverage and physical FPS are
outside this fixture. Standalone GLSL emission is not a complete linked shader.

From the repository root, all commands compare without rewriting goldens:

```sh
python3 tests/fixtures/tile_shader/decode.py
python3 tests/fixtures/tile_shader/pretty.py
node tests/fixtures/tile_shader/parser.cjs
node tests/fixtures/tile_shader/glsl.cjs
node tests/fixtures/tile_shader/cases.cjs
cargo +stable test --locked --offline --test tile_shader
```

Optional original-client verification:

```sh
python3 tests/fixtures/tile_shader/decode.py --client /path/to/main.js
```

The explicit case writer refuses to overwrite existing goldens. Compare-only
replays are included in the local host CI workflow; no remote CI run is claimed.

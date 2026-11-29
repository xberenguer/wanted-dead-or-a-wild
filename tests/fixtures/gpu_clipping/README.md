# Original shader clipping oracle

`original.rle` losslessly encodes all 359 actual GPU readbacks: the existing345
captured uploaded-word cases plus14 declared six-plane controls. WebGL1 and
WebGL2 agree for all 345 captured cases, including the previously excluded122
viewport crossings. The14 controls use the original shader with explicitly
constructed diagnostic matrices/UVs; they are not original gameplay poses.

The original vertex/fragment shader is `../gpu_profile/program.json`; captured
inputs remain `../gpu_profile/cases.bin`. `controls.bin` contains header
`WTCC0001`, little-endian count14, then88 Float32 words/case:20 globals,
32 vertex parameters and36 fragment parameters. The common primitive is the
existing source quad, with six indexed vertices.

RLE layout: `WTCLIP01`, LE u32 case count359 and pixel count217156; then359
LE u32 triples (case ID, payload offset relative to end of directory, byte count).
A case payload repeats LE u32 zero-pixel skip and nonzero-pixel count, followed
by the literal RGBA8 nonzero run. Continue until217156 pixels are accounted for.
Only all-zero RGBA pixels are skipped; no quantization or image conversion occurs.
`metadata.json` preserves each original uncompressed GPU SHA256 and capture hashes.

The [fragment precision correction](../../../docs/evidence/v0.2.16-fragment-precision/README.md)
matches every pixel in all359 frames with this unchanged oracle. The earlier
three adjacent-texel discrepancies at cases186/202/210 were closed by separately
rounded fragment-plane evaluation. This captured encoded-atlas result does not
establish complete game fidelity. Filtering,
original artwork, alpha/tint/pass state, eye-plane crossings and native gameplay
performance remain separate requirements. The normal installed game is unchanged.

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

Coverage matches in all 345 captured cases. Three adjacent-texel discrepancies
remain at cases 186/202/210; only202 belonged to the earlier fully visible subset.
The14 controlled frames match every pixel. Passing the regression
characterization does not mean the complete fidelity gate is true. Filtering,
original artwork, alpha/tint/pass state, eye-plane crossings and native gameplay
performance remain separate requirements. The normal installed game is unchanged.

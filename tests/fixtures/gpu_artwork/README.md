# Original shader artwork oracle

The 25 source-uniform draws use a declared local paid-board symbol scene, the
unmodified original linked shader, and the genuine 2048² symbols atlas decoded
to RGBA8. These are shader replays, not recorded original-game outcomes.
[Capture and comparison evidence](../../../docs/evidence/v0.2.16-artwork-profile/README.md).

`preblend.rle` preserves 25 individual RGBA32F, blending-disabled readbacks.
`paid.rle` preserves the complete RGBA8 alpha-blended symbol pass. The fresh
WebGL2 byte control matches the earlier WebGL1 reference SHA256 exactly:
`3699edb849d5333dd38968f7d752c32c226f8bcf93c6b9806d4646628d86795c`.
These are raw original-shader outputs, without CPU corrections or image conversion.

RLE headers are 8-byte magic `WTARTF01` or `WTARTP01`, then little-endian u32
frame count, pixel count 217156 and pixel stride 16/4. Each frame has a 12-byte
directory entry: ID, offset from end of directory, payload length. Payloads
repeat u32 zero-pixel skip, u32 literal-pixel count, and exact literal bytes.
Only pixels whose entire 16/4-byte representation is zero are skipped. Float
payloads retain original little-endian IEEE754 words, without quantization.

`texels.bin` is an exact sparse subset of the original RGBA8 source atlas:
magic `WTARTX01`, u32 count 79688, width 2048, height 2048, then sorted pairs
of u32 linear texel index and four RGBA8 bytes. The index is `y*2048+x`.
The fixture contains every source texel read by both the old and corrected
renderer in this scene. Its bytes are copied from the atlas at those indices;
they are not generated colours or fitted outputs. Missing texels cause an error.
The source atlas and all fixture hashes are in [metadata.json](metadata.json).

The regression compares all 21,715,600 preblend Float32 words and all 217,156
final RGBA8 pixels. This does not prove other compressed texture formats,
complete scene/pass ownership, physical display colours or gameplay FPS.

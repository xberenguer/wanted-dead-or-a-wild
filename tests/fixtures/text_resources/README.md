# Original countup resources, measurement and fitting

This compare-only fixture executes literal original client 1.75.1 methods
(client SHA256 `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`).
It extends the pinned text-entity and NumberElement harnesses in memory; their
source files and frozen corpora are never edited. `source.json` records the
additional original update, fit, reset, clone and hidden-bounds behavior.

The 42 existing widget cases run in three explicitly configured model/camera
environments: centered and scaled to fit, translated at the camera edge, and
reflected with unequal model scales. All 6,957 frames retain actual formatted
glyph strings, font-plane geometry, live transforms, hidden measurement clones,
cached world bounds and the fitted position container. Clones copy the source
Number transform and attach beneath that live Number, rather than replacing it.
There are no guessed string widths. Zero-scale initial bounds are retained.

`pixels.py` independently decodes the original RGBA PNGs with Python's standard
library, validates PNG checksums and metadata CRCs, then composes 17 selected
source frames with explicit f32 sampling/blending into RGB565. These include
fitting, multiplied countups, reflected scales and bright outer color pulses.
`pixel-frames.bin` losslessly stores every pixel; Rust checks all 217,156 pixels
in each frame, not just a checksum. This is an independent PNG CPU reference
driven by original-code poses, **not original Heaps/GPU identity**. The declared
affine test camera and RGB565 background are controlled fixture inputs.

The portable geometry leaves use diagonal affine TRS and real font-plane
bounds. Scene/resource factories, camera bounds and model transforms are
explicit harness inputs. The native adapter currently accepts axis-aligned
text projection and rejects shear/rotation. This fixture does not prove natural
game admission, original server ordering, other cinematic handlers, audio,
native compositor integration, device performance or physical acceptance.

```sh
python3 tests/fixtures/text_resources/replay.py target/text-resource-source
cargo +stable test --locked --test text_resources --test text_fit
```

Replay checks its manifest and both inherited manifests, exports only to a
fresh directory in repository `target/` or workspace `work/`, and compares bytes
without overwriting a source baseline. Existing paths and symlink components
are rejected. PNG provenance and exact selected source-trace hashes are in
`pixels-source.json`.

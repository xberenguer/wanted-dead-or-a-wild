# Compact asset render fixtures

These54diagnostic surfaces are produced by the Rust port, not54original-game
screenshots or physical recordings. Some fixtures set state directly to cover
render paths; they are not alleged natural gameplay. The original utility
Startup/Credits screens are local approved UI, not original game splash screens.

The work-only oracle compared every pixel from the unmodified source snapshot,
the adapted full-bank API and the compact route before freezing surfaces.tsv.
The portable test performs no file writes and asserts current full/compact pixels
match and retain those frozen CRCs. Genuine independent source ROI/atlas/golden
checks remain in the separate compact_* tests. provenance.json pins source and
asset hashes. This establishes renderer/storage regression parity, not original
GPU, outcome math, native FPS, I/O latency or complete gameplay fidelity.

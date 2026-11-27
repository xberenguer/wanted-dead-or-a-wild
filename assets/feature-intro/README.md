# Duel static introduction plate

This is a static milestone, not the completed animated introduction. It uses
the genuine Duel background, the correct mascot pose3, VS emblem, source font
atlases, English wording, and palette. The dialog is fitted for the round
screen. The source camera projection and font conversion are recorded in
projection.json; source.json records provenance and hashes.

The independent source-art565 golden is the packing input. Reproduce and compare
with `python tools/pack_feature_intro.py` using Python lz4. The target stores
duel.bin at 0xd1b000 and loads it into a separate immutable PSRAM appendix before
audio starts. The executable includes only its 64-byte identity header.

Moving mascot, original fades, and all remaining feature introductions are
still outstanding. This file does not assert pixel-identical original GPU
rasterization or completed feature coverage.

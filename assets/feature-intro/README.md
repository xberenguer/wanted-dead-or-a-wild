# Duel static introduction plate

This static milestone uses the genuine Duel background, correct mascot pose3,
VS emblem, source font atlases, English wording and palette. The layout is the
literal original CameraFit for a466-square viewport, preserving the original
anchors,90/170/50/60 text styles, three-line body and trimmed VS350canvas.
The user selected this middle reference preview. No additional circular fit,
independent role placement or enlargement is applied: all40,560 nonzero dialog
alpha pixels already fit the circle, including over15 pixels of reserve.

projection.json records literal text/camera replay, source identities, visibility
proof and CPU-MSDF/outline conversion limits. source.json records hashes. The
independent source-art565 golden is the packing input. Reproduce and compare
with `python tools/pack_feature_intro.py` using Python lz4. The target stores
duel.bin at0xd1b000 and loads it into a separate immutable PSRAM appendix before
audio starts. The executable includes only its64-byte identity header.

This does not yet animate the four-second mascot loop or reproduce the original
fades/flicker, audio and complete transition choreography. CPU conversion and a
single pose do not establish original GPU pixel or complete animation parity.

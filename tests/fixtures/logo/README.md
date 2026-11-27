# Genuine green logo mask

3322 one-byte mask samples in row-major151×22 ROI at(161,85);942 selected actual green-letter pixels. Derived from the genuine1007×1052 reel_bg.png (SHA256 e214f19b16099c961c3030921dbabf6502fd4ad26f73371cb545bf95c39e9981), projected exactly as the unchanged native cabinet in pack_assets.py at61×55 pitch/cabinetcenter233,224, bicubic. The mask is a lower-bound subset of lettering, not invented art. Pixel predicate: alpha≥90,G≥60,G≥R+12,G≥B+5 in semantic ROI[135,85,335,108).

Source-backed alignment/follow/camera evidence and reproducible generator: work/green-logo-alignment/. The test compares these source-derived letter pixels to the immutable packed background, across real rolling stages and two alternating exchange buffers. Real win/VS/sticky effects are intentionally outside this ordinary-moving-strip test.

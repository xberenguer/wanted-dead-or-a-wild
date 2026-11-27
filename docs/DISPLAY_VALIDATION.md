# Display validation

This records observed evidence and a read-only driver audit. It does not claim the whole game is tear-free or always runs above 30 FPS.

## Recorded installed v0.2.2 result

[release/verification-v0.2.2.json](../release/verification-v0.2.2.json) and [release/device-timing.log](../release/device-timing.log) record the hash-verified installed build. Autoplay continued from a saved Train intro through ten free spins and the summary into base play, then stopped on command. Its 1,562 steady reel-display completion intervals averaged 27,502 microseconds (36.36 FPS), with a worst interval of 33,708 microseconds and zero audio underruns. The user's 3% volume was preserved. Full and scene-change transfers are excluded, and the result does not establish a 30 FPS minimum for every frame.

v0.2.3 is installed and device-tested. It passed 122 host/standalone checks. The new Volume editor preserved 1% while music was enabled. Its recorded steady run spans 654 panel-completion intervals: 26.772 ms average (37.35 FPS), 30.952 ms worst, and zero audio underruns. Full/scene changes are excluded. See [its verification](../release/verification-v0.2.3.json). Startup TE measurements are recorded separately: 32 samples, 16.876 ms average period, 0.627 ms high pulse, and 15 µs maximum polling gap; the screen was black and amplifier muted, then TE was disabled. This establishes timing evidence, not an optical tearing fix or a live-content rate guarantee.

## Historical v0.2.1 hardware result

[release/verification-v0.2.1.json](../release/verification-v0.2.1.json) and [release/device-timing-v0.2.1.log](../release/device-timing-v0.2.1.log) record a short base-game autoplay test on the Waveshare ESP32-S3-Touch-AMOLED-1.75C:

| Measurement | Recorded result |
| --- | --- |
| Consecutive steady reel-only panel-completion intervals | 338 |
| Average completion interval | 26,800 microseconds, equivalent to 37.31 FPS |
| Worst recorded completion interval | 27,652 microseconds |
| Audio underruns | 0 during the recorded run |
| Volume and music | 2%; music disabled |

These are actual transfer-completion intervals, not producer/render-start or queued-frame intervals. Consecutive reel-only updates are counted; full/Game updates break the measured motion sequence. The log covers roughly 15 seconds from boot and does not establish extended stability, all bonus paths, music-enabled load, minimum scanout FPS, or visual freedom from tearing. The hardware itself scans its display memory asynchronously; completion of a write is not proof that an entire image appeared simultaneously.

## Panel addressing and transfer audit

The CO5300 has a native 466 by 466 canvas. The driver applies a software 90-degree rotation and a six-column controller offset. The current canonical reel rectangle is logical `(80, 103, 305, 275)`, mapping to native `(88, 80, 275, 305)` in the unflipped orientation. Cabinet geometry remains unchanged for the v0.2.3 readability update.

The earlier audit below used logical `(70, 70, 327, 327)`, containing the then-current 325-square grid and frame, mapping to native `(69, 70, 327, 327)`. Its seven-row edge-tile discussion is historical geometry evidence, not the current reel bounds.

The transfer uses native tiles up to 64 by 56 pixels. Host checks cover all 217,156 framebuffer pixels, both orientations, RGB565 byte order, partial-rectangle bounds, and edge tiles. All seven checks passed during the read-only audit on 2026-11-27. This supports the packing/address calculation; it does not test panel electrical timing or scanout.

Native tile rows advance first in 56-pixel steps, with 64-pixel columns inside each row. Under software rotation, each logical 56-pixel-wide band is updated from its bottom toward its top. The final native-width-seven tile maps to logical rows 70 through 76. Those top seven rows are written last within each band; they are not omitted by the bounds calculation. A visible defect matching that region could be a timing artifact, but the ordering alone does not identify the reported glitch's cause.

Relevant source: [panel.rs](../firmware/src/panel.rs), [round_panel_layout.rs](../firmware/src/round_panel_layout.rs), and [panel_worker.rs](../firmware/src/panel_worker.rs). The standalone host commands are in [RELEASE_PROCESS.md](../RELEASE_PROCESS.md).

## Synchronization signal

The [official Waveshare 1.75C schematic](https://files.waveshare.com/wiki/ESP32-S3-Touch-AMOLED-1.75C/ESP32-S3-Touch-AMOLED-1.75C-schematic.pdf), page 1, routes `LCD_TE` to **GPIO13**, with the display connector J3 pin 11. This was checked visually against the rendered schematic. Other similarly named Waveshare boards have different reset and peripheral assignments; use the 1.75C schematic for this port.

The original [Chipone CO5300 datasheet V0.01 (2023)](https://18746902.s21i.faimallusr.com/61/1/ABUIABA9GAAggJegswYo_KfH_AY.pdf), sections 5.3, 7.5.28, and 7.5.35, pages 31, 33, 170, and 180, documents:

- TE output defaults off after reset.
- Command `0x35` with parameter `0x00` enables vertical-blanking information; a high signal corresponds to the blanking interval.
- Command `0x44` selects a scan-line position; a changed setting takes effect in the following frame.
- The timing figure uses 60 Hz as an example. It is not a measurement of this board's configured refresh rate.

At the audit, the port did not enable `0x35`, acquire GPIO13, or wait for TE. The manufacturer's bundled Arduino CO5300 initialization also leaves its TE-enable operation commented out, and the local ESP-IDF Brookesia example explicitly selects no tear avoidance. These examples do not prove the current artifact is tearing.

## Next physical check

1. Capture the complete owned framebuffer during the affected reel phase, and compare its top boundary with what appears on the physical panel. If the boundary defect is already in the framebuffer, correct rendering before assessing TE.
2. After the render boundary fix, observe normal and turbo motion, stopping, overlays, and all five reel tops on the actual device. Record whether the defect persists and whether it follows native tile boundaries.
3. If a scanout artifact remains, measure GPIO13's period/polarity after enabling TE and compare transfer duration and native scan order. Test synchronization without hiding its effect on completion cadence or audio.
4. Re-measure panel completions and audio under the changed code and required bonus cases. A single TE wait does not guarantee tear-free output when a write spans more than a measured refresh interval. Use the measured scanout timing to choose a transfer strategy.

No TE hardware measurement or synchronization fix is claimed by this audit. The top-row report remains an open physical-validation item until the corrected build is observed.

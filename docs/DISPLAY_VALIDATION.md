# Display validation

This records observed evidence and a read-only driver audit. It does not claim the whole game is tear-free or always runs above 30 FPS.

Current v0.2.17 framebuffer/functional checks do not close the user’s optical top-edge/tearing report. [Checkpoint](evidence/v0.2.17-checkpoint/README.md) · [Resume priorities](HANDOFF.md).

## Historical v0.2.4 transfer audit

The CO5300 has a native 466 by 466 canvas. The driver applies a software 90-degree rotation and a six-column controller offset. The canonical reel rectangle is logical `(80, 103, 305, 275)`, mapping to native `(88, 80, 275, 305)` in the unflipped orientation. Cabinet geometry remains unchanged from the v0.2.3 readability update.

The current driver sets one native CASET/RASET address window, starts RAMWR, and advances through whole native rows with repeated RAMWRC payloads. Two independent 4 KiB internal-SRAM DMA buffers alternate: the CPU packs the next strip while the previous buffer is owned by the active transfer. The final strip is drained before the framebuffer can be reused. A full window takes 117 strips; the reel window takes 44, including its final four-row strip. Both orientations, endian packing, clipping, continuous GRAM addressing, and short-buffer reuse have host coverage in `tests/panel_stream.rs` and its included pure packing tests.

The panel worker measures actual completion intervals for consecutive reel-only transfers. It also retains a separate VS interval counter. Full/Game updates break these measurement sequences; stalls within measured sequences remain included. Current v0.2.17 image hashes and checks are in [release/current.json](../release/current.json); [native bonus counters](evidence/v0.2.17-checkpoint/bonus-checks.json) keep their partial-transfer scope. [release/verification.json](../release/verification.json) is historical. These measurements describe transfer completions rather than simultaneous optical scanout.

The current startup routine measures TE on a black frame with the amplifier muted, then explicitly disables TE before gameplay. No live-content TE wait or changed refresh/scan-direction setting is applied. USB captures show the owned framebuffer and can establish software rendering boundaries; they cannot establish optical tearing, color calibration, or the physical display's scan mapping. Physical normal/Turbo/VS acceptance remains a separate check.

## Historical installed v0.2.2 and v0.2.3 results

[release/verification-v0.2.2.json](../release/verification-v0.2.2.json) records that hash-verified installed build. Autoplay continued from a saved Train intro through ten free spins and the summary into base play, then stopped on command. Its 1,562 steady reel-display completion intervals averaged 27,502 microseconds (36.36 FPS), with a worst interval of 33,708 microseconds and zero audio underruns. The user's 3% volume was preserved. Full and scene-change transfers are excluded, and the result does not establish a 30 FPS minimum for every frame.

v0.2.3 was installed and device-tested. It passed 122 host/standalone checks. The new Volume editor preserved 1% while music was enabled. Its recorded steady run spans 654 panel-completion intervals: 26.772 ms average (37.35 FPS), 30.952 ms worst, and zero audio underruns. Full/scene changes are excluded. See [its verification](../release/verification-v0.2.3.json). Startup TE measurements are recorded separately: 32 samples, 16.876 ms average period, 0.627 ms high pulse, and 15 µs maximum polling gap; the screen was black and amplifier muted, then TE was disabled. This establishes timing evidence, not an optical tearing fix or a live-content rate guarantee.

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

## Historical tiled-transfer audit

The earlier audit used logical `(70, 70, 327, 327)`, containing the then-current 325-square grid and frame, mapping to native `(69, 70, 327, 327)`. It examined native tiles up to 64 by 56 pixels. Its seven-row edge-tile discussion describes that historical driver and geometry; the current RAMWRC strip path is described above.

The seven host layout checks cover all 217,156 framebuffer pixels, both orientations, RGB565 byte order, partial-rectangle bounds, and edge tiles. They passed during the read-only audit on 2026-11-27. This supports packing/address calculations; it does not test panel electrical timing or scanout.

In that older implementation, native tile rows advanced first in 56-pixel steps, with 64-pixel columns inside each row. Under software rotation, each logical 56-pixel-wide band was updated from its bottom toward its top. The final native-width-seven tile mapped to logical rows 70 through 76. Those top seven rows were written last within each band and were not omitted by the bounds calculation. This old ordering did not establish the cause of the reported physical artifact.

Relevant source: [panel.rs](../firmware/src/panel.rs), [round_panel_layout.rs](../firmware/src/round_panel_layout.rs), and [panel_worker.rs](../firmware/src/panel_worker.rs). The standalone host commands are in [RELEASE_PROCESS.md](../RELEASE_PROCESS.md).

## Synchronization signal

The [official Waveshare 1.75C schematic](https://files.waveshare.com/wiki/ESP32-S3-Touch-AMOLED-1.75C/ESP32-S3-Touch-AMOLED-1.75C-schematic.pdf), page 1, routes `LCD_TE` to **GPIO13**, with the display connector J3 pin 11. This was checked visually against the rendered schematic. Other similarly named Waveshare boards have different reset and peripheral assignments; use the 1.75C schematic for this port.

The original [Chipone CO5300 datasheet V0.01 (2023)](https://18746902.s21i.faimallusr.com/61/1/ABUIABA9GAAggJegswYo_KfH_AY.pdf), sections 5.3, 7.5.28, and 7.5.35, pages 31, 33, 170, and 180, documents:

- TE output defaults off after reset.
- Command `0x35` with parameter `0x00` enables vertical-blanking information; a high signal corresponds to the blanking interval.
- Command `0x44` selects a scan-line position; a changed setting takes effect in the following frame.
- The timing figure uses 60 Hz as an example. It is not a measurement of this board's configured refresh rate.

At the original driver audit, the port did not enable `0x35`, acquire GPIO13, or wait for TE. v0.2.3 subsequently added the bounded startup measurement described above; v0.2.4 retains that measurement and disables TE before gameplay. The manufacturer's bundled Arduino CO5300 initialization leaves its TE-enable operation commented out, and the local ESP-IDF Brookesia example explicitly selects no tear avoidance. These examples do not identify the current artifact's cause.

## Next physical check

1. Capture the complete owned framebuffer during the affected reel phase, and compare its top boundary with what appears on the physical panel. If the boundary defect is already in the framebuffer, correct rendering before assessing TE.
2. Observe normal and turbo motion, stopping, VS overlays, and all five reel tops on the actual device. Record whether the defect persists under the current native strip order.
3. If a scanout artifact remains, combine the measured GPIO13 startup timing with live per-strip timing and an independently established physical scan mapping. Test synchronization without hiding its effect on completion cadence or audio.
4. Re-measure panel completions and audio under the changed code and required bonus cases. A single TE wait does not guarantee tear-free output when a write spans more than a measured refresh interval. Use the measured scanout timing to choose a transfer strategy.

Startup TE timing has been measured; live-content synchronization and an optical tearing fix have not been established. The top-row report remains an open physical-validation item until the current build is observed on the display.

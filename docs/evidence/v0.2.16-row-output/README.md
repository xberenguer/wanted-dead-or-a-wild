# Row-owned symbol composition

The native row-output prototype uses **7.51% less CPU time** than full-frame
composition in the same image: **487.73 ms → 451.10 ms**, including final RGB565
conversion. All 217,156 output pixels match in each of four runs. A separate
untimed check also compares both complete RGBA8 frames before RGB565 conversion:
434,312 pixels, zero differences. This experimental symbol pass remains outside
live Game and above the 33.3 ms budget for 30 FPS. The panel is idle.
[Measurements](measurements.json) · [Native checks](native-checks.json) · [Serial log](native-serial.log).

| Path | Native render times, ms | Mean, ms | Audio polls during rendering |
|---|---|---|---|
| Full RGBA8 frame, then RGB565 | 487.717 / 487.743 | 487.73 | 1,137 |
| Row-owned RGBA8, then RGB565 | 451.287 / 450.919 | 451.10 | 1,030 |

The order is full/row/row/full, two observations per path. Both paths set up the
same immutable 25 objects/50 triangles once, execute 138,140 fragment callbacks,
shade 50,733 fragments and perform 202,932 logical texture taps. Both produce
434,312 bytes of packed little-endian RGB565. The output SHA256 is
`a5cb1a1e9daebea1ed102b132e94bd5649f029d13fb2b8f59a8ff89effa5404c`.
No source-page gather/cache candidate is used.

Row composition retains only one **1,864-byte RGBA8 row** between primitives,
preserving original primitive order at every pixel, then converts the completed
row to RGB565. It changes traversal across pixels; all geometry and source views
are immutable. It avoids clearing and repeatedly touching the full RGBA8 PSRAM
frame. The baseline clears that frame, draws into it, then converts forward in
place. The row path writes only the packed first half of the shared test buffer.
The remaining half is checked untouched on the host.

The comparison image still allocates the full **868,624-byte shared buffer** so
it can run both paths. It has not yet reduced the normal game's allocation.
Geometry and compiler temporaries also use stack space. Selected native frames
were inspected, but no complete stack high-water or general runtime memory
admission proof is claimed. [Selected stack frames](inspected-stack-frames.json).

Poll counts differ because the full path additionally pumps audio during its
large clear. Both pump during geometry setup, every 256 fragment callbacks and
each output row. This is an end-to-end comparison of these two CPU strategies,
including their actual poll schedules. There were no observed underruns. It
does not isolate a pure memory instruction cost or establish performance across
all scenes. Outer cycle/time counters agree with 240 MHz; comparison and SHA
run afterward, and no pixel-loop timing instrumentation is included.

## Adopted API and host validation

Only the reusable `Primitive::draw_row` API and its shared row-range evaluator
are adopted in the experimental production profile. The fixed-scene compositor
remains diagnostic pending general asset/scene ownership, memory admission and
Game integration. Existing full-primitive behavior remains unchanged. Empty or
unrepresentable row indices emit no callbacks. Callers retain the admitted FCR,
preserve per-pixel primitive ordering and discard partial output on error.

Against the frozen pre-change profile, all 690 captured triangles preserve the
complete callback/UV-word stream: 1,661,759 callbacks. Sink failures stop at the
same prefix. Another 2,000 generated perspective/clipping cases match: 1,897
admitted constructors, 103 identical constructor rejections and one identical
draw-time failure with matching partial callbacks; 258,924 callbacks compared.
This is fail-behavior evidence, not support for every generated geometry.
[Captured rows](recorded-row-tests.log) · [Generated rows](generated-row-tests.log).

The adopted root passes **38 focused checks in each of default and S3-FMA
configurations**, including the unchanged 359 encoded frames, 25 original
Float32 frames and complete original RGBA8 artwork. Three of those checks are
in the new scanline executable: two replay tests and an imported normalization
check. The portable candidate also passes both configurations.
[Adopted checks](adopted-tests.log) · [Adopted frame outputs](adopted-scene.log) · [Candidate checks](feature-host-checks.log) · [Portable reproduction](public-reproduction.log).
This does not repeat the complete 654-test foundation suite. The existing
115M-round mathematics gate passes unchanged source fingerprints; no new
probability, entropy or audit simulation is claimed. [Math gate](math-unchanged.json).

## Device handback and limits

The runner restored the exact **4,259,840-byte** before envelope, including its
real tail, with literal full-byte readback. Each install/restore phase verifies
twelve protected spans with calibrated native MD5 against retained snapshots.
There are zero selector, asset or journal writes. Fresh mapped-ELF nonce proofs
and normal runtime checks pass. The device is back on exact normal v0.2.16,
zero-credit reels, autoplay off, saved 10% volume, sound on and music off.
[Restoration](flash-restoration.json) · [Normal checks](restored-checks.json).

No normal-version bump or publication occurs. No gameplay FPS, physical optical
acceptance or complete-original-graphics parity is claimed. Moving source
animations, full scene/asset ownership, eye-plane crossings, UV rotation, other
texture formats and sustained 30+ FPS remain unfinished. Absolute times from
other images are not combined into a cumulative speed claim.

## Reproduce the checks

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-row-output/host/Cargo.toml --bin scene --target-dir /tmp/wanted-row-output
cargo +stable test --locked --offline --manifest-path docs/evidence/v0.2.16-row-output/host/Cargo.toml --test rows --test generated_rows --target-dir /tmp/wanted-row-output
cargo +stable test --locked --offline --manifest-path docs/evidence/v0.2.16-row-output/host/Cargo.toml --test rows --test generated_rows --features gpu-profile-s3-fma --target-dir /tmp/wanted-row-output
```

The frozen native core/kernel and preceding frozen callback baseline are
retained. Portable include/dependency paths change only; exact native scripts
and sources are preserved separately under recorded names. Host timing is not
device timing. [Provenance](provenance.json) · [Build receipt](diagnostic-receipt.json).

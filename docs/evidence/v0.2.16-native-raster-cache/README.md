# Native reciprocal reuse trial

This private experiment reduced the selected encoded symbol pass from **451,581 to
407,170 µs** on average: **9.83% less CPU time**. Both paths use hardware FMA in
the same binary, on the actual rendering core 0, with the panel worker idle.
All **217,156 output pixels** match the independent original-shader GPU capture
in every pass. This remains far above the 33.3 ms budget for 30 FPS and is
**not adopted in live Game**. These measurements do not establish gameplay FPS.

| Pass | Reuse enabled | CPU time, µs |
|---|---|---:|
| 0 | No | 451,584 |
| 1 | Yes | 407,506 |
| 2 | Yes | 406,834 |
| 3 | No | 451,578 |

Two samples per path are a limited timing observation. The only candidate change
reuses the last reciprocal within a triangle when the denominator has identical
bits. No approximation or epsilon is used. This scene records 135,386 reuse
hits and 2,754 divisions, compared with 138,140 reference divisions. The broader
host trace matches 802,757 callback records, including coordinate/UV bits and
order, across 223 admitted cases; 122 clipped cases reject identically.

The scope and exclusions are the same as the [preceding full-size test](../v0.2.16-native-raster/README.md):
RGBA clear, 25 uniform sets, vertex math, 50 triangles, 138,140 CPU fragments,
encoded NEAREST texels and 671 audio-service polls. Complete output verification
runs outside the timed interval. Original artwork filtering, full Game updates,
panel transfer, arbitrary clipping and moving-scene fidelity remain unverified.
FCR remains zero and FSR is restored. The known wider GPU-profile discrepancies
remain open. The exact normal v0.2.16 image was restored and freshly verified afterward.

[Native checks](native-checks.json), [full serial](native-serial.log),
[progress log](native-measure.log), [source fingerprints](source-evidence.json),
[kernel](kernel.rs), [exact reuse implementation](cached/mod.rs).
The progress log observed one partial UART line; the full serial and parsed
checks retain the complete record. Raw logs are preserved unchanged.

## Host reproduction

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-native-raster-cache/host/Cargo.toml --target-dir /tmp/wanted-cache-preflight
```

On the host both instruction paths use libm; this verifies complete output and
workload accounting without reproducing native timing.

## Verified restoration

[Restoration evidence](flash-restoration.json) confirms every byte of the
3,080,192-byte before-envelope was restored, including actual tails. Both
operations checked all 12 protected spans before and after, with two fresh
mapped boot proofs each. Zero selector, asset or host-journal writes.
The [normal runtime check](restored-checks.json) handed back zero-credit reels,
autoplay off, diagnostics off and the saved 10% volume (sound on, music off).
The finite runner completed all four stages and exited. Private SDK compilation
retains its warning log; it was not warning-free.

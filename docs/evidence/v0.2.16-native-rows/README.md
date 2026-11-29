# Native exact row evaluation

The selected complete encoded symbol pass averaged **287,254 µs** with exact row
evaluation versus **408,250.5 µs** with the prior reciprocal cache in the same
binary: **29.64% less CPU time**. Both use hardware FMA on rendering core 0,
with the panel worker idle. All **217,156 pixels** match the independent original
shader GPU readback in each pass. Only two samples per path were collected.

| Pass | Row evaluation | CPU time, µs |
|---|---|---:|
| 0 | Off | 408,392 |
| 1 | On | 287,760 |
| 2 | On | 286,748 |
| 3 | Off | 408,109 |

This remains far above the 33.3 ms budget for 30 FPS. It is a CPU experiment with
encoded NEAREST texels, not complete original artwork or gameplay. The timed
scope includes clearing the 466² RGBA canvas, decoding 25 uniform sets, original
vertex math, 50 triangles, 138,140 CPU fragments, 50,733 writes and 671 audio
polls. Output comparison runs outside timing. Full Game updates, artwork
filtering, tint/later passes, panel transfer, arbitrary clipping and moving
scene fidelity remain open. No native gameplay FPS is inferred.

## What changed

Integer edge inequalities yield the exact covered span for each row. Equal finite
endpoint words certify constant perspective/UV values within the covered span;
positive denominators and nonzero UV checks retain the declared numeric scope
and signed-zero behavior. Otherwise original expressions are evaluated at the
pixel. The prior exact-word reciprocal cache is retained in either branch.
Both paths record 135,386 reuse hits and 2,754 divisions in this scene.
[Derivation and limits](ROW_INVARIANTS.md).

The host trace matches every coordinate/UV word and callback order across
802,757 captured callbacks (223 admitted cases; 122 clipped cases remain
excluded), plus 3,998 generated triangle/scissor cases, 17 extreme UV cases and
18 maximum-extent/extreme-scissor cases. Sink errors retain the original partial
trace. Generated stress input is unrelated to game randomness or probabilities.

The checked row body is adopted into the **experimental GPU profile** behind its
existing count-returning draw API. Its normal Game integration remains absent.
The measured binary retains work counters; final production timing is not
inferred. The wider original-GPU comparison still retains its one texel-address
difference, and original-art probes retain 19 one-channel-level differences.
The selected-frame parity result does not resolve those separate gates.

[Native checks](native-checks.json), [full serial](native-serial.log),
[progress log](native-measure.log), [source fingerprints](source-evidence.json),
[adopted source record](adoption.json), [row implementation](rows/mod.rs).
The progress printer observed a partial UART line; full serial and parsed
checks retain every complete record. Raw logs are preserved unchanged.
The private SDK build retains 15 warnings; it was not warning-free.

## Restoration

The finite runner restored every byte of the **3,080,192-byte** before-envelope,
including actual old tails, and freshly verified normal **v0.2.16**. Both install
and restore checked all 12 protected spans before/after and obtained two fresh
mapped boot proofs. Zero selector, asset or host-journal writes. Saved volume
is 10%, sound on/music off, with zero-credit reels and autoplay/diagnostics off.
[Exact restoration](flash-restoration.json), [normal runtime](restored-checks.json),
[normal serial](restored-serial.log), [finite run](run-result.json).

## Reproduction

```sh
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-native-rows/host/Cargo.toml --target-dir /tmp/wanted-row-preflight
cargo +stable run --locked --offline --manifest-path docs/evidence/v0.2.16-native-rows/trace/Cargo.toml --target-dir /tmp/wanted-row-trace
```

Host runs use libm rather than the target instruction. They check complete
output and callback/error regression; they do not reproduce device timings.

The adopted source passed all nine focused tests under both default and opt-in
FMA settings: [default log](adopted-default-tests.log),
[feature log](adopted-feature-tests.log). The adopted public draw also compiled
as a no_std ESP32-S3 monomorphization using hardware FMA:
[target check](target-codegen-checks.json), [compiler log](adopted-target-codegen.log),
[assembly](adopted-target.s.gz), [harness](codegen/lib.rs). These are target
compilation evidence, not a new normal-device timing measurement.

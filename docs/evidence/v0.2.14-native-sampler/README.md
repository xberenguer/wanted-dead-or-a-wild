# Native sampler timing and exact restoration

The actual MAC-matched Waveshare ran a temporary `0.2.14-sampler-profile` app,
compiled from source checkpoint836c073 with a diagnostic-only command. All128
real-image centre/boundary cases matched their independent golden words/alpha
and the reference sampler on-device. Timed checksums also matched throughout.
This is a controlled sampler test, not a complete gameplay FPS measurement.

| Input set | Reference total | Bounded total | Bounded/reference |
| --- | ---: | ---: | ---: |
| 64 ordinary pixel centres | 39,050 µs | 34,603 µs | 0.886 |
| 64 ambiguous boundaries | 38,931 µs | 70,657 µs | 1.815 |

Totals combine two passes per path,4,096 samples each, in reference/bounded/
bounded/reference order. Each measurement excludes audio pumping, which occurs
between eight-sample chunks. The centre set certified64/64 addresses; boundary
inputs certified0/64 and correctly used fallback. There were no golden mismatches,
sampling errors or new audio/render/store errors. [Native measurements](native-checks.json)
· [Raw native serial](native-serial.log) · [Dataset/provenance](dataset.json).

This is an11.4% time reduction on favourable inputs and81.5% overhead on uncertain
ones. One image and two controlled workloads do not establish real-scene speed.
Consequently ordinary `paint::packet` returns to reference sampling; bounded
sampling remains explicit opt-in through `packet_bounded`. Existing row-span
coverage and exact packed-color optimizations remain. Future enabling requires
workload evidence. Both entries are checked against the same real-art/reference
pixels, including tint and two-texture mixing.

Native lookup cost remains several microseconds per sample. Applying that cost
independently to every pixel would exceed a33ms frame budget; this is an engineering
budget inference, not an observed game frame rate. The next renderer work needs
to move transform/address work out of pixel loops using cached/batched mapping,
while retaining the exact source reference for verification and fallback.

Normal v0.2.14 was restored afterwards, including every byte of the saved1,638,400B
programming envelope. Its hash equals the pre-test backup; all12 protected regions
were checked, with zero selector/asset writes. Fresh mapped-image nonce proof,
normal entropy self-test, healthy retained owner and zero error counters passed.
The device is back at unfunded Startup, auto0, saved volume10%, sound on/music off.
[Flash/restore evidence](flash-restoration.json) · [Fresh normal state](restored-checks.json)
· [Normal serial](restored-serial.log) · [Finite driver result](run-result.json).
Raw flash/journal/recovery files remain private.

The private QA app was1,582,208B, SHA256
`c586f88f63d9f75742c35492242d2fa2c43d32e26fb3be8dfc2b49231962ec5f`.
It retained `rng-self-test`, enabled explicit diagnostics and used one exact8,192B
slice of the existing real static Wild image. Shader/gameplay/RNG actions were
not exercised by the benchmark. [Build receipt](diagnostic-receipt.json) ·
[Compiler log](diagnostic-build.log) · [Control rejection checks](control-tests.json).
The firmware binary/ELF and full guarded write/restore records are retained privately;
this QA build is not a normal release or a GitHub version checkpoint.

[Kernel and immutable inputs](kernel/) · [Host correctness preflight](host-preflight.log).
The host harness uses a simulated clock to check accounting, polling, checksums
and both code paths. Reproduce that logical check from this directory:

```sh
cargo +stable run --locked --offline --manifest-path host/Cargo.toml \
  --target-dir /tmp/wanted-sampler-preflight
```

This does not reproduce hardware timing or flash a device. Complete original
scene/material/Game integration, native frame budgets, full motion/optical
comparison, source prototype/Spine/linked stages and physical30+FPS remain open.
Source remains14 and the normal device build is14; publishing remains every
10th version. The simulator is still in core development.

After the policy change, all637 host tests/108 executables pass. Expanded painter
checks exercise both public entries over the same real-art reference output.
ESP32-S3 no_std codegen passes with warnings denied; the default wrapper has no
used bounded-sampler call references. [Tests](source-all-targets.log) ·
[Target compiler](policy-target.log) · [Codegen](policy-codegen.json) ·
[Policy source hashes](source-policy-hashes.json). Wrapper entries in this focused
probe are3984B for both variants; these are not complete-stack peaks.

After every build/device handle was confirmed terminal, the QA app/ELF/receipt,
host correctness and painter executables, policy assembly, current14/rollback13
firmware and latest existing full host archive were hash-verified. Reviewed cache
cleanup reclaimed3,768,320,000B and recorded9,216,000,000B free. All original
assets, sources, native logs, flash recovery data and firmware remain.
[Cleanup report](cleanup.json).

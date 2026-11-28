# VS ownership — v0.2.9 source integration

The development library now keeps a VS overlay attached to its original reel
holder through the next spin. It tracks source activation, cumulative DUEL
overrides, real callback completion, reset cancellation and grouped disposal.
The backing and overlay retain the same registry; a landed grid cannot be used
to reconstruct missing ownership history. Fresh seeding therefore refuses a
Ready game that already retains VS history before checking out any holders.

The placement renderer translates both the authored body and numeric layers.
Detached children suppress both layers. Moving final poses reuse raw authored
data rather than cached, position-dependent composite pixels. Default placement
still matches1390 frozen compositor cases and360 static-coverage cases.

Twelve focused host tests pass: literal VS/quick-stop traces, real seeded paid
VS→next-spin continuation with unchanged payment/RNG, ownership guards and pixel
composition. Evidence is in evidence/v0.2.9-core/checks.json.

The owner is now connected to every native input/tick, the single traversal
clock and both backing/body draw passes. Anchored coverage masks are disabled
for coherent retained VS scenes. One additional test drives the actual firmware
owner through a genuine paid VS round and next spin, then verifies complete
fallback on an unsupported scene.

The SDK image compiles at1,192,016 bytes and exceeds the current app slot by
77,904 bytes. It needs a guarded larger-slot installation with refreshed
v0.2.8 baseline evidence. The device remains on the verified v0.2.8 UI build;
slot installation, native frame timing and optical acceptance remain open.
See [candidate evidence](../release/development-v0.2.9.json) for exact hashes. Quick-stop
future semantics are implemented; original stop motion/phase futures still
need connecting. Duel-feature scene ownership, full ordinary actor peers,
Train foreground identity and full GPU material/stencil sampling are unfinished.

The full all-targets host suite now passes444 tests across67 executables.
The linked CPU0 stack region is140,444 bytes; Owner::initialize reserves3,392
bytes in its prologue. These static sizes do not establish call-chain or native
high-water usage. See evidence/v0.2.9-native for logs and scope.

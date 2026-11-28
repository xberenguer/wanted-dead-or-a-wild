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

The1,192,016-byte SDK image is installed in existing OTA0 at0x200000; v0.2.8
remains at0xef0000 as recovery. Full staged readback and two fresh mapped-slot/
ELF nonce proofs pass. No partition table or host journal writes were made.
Two genuine paid-spin runs cover29 spins; the extended17-spin run includes a
natural VS duel and the next paid spin with owner usable and faults0 throughout.
Both captured rolling frames preserve all942 checked green-title pixels.

Extended-run steady partial panel transfers average35.56FPS over1982 intervals.
The126-interval VS subset averages27.582FPS, below target, with77.649ms worst
partial interval. Bulk frame capture is excluded before the counter window.
These measurements omit scene-entry/full transfers and do not establish minimum
FPS, optical tearing acceptance or original GPU parity. Volume stayed1%, sound
on, music off, with no reported audio underruns or preference/store writes.
See [device evidence](../release/development-v0.2.9.json) for exact hashes. Quick-stop
future semantics are implemented; original stop motion/phase futures still
need connecting. Duel-feature scene ownership, full ordinary actor peers,
Train foreground identity and full GPU material/stencil sampling are unfinished.

The full all-targets host suite now passes444 tests across67 executables.
The linked CPU0 stack region is140,444 bytes; Owner::initialize reserves3,392
bytes in its prologue. These static sizes do not establish call-chain or native
high-water usage. See evidence/v0.2.9-native for logs and scope.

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

This code is not yet connected to the firmware main. The device remains on the
verified v0.2.8 UI build. Native arena/renderer wiring, linked size, supported
slot installation, frame timing and optical acceptance remain open. Quick-stop
future semantics are implemented; original stop motion/phase futures still
need connecting. Duel-feature scene ownership, full ordinary actor peers,
Train foreground identity and full GPU material/stencil sampling are unfinished.

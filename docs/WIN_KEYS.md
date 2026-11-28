# Original win-key ownership

`win_key::Key` implements the literal original `rl.id` spelling. It preserves
string fields, null versus empty arrays, reversed multiplier lists and reversed
payline-ID concatenation. Equality uses the whole resulting string, including
intentional collisions. Base amount and win factor are not part of this key.
The encoder matches **808 independently generated original-JavaScript cases**.

`win_run::Win::presentation_key` now builds a key from the actual captured native
symbol, row-major mask, count and integer cents. It validates the integer
multiplier domain. Callers explicitly supply event position/payline metadata;
the text's drawing midpoint is not inserted as a server position. The current
native event policy uses null position and an empty ID list, without claiming
that those are recovered original server fields.

`text_presentation::keyed::KeyedLayer` connects those keys to the real retained
text resources. A renderer-owned table supplies local lookup IDs and retains
each identity while any text owner, timer/material callback or external lease
still uses it. These IDs are not Haxe symbol/material UIDs or financial reveal
identities. Freed IDs are never reused during that table's lifetime; a capacity
failure cannot evict a tail. The table is initialized once per renderer lifetime
and must outlive all leases and callbacks.

Replacement retains both old and new owners. A text lease survives GateReady
and the Removed callback itself; it ends only after the same resource traversal
finishes and the underlying layer drops that owner. Other registrations acquire
their own non-clonable `KeyLease`, releasing it only at their actual lifetime
end. The genuine paid-summary test now uses this path instead of a key derived
from a round counter. Other actor futures remain explicitly controlled in that
test; it does not establish a complete native ordinary-win scene.

At the key checkpoint, all **538 host tests / 84 executables** passed. No_std Xtensa library compilation
with warnings denied passes. `KeyedLayer<32,64,64,192>` is **298,256 bytes** on
that target; the initialization wrapper uses a 32-byte stack frame. Observed
native-key/start/next/end wrapper frames are 320/8,912/1,792/48 bytes. These are library
code-generation figures, not whole firmware-task high-water measurements.

The later [payline cancellation checkpoint](LINE_PRESENTATION.md) ports the
63 repeated-end cases and adds 630 multiple-end/empty-geometry source cases.
Canceled Nt tweens resolve their futures with false, which still resolves an
ignored-value join. Removing an old presentation can therefore precede later
erases and the end of a captured material traversal. The later [shared line-owner port](LINE_PRESENTATION.md) retains complete
semantic keys through the actual timer, active-presentation and material-snapshot
lifetimes. It also preserves the empty-geometry exception to lookup deletion.
Native registration admission and full scene wiring remain unfinished.

The device now runs verified v0.2.13, with the same balanced-RTP model and a menu-corner update. These key/text
changes are source integration only; original paylines/countups are not yet
connected to the device's Game completion gate. The key/text checkpoint itself claims no physical animation/FPS acceptance.

[Key source fixture](../tests/fixtures/win_keys/README.md) ·
[Line source fixture](../tests/fixtures/line_presentation/README.md) ·
[Exact checkpoint evidence](evidence/v0.2.12-win-keys/README.md)

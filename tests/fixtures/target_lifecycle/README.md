# Original cancellation/reset and eager reentrancy

`replay.cjs` compares a new original-source corpus; it never rewrites goldens.
The first separate source export remains under private `work/native-targets/`.
Four newly pinned methods (`zt.cancel`, `Nt.cancel`, `Nt.cancelTween`,
`z.resetTween`) augment the pinned original target-binding/Nt/G setup.
`bootstrap.cjs` repeats that declared controlled runtime, without changing older
fixtures. The referenced target-binding source JSON is hash-pinned.

120 cases /21,720 states /468 ordered observations exercise all10 authored
recipes, three delta patterns/delays, cancellation, finish=true, cache-only home
reset and a reentrant object update inside an old completion while a new eager
begin is in progress. Direct and shared pooled players match the same corpus.
Cancellation resolves vector signals but joined raw futures still need an actual
object update. Finishing a scheduled entry does not skip its delay; source setup
resets that entry's time when it later activates. A reset writes wrapper caches,
not underlying fields/materials, and does not erase old raw future identities.

The new begin must arm its next-update listener AFTER old eager callbacks return.
The native backend uses `begin_unarmed` -> drain actual old callbacks ->
`arm_begin`. A recursive zero-time update must not complete the new outer future
before this listener exists. The convenience Object/Pool begin API remains for
callers with no externally dispatched eager callbacks.

```sh
node tests/fixtures/target_lifecycle/replay.cjs
cargo +stable test --test target_lifecycle --test native_targets
```

Position/rotation/custom channels are empty controlled leaves in this corpus.
This is not full er.reset, scene/Game clock parity, original GPU, full native
actor/attachment integration or hardware acceptance. Native All wrappers use
unit/white home for the explicit local tile/blank prototypes. Non-null arbitrary
home transforms remain separate caller inputs to Object/Pool reset.

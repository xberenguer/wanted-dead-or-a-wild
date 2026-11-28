# Original reentrant Component timers

The probe executes the literal Component.after and Component.update methods,
with one-shot future and arithmetic/array-removal roots controlled. It models
147 separate components: 12,379 source operations and 709 callback snapshots,
including zero-delay insertion, shifted-array skips, a nested update of the same
bank, cross-bank scheduling and callback-time scheduled counts.

Source update invokes an expired future before removing its scheduled object.
A nested update can encounter that object again, decrement it, skip its already
resolved callback and remove it. A new timer can reuse its native pool slot
before the outer callback returns. A slot generation prevents that outer
continuation from removing the replacement. The original shifted-index behavior
is preserved; no callback fires twice and no unresolved timer is silently dropped.

```sh
node tests/fixtures/presentation_timers/probe.cjs
cargo +stable test --locked --offline --test presentation_timers
```

CI compares frozen goldens; --write refuses an existing file. Functions are
individually hash-pinned from cached client 1.75.1. Source masks, outcomes,
graphics and physical timing are not modeled. No API for replacing a component's
entire scheduled-array object or disposing/replacing the actor is exposed here;
those lifetimes remain part of the pending full scene integration.

The shared native TimerPool/ Cursor now default to 11 banks for existing text
and line owners and accept an explicit bank count up to 256. The 147-bank fixture
covers the complete captured renderer registration namespace. A cursor belongs
to its originating pool; drain it after its last callback so the source's
post-callback removal runs. Child update cursors may run inside callbacks.

# Original presentation instance lifetimes

The probe executes 12 hash-pinned functions from cached client 1.75.1, SHA-256
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
The literal `Kc.start` runs its replacement and construction prefix. A controlled
sentinel immediately after the literal `createInstance` returns stops execution
before cell selection, activation, animation bodies and future joins. This is
explicitly a prefix fixture, not a complete `start` implementation.

The actual instance constructor, key function, dictionary lookup, end, clear,
maximum-duration getter and Component timer methods run with controlled map,
one-shot future, arithmetic and model roots. Callback observers are installed
at construction before later end/show subscriptions. The fixture does not prove
arbitrary subscriber insertion order in the eventual complete future backend.

Eighty cases produce 1,726 snapshots, covering same-key replacement inside
completion, replacement of a later clear key, nested clear with dictionary
replacement, subclass clear callbacks, end during a gate callback, delayed end,
changed indefinite state, repeated signals, undefined/null duration, NaN metadata
and opaque win identities larger than 32 bits. Finite numeric values are compared
by f64 bits; NaN is compared as NaN, without a payload assertion.

```sh
node tests/fixtures/presentation_instances/probe.cjs
cargo +stable test --locked --offline --test presentation_instances
```

CI compares frozen goldens. `--write` refuses to overwrite an existing file.
Graphics, server probabilities, actual symbol activity and physical timing are
outside this fixture. The separate native-projection stress test creates 720
prefix instances (48 registrations × 15 keys), then ends/releases all of them.
It does not render those instances or establish full-scene memory acceptance.

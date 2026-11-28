# Original per-material payline presentation

The retained Rust actor has an independent shader for every selected path and
segment. Its resumable material update preserves the actual `Nt` scheduled and
active array loops. Natural start completion can publish its gate before
`showTrigger`, while an end callback appends erases inside the current shader
update. Shader fields commit only after the complete `Nt` update returns.

Four independent JavaScript corpora are frozen here; none is derived from
Rust output:

- `shader-source.bin`: the existing 42 original Nt + Winline.end vector traces,
  covering seven profiles, one/three paths and three cadences.
- `registration-source.bin`: 189 cases / 10,725 frames / 243 callbacks executing
  literal original G_.start/update/end/removeInstance/clear, Kc instance
  creation/lookup, rl.id, Component timers, de shader updates and Nt tweens.
  Cases cover seven profiles, one/three/fifteen paths, three cadences and
  automatic end, early end and clear. Both tween vectors and committed shader
  fields are compared on every frame and inside callbacks. The source emits
  its real material snapshot order and actual override-timer callback inputs.
- `repeat-source.bin`: 252 cases / 11,979 frames / 315 callbacks, including
  63 repeated-end cases in addition to the 189 registration cases.
- `lifecycle-source.bin`: 630 cases / 5,944 frames / 960 callbacks. Seven
  profiles, two requested path sets and three cadences cover counts 0/3/5/6/75,
  eight ends in the primary gate callback, three after one update and eight
  before the first update. Constructor-time events and empty geometry are
  compared as well as frame and callback poses.

Source is client 1.75.1, SHA256
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
Additional literal methods, offsets and hashes are in `registration-source.json`;
existing registration/config/source snippets remain in `assets/winfx/`.

Mesh/matrix/grid-area and resource factories are declared leaves. The Map leaf
assigns fresh monotonic material keys and implements copy/iteration/removal;
it is not whole-engine material/UID policy. Filters are preselected. There are
no proprietary server probabilities or physical-device frame-rate claims.
Ordinary shader configs use the original Full mode. The actor preserves
individual tween cancellation and end-join completion with up to eight
simultaneously admitted end requests. The capacity refusal is explicit and
precedes mutation. This bound is a device policy, not an original engine limit.

`clear` is detachment, not a successful start/end future. Caller-owned snapshot
and timer leases may still deliver actual callbacks; clearing must not silently
finish a round. Native registration ownership, material lifetimes/global order,
key/material lease integration, eligibility, tier/audio publication and Game phase
admission remain integration work.

The immutable draw adapter uses the original streamed green texture and actual
committed shader pose. All 140 existing independent original-PNG CPU rasters
match through the adapter. Explicit projected quads avoid silently choosing the
shifted symbol-renderer origin for model-owned line meshes. This is a CPU
RGB565/f32 policy, not original Heaps/GPU identity or final camera acceptance.

```sh
python3 tests/fixtures/line_presentation/replay.py target/line-presentation-source
cargo +stable test --locked --test line_presentation --test win_assets
```

Replay validates pinned hashes, exports into a fresh repository `target/` or
workspace `work/` directory, and compares without overwriting frozen fixtures.

## Repeated-end and empty-geometry source oracles

`repeated-probe.cjs` adds a second end request during erasure, using the same
literal original registration, Component timer, shader and Nt functions. Its
252 cases include 63 repeated-end cases (11,979 total frames / 315 callbacks).
`repeat-source.bin` is original-JavaScript output, not a Rust golden.

The source Nt cancellation invokes the canceled tween signal with false; the
joined end future still resolves. This can remove a presentation while a later
erase or a captured material traversal is still alive. Actor now matches these
traces. Its resumable command cursor pauses during cancellation before the new
tween is appended, and keeps tween values distinct from committed shader fields.

`lifecycle-probe.cjs` extends the same literal source functions to the multi-end
and empty-geometry corpus. It was frozen from JavaScript before the Rust
assertions. In particular, count0 has no candidate lines and counts beyond five
eliminate all candidates; an empty join can resolve synchronously. The
configured shared override timer still belongs to the containing scene.
Drain `next_command_event` inside an outer callback, then resume `next_event`
when that callback returns. No GPU or native-frame-rate claim follows.

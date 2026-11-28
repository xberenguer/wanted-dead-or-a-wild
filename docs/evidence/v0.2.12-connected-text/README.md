# v0.2.12 connected text and native Award inputs

Local source work based on `5ed99d5`, **not new firmware or device acceptance**.

`win_run::Run` now owns the actual native Award snapshot and supplies the
original sequencer's selected grouped wins/summary, keeping frozen mode,
bindings and the full u64 reveal identity. Presentation callback generations
remain separate. The original summary uses an all-grid centering mask, summed
counts/cents, an ordered sum of per-win factors, null symbol/multipliers and a
literal zero base amount. No game money or outcome words are mutated.

`text_presentation::layer::Layer` connects retained registration-owned entities
to their actual number/font/hidden-clone/fitting resources. It applies callbacks
synchronously before exposing the next event, preserves birth order and old
tails, retires resources at disposal and latches geometry failures.

- **524 host tests / 81 executables pass.** Existing test-only warnings remain
  visible in the raw transcript. Production Xtensa compilation denies warnings.
- **126 cases / 6,957 original resource frames match through the shared layer**
  with real registration timers. No placeholder text widths are supplied.
- **243 original summary/currency cases match**, including mixed counts,
  asymmetric masks, Int64 amounts and floating-point addition boundaries.
- **64 genuine local paid/Train-purchase rounds** bind all requested grouped
  wins and summaries under four independent turbo/super flag combinations.
  Captured pooled bindings, mode, credits and complete Game/RNG state remain
  unchanged by adapter traversal. These are host rounds, not device checks or
  recovered original outcomes.
- A genuine small paid summary reaches its actual retained-text gate, releases
  the matching sequencer token and preserves the text until natural disposal.
  **Other renderer/timer futures in that bridge test are controlled.** It is
  not a complete ordinary visual/backend or Game phase integration test.

The no_std library compiles for Xtensa with warnings denied. Measured ABI sizes
are 283,640 bytes / alignment 8 for `Layer<32,64>`, 2,584 bytes for `Run`, and
880 bytes for native `Award`. The in-place initializer wrapper uses 32 stack
bytes; the exercised registration wrapper uses 16,464. These emitted wrapper
frames do not establish whole-call-tree stack high water or physical allocation.

[Checks and hashes](checks.json) · [checked source inputs](checked-inputs.json)
· [summary source scope](../../../tests/fixtures/win_run/README.md)
· [original resource scope](../../../tests/fixtures/text_resources/README.md)

The default historical release verifier passes with working-source and live
device checks explicitly false. The device was not accessed here and its last
verified image remains v0.2.11. No SDK-linked app, flash, native FPS, original
GPU identity or original math parity is claimed. The original casino's server
probabilities and reel strips remain unavailable.

The full source-ordered tile/line/VS-overlay backend, native model/camera draw
adapter, actual Game phase-completion gate, tier/publication/audio routing,
other cinematics/caps and native performance work remain open. Existing Game
Award timing is unchanged until those real selected futures can drive it.

Exact host executables were archived privately before clearing the two inactive
Cargo caches. Current v0.2.11 and rollback v0.2.10 firmware/ELF pairs were
hash-verified first. Source, reference assets, frozen corpora, recovery images
and earlier reports were preserved.

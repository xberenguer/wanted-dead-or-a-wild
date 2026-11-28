# Retained original tile animator

The probe executes 13 pinned literal client functions: the TileTargetAnimator
constructor, play, stop, cancel, update, reset, reset-tile selection, callbacks,
frame accessors and TileTargetAnimation descriptor constructor. Its material
storage, future/signal root and texture objects are controlled leaves. Texture
keys preserve identity of the supplied objects; they are not original GPU UIDs.
Uninitialized, unused start/end fields are observed as zero before first play.
Undefined/null texture and saved-dimension values are both observed as absent.

`probe.cjs` contains 252 cases / 35,220 snapshots. It includes 41/42-frame 35fps
clips and 25-frame 30fps loops alongside deliberately short structural clips,
partial ranges, reset choices, stop choices, null frame entries, transitions,
two material targets and four update cadences (with zero-delta frames). It checks
all observable accumulator f64 bits, current/transition frame indices, material
texture/dimensions, shared descriptor loop mutations and pending callback tags.
Callback snapshots are taken before and after immediate nested calls. Cases
include a reset callback that installs a new play and stop; the old reset then
resolves that newly installed stop callback in the source's live lookup order.

`shared.cjs` adds nine cases / 102 snapshots with two actual original animator
instances sharing their material and descriptor objects. Their updates can
restore dimensions over one another; a stop's descriptor mutation affects the
other instance. These are actual source executions, not independently ticking
frame counters or a hand-authored desired result.

The Rust tests compare these complete traces and cover bounded callback-stack
admission, stale/crossed scopes and invalid inputs. The descriptor/material bank
must remain the same logical store throughout an animator's lifetime. Supported
inputs have nonempty frame lists with at least one tile, finite positive FPS,
valid start/end ranges and valid material targets. A full callback stack refuses
work before changing the animator; it never discards an unresolved callback.
Every scope belongs to its originating animator and must be drained before
returning to its parent call. Playback callbacks can synchronously create and
drain child scopes. Observed future tags are supplied by the caller. Silent
loop-replay futures still retain their existence in animator state.

Compare-only commands:

```sh
node tests/fixtures/symbol_animation/probe.cjs
node tests/fixtures/symbol_animation/shared.cjs
cargo +stable test --locked --offline --test tile_animation
```

Both Node scripts refuse to overwrite frozen goldens even with `--write`.
Source hashes and original UTF-8 offsets are in `source.json`, from client 1.75.1
SHA256 `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
No RNG, original outcomes, pool UID values, GPU pixels, overlay geometry, higher
SymbolAnimator queue ownership, Component.after timers, Game completion, sound
or physical frame rate are established by this component probe. Those require
separate integration and acceptance. The existing native fallback is unchanged.

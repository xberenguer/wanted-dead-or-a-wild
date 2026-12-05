# Compact text-storage regression baselines

These are frozen **simulator** implementations from source3c782a5, not new
original-game oracles. The independent original-JavaScript tween, target binding,
cancellation/lifecycle, text-owner/resource and PNG corpora remain unchanged.

The outer tween engine is copied exactly with its recipe child module. The old
text actor is copied with only unused child-module declarations removed. Test
imports bind it to the frozen tween engine and the unchanged countup controller.
`check.py` validates the Git source pins, exact bytes, declared adaptation and
unchanged countup dependency. It never rewrites a fixture.

The mixed-operation check runs256 declared scripts of128 operations, comparing
all public cached vector bits, return/error results, activity and completion
order. It includes optional axes, explicit zero/signed-zero/from values, delays,
curves, cancellation/finish/reset, capacity refusal and eager unarmed updates.
A dedicated full-capacity case admits four active/scheduled tweens per channel
across both scale and color, then checks refusal and ordered slot reuse.
It supplements the independent original-source tests; it cannot establish new
original-game behavior on its own.

The actor check covers all11 text profiles with four inputs each, comparing
11508 ordered observations and74 measurements against the frozen implementation.
It checks early end, all first/multiplied callbacks and retained snapshots, plus
unused NaN payload bits in supplied multiplier-array storage. Geometry is an
explicit host diagnostic input. No draw/native FPS or normal win-runtime
acceptance follows from these regression baselines.

```sh
python3 tests/fixtures/text_storage/check.py
cargo +stable test --locked --test text_storage
```

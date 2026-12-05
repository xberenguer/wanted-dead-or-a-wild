# Original showWin parent future

Official Wanted Dead or a Wild client1.75.1, SHA256
`2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
The source URL, unchanged literal function, five actual G future combinators,
four actual LazyFunc methods, UTF-8 offsets and per-function hashes are stored
in source.json. No remote client, browser or device is needed for replay:

```sh
node tests/fixtures/show_win/probe.cjs
```

The replay compares672 cases /11,104 ordered events. Rust's show_win test reads
the same independently executed original trace. It covers all14 phase indices,
three summary modes, end suppression, optional stick calls, no registrations,
all-null starts, pending/already-ready mixtures, reversed completion, repeated
IDs and completions, completion during later start construction and reentrant
caller work. No Rust output generates this fixture. The script refuses to
overwrite expected.txt with --write.

Actor/timer futures, the phase's already selected/sorted registrations,
publication payload classes, area geometry and the underlying signal/sync/lazy
future leaves are controlled adapters. Lg.sort is intentionally a no-op: input
order is an explicit boundary. This fixture proves parent joins, mask/symbol
argument adaptation, hide/show, publication eligibility and callback ordering;
it does not prove the original sort algorithm, filter/registration selection,
symbol publications, actual effect duration, rendering, GPU/clock identity,
Game Award integration, sound or panel performance.

The r.trigger signal and the caller's callback are separate observations.
Synchronous completion happens before the function returns; its caller can only
subscribe afterward. On asynchronous completion the caller may reenter before
the same invocation's final showSymbols. Idle restores symbols while end
futures are pending and completes after they join. Normal Wins dispatches end
effects and continues without joining those tails. All-null starts never hide
or show symbols. Result arrays preserve non-null input order regardless of
completion order. Do not replace these boundaries with a universal Award age.

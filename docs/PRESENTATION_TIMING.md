# Source presentation timing

`presentation_grid::Timing` implements the original no-pattern ReelGridConf
cell delays. It counts distinct winning-mask rows/columns through the current
coordinate, including that coordinate. A sparse win on physical columns 1 and 4
has column ranks 1 and 2. With .05 seconds per column, its delays are .05 and .10,
not .05 and .20. All captured native-projection animation presets use zero row,
base and random delay, with column delay 0 or .05.

`TileClock::regular_masked` supplies the actual win mask and cell. The older
`regular` convenience now assumes a full selected row and includes the first
column. The previous zero-based-column statement in PORT.md was incorrect.
These clock helpers do not replace the retained symbol owner or its callbacks.

The common `presentation_timers` module is shared by existing text/line owners
and the upcoming presentation coordinator. Its default remains 11 banks; an
explicit bank count covers all 147 captured registrations. Expired nodes stay in
the source array during their callbacks. Nested updates can remove them first;
one-shot flags prevent repeat callbacks and generations distinguish reused pool
slots. Resuming the parent removes only the original timer identity. Drain every
cursor fully, including after its last emitted callback.

[Grid-source evidence](../tests/fixtures/presentation_grid/README.md) covers
6,546 cases and 48,108 visual draws. [Timer-source evidence](../tests/fixtures/presentation_timers/README.md)
covers 12,379 operations and 709 callbacks. Both execute pinned original methods,
with declared controlled leaves. They do not establish complete native scene
rendering, activity ownership, physical frame rate or original outcome odds.

The [instance owner](PRESENTATION_INSTANCES.md) now covers the common construction,
end/clear and signal lifecycle. The next coordinator must connect that owner to
actual activation/deactivation, animation/timer races, joint text/line/action
futures and the Game gate. Existing new-source components are still not driving
the installed device's complete win scene.

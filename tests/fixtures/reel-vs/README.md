# VS lifecycle reference traces

These frozen binary/JSON pairs record literal client-method executions for the
reference build identified in provenance.json. They are not generated outcomes
or original GPU captures. The VS trace has17 snapshots; the quick-stop trace
has12 cases and49 snapshots.

The Rust tests compare retained object IDs, references, override masks, child
attachment/disposal, positions and future results against these records.
Binary packing and source extraction scripts are archived locally under
work/reel-vs-lifecycle-next/tools/. The original client input must match the
provenance SHA; another live client version is not an equivalent reference.

Native strip/registration policy, fade endpoints and integer raster placement
remain explicit port policies. The trace tests do not establish proprietary
probabilities, full actor peers, a device frame rate or original GPU pixels.

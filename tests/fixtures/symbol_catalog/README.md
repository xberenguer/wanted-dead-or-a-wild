# Original animation catalog

The probe executes the literal Wanted getAnimations method, tile animation config
and wrapper constructors from client 1.75.1. Atlas data, Spine constructors and
rig allocation are controlled leaves. No server symbol IDs or catalog wild/scatter
flags are inferred.

The result has 22 tile definitions over 15 atlas sequences and ten separate Spine
animation names. WILD/MULTIPLIER share frame data but have separate mutable
descriptors. LOW_1/DUEL/DEAD_1–5 share low_1 data; the DUEL tile is a zero-scale
overlay. WILD_STICKY is 30 FPS and loops. Other tile definitions use 35 FPS.
BLANK is a native sentinel, not an original getAnimations binding.

```sh
node tests/fixtures/symbol_catalog/probe.cjs
python3 tools/generate_symbol_catalog.py
cargo +stable test --locked --offline --test symbol_catalog --test animation_decode
```

The probe compares frozen JSON and field rows. Generation reads that capture;
the Rust test independently compares every exposed bank field and texture route.
An original key and its wrapper name remain distinct (WILD_STICKY versus the
initial wrapper name wild_sticky). Spine names resolve separately and are not
silently passed to the tile animator as missing-name ready futures.

Native frame keys identify indexed atlas entries and preserve the captured
shared-data aliases. Exact original loader allocation/aliasing of duplicate
atlas regions is not established by this constructor fixture. Static texture
keys, actual scene elements/materials and Spine playback belong to their real
owners. This fixture does not establish full native scene or GPU identity.

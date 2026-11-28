# Original uniform-storage boundary

`trace.cjs` executes the literal constructor, grow and uploadBuffer functions
from the pinned [original client](https://static-live.hacksawgaming.com/1067/1.75.1/main.js),
SHA-256 `2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d`.
[source.json](source.json) records Unicode offsets and slice hashes. The client
code itself is not redistributed. Obtain the matching client separately, then:

```sh
node tests/fixtures/gpu_uniforms/trace.cjs /path/to/original/main.js
```

The driver checks the entire original file and all three slices before evaluating
only those functions in a VM. Controlled metadata and sentinel values establish:

- Global and parameter storage starts as Float32Array and remains that type on
  growth. Smaller requests preserve the existing arrays; growth replaces the
  arrays with zero-initialized larger storage, following the actual source.
- Assignment rounds halfway and subnormal examples to the observed stored
  binary32 words, including both zero signs and the largest finite value.
- The actual uploadBuffer branches pass Float32Array subarrays of the declared
  global/parameter size to a spy at uniform4fv. Missing locations skip upload.

Expected boundary words are explicit constants, rather than outputs generated
by the code under test. No DOM, network or GPU is invoked. These are synthetic
sentinels and sizes, not actual tile camera/material values or recorded gameplay.
The result proves this storage/upload boundary; it does not execute shaders or
establish hardware arithmetic, edge rules, sampling/filtering or GPU pixel parity.

[Executed trace](../../../docs/evidence/v0.2.14-interval-identities/uniform-trace.json).
The next fidelity step is binding-specific tracing of the original tile values
and linked shader, followed by an actual graphics reference. The current native
f64 reference remains an explicit software policy. It must not be relabeled
original GPU identity, nor weakened solely to make performance tests pass.

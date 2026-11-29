# SwiftShader profile derivation

The plane setup, vertex sorting and plane evaluation in
`src/symbol_scene/gpu_profile.rs` were adapted from Google SwiftShader:

- https://github.com/google/swiftshader/blob/master/src/Pipeline/SetupRoutine.cpp
- https://github.com/google/swiftshader/blob/master/src/Device/QuadRasterizer.cpp
- https://github.com/google/swiftshader/blob/master/src/Pipeline/VertexRoutine.cpp

Copyright 2016 The SwiftShader Authors. All Rights Reserved. Apache-2.0;
see LICENSE. The Rust implementation changes storage, bounded admission,
callbacks and error handling. This profile is experimental and unused by Game.
The inspected upstream master is not asserted to be the exact commit bundled
with the recorded Chrome. Actual local browser captures are the oracle.
No SwiftShader runtime is shipped or required on the Waveshare.

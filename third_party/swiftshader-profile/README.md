# SwiftShader profile derivation

The plane setup, vertex sorting and plane evaluation in
`src/symbol_scene/gpu_profile.rs` were adapted from Google SwiftShader:

- https://github.com/google/swiftshader/blob/master/src/Pipeline/SetupRoutine.cpp
- https://github.com/google/swiftshader/blob/master/src/Device/QuadRasterizer.cpp
- https://github.com/google/swiftshader/blob/master/src/Pipeline/VertexRoutine.cpp
- https://github.com/google/swiftshader/blob/master/src/Device/Clipper.cpp
- https://github.com/google/swiftshader/blob/master/src/Device/Renderer.cpp
- https://github.com/google/swiftshader/blob/master/src/Pipeline/SamplerCore.cpp
- https://github.com/google/swiftshader/blob/master/src/Pipeline/PixelRoutine.cpp

Copyright 2016 The SwiftShader Authors. All Rights Reserved. Apache-2.0;
see LICENSE. The Rust implementation changes storage, bounded admission,
callbacks and error handling. This profile is experimental and unused by Game.
The inspected upstream master is not asserted to be the exact commit bundled
with the recorded Chrome. Actual local browser captures are the oracle.
No SwiftShader runtime is shipped or required on the Waveshare.

The positive-w six-plane coverage in `gpu_profile/clipping.rs` adapts the clip-edge
coordinate arithmetic and retains interpolation from original triangle vertices.
It uses bounded arrays, explicit errors and the existing Rust row evaluator.
The inspected upstream is a reference for implementation; actual recorded
shader readbacks determine the measured profile and its remaining mismatches.

The measured triangle-list profile includes last-vertex assembly before sorting
by shader clip Y and W. The bounded RGBA8 sampler uses separate Float32 row lerps,
callback texel access and explicit unsupported-input/errors. Source-over blending
preserves RGBA8 conversion after each draw. These helpers do not supply other
texture formats, gamma conversion, mipmaps or complete material/pass ownership.

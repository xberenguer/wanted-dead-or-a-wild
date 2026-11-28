# v0.2.12 resource rendering checkpoint

Local source work, based on `5a34b10`; **not an installed v0.2.12 image**.

The retained actor now supplies the exact callback boundaries for real glyph
resources, hidden measurement clones, fitting resets and live camera fitting.
The resource adapter applies original-font bounds and parent transforms, then
reads the result through the existing streamed RGB565 player. It preserves
reflections, bright color values, zero-scale first frames and invisible bounds.
Unsupported shear/rotation is rejected. No draw advances a clock or payment.

- **517 host tests / 79 executables pass.** Full raw output is retained,
  including existing test-only warnings. The optimized test profile retains
  debug assertions and ordinary test overflow checks.
- **126 source cases / 6,957 resource frames match.** Compare-only replay also
  reproduces all 17 independent PNG CPU reference frames. Rust compares every
  one of their 217,156 pixels, then repeats draws to check immutability.
- **Xtensa no_std library code generation passes with warnings denied.** The
  wrapper exercises actual resource apply and streamed draw paths. Its emitted
  size function reports 1,064 bytes for `Resources`; this is not an allocation
  or stack high-water measurement.
- The default historical release verifier passes. It explicitly reports
  `working_source_checked:false` and `live_device_checked:false`. Publication
  admission still requires a matching current source/build/media checkpoint.

[Checks and evidence hashes](checks.json) · [exact checked inputs](checked-inputs.json)
· [source fixture and scope](../../../tests/fixtures/text_resources/README.md)

Model/camera bounds, diagonal TRS geometry and scene/resource factories are
declared harness inputs. The original PNG CPU comparison is not Heaps/GPU
identity, whole-game orchestration, original probabilities or device FPS.
The native ordinary win coordinator, model/camera adapter, real completion
gates, tile/line/VS-overlay composition and audio routing remain unfinished.
Other cinematic/capped handlers and native timing also remain open.

The device was not accessed here; its last verified image remains v0.2.11.
There is no new SDK-linked app, flash or physical acceptance claim. GitHub's
recorded checkpoint remains v0.2.10; the next tenth-version publication is
v0.2.20 with refreshed README, feature/control info and matching showcase media.

Exact test executables were archived privately before the two inactive Cargo
caches were removed. Their archive manifest is retained here. Current v0.2.11
and rollback v0.2.10 firmware/ELF pairs were hash-verified before cleanup.
Original source assets, frozen baselines and earlier evidence were preserved.

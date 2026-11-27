# Milestone releases

The requested GitHub milestones are **v0.2.10, v0.2.20, v0.2.30, and every tenth patch version thereafter**. Intermediate versions remain local development updates. Reaching a version number does not mean its validation has passed. The first repository upload and release are planned for v0.2.10; this document does not record an upload, repository creation, or publication.

Use a **private repository by default** if visibility has not been specified. The simulator contains converted original game art, fonts, animation, and audio. Private development does not establish permission to redistribute those materials publicly. Preserve source attribution and third-party notices, and record any separate decision about public distribution. Do not label original game assets as original simulator work or apply a new source-code licence to them.

## Required evidence for each milestone

- [ ] Finish the intended version scope, or list each deferred item explicitly. Update [ROADMAP.md](ROADMAP.md) using evidence; planned work stays planned until checked.
- [ ] Match the version in both Cargo manifests and lockfiles, the boot log, release notes, and verification record. Record the source commit and any local modifications used to build the image.
- [ ] Pass `cargo +stable test --locked --all-targets` and the standalone display, worker, button, and TE checks listed below. Run the GitHub host workflow on the actual milestone commit once a repository exists.
- [ ] Build the actual Xtensa firmware with a recorded Rust toolchain, linker, SDK dependencies, and command. Record firmware size against its actual app partition, flash offsets, and SHA-256 hashes for every changed firmware or asset image.
- [ ] Flash the intended device using its verified partition layout and verify readback hashes. Record the exact installed build separately from a compiled or uploaded build. Retain the full recovery backup outside Git and release attachments.
- [ ] Measure actual panel-transfer completion intervals on the device. Record sample count, average, worst interval, tested phases, normal/turbo/autoplay settings, and excluded transitions. Test the 30 FPS target in the animated cases included in this milestone. If any case misses it, fix it or identify the measured gap explicitly; do not imply every phase meets a minimum from a base-game average.
- [ ] Check audio on the physical device: quiet boot/default volume, mute, saved volume, relative effect/music levels, transitions, and underrun counters under the tested load. State whether music was enabled. Zero software underruns alone does not prove the output level or sound quality.
- [ ] Inspect the real display while spinning and stopping, including all five reel tops, maximum-size grid corners, seams, overlays, and changed bonus scenes. Compare a stable framebuffer capture with the physical display when diagnosing clipping or tearing. Record observed visual defects and untested cases.
- [ ] Exercise controls and save/resume for changed phases. Test recovery from reset without changing unrelated device partitions.
- [ ] Write a changelog from actual changes and results. For each reference-derived change, record the official demo/version or source asset, transformation, original timeline retained or modified, offline timing policy, and known deviations. Preserve the distinction between implemented rules and unknown proprietary reel weights/probabilities; do not claim original RTP or complete 1:1 behavior.
- [ ] Review the files staged for upload. Exclude full flash backups, private device data, machine caches, credentials, source-download scratch data, and obsolete firmware images. Check third-party HAL licence/notice requirements and asset provenance. Keep useful verification logs and metadata.

## Host commands

Run from the repository root, intended to be this `wanted-round` directory:

```sh
cargo +stable test --locked --all-targets
mkdir -p target/host-checks
rustc +stable --edition=2024 --test firmware/src/round_panel_layout.rs -o target/host-checks/panel-layout
target/host-checks/panel-layout
rustc +stable --edition=2024 --test firmware/src/panel_worker.rs -o target/host-checks/panel-worker
target/host-checks/panel-worker
rustc +stable --edition=2024 --test firmware/src/buttons.rs -o target/host-checks/buttons
target/host-checks/buttons
rustc +stable --edition=2024 --test firmware/src/te_probe.rs -o target/host-checks/te-probe
target/host-checks/te-probe
```

The [host workflow](.github/workflows/host.yml) runs these checks on pushes, pull requests, and manual dispatch. It has read-only repository permissions and does not publish releases. It relies on the committed converted assets used by `include_bytes!`; an asset-free source export needs a separate test-fixture plan.

## Firmware build portability gap

Host CI does **not** establish a portable firmware build. At preparation time, `firmware/rust-toolchain.toml` names the locally installed `roulette-esp` toolchain. `firmware/.cargo/config.toml` contains absolute paths to an Xtensa linker and an external offline vendor cache. `tools/build.py` also defaults to local esptool/Python locations and writes to a workspace-relative `work/firmware-build` directory. Its ELF conversion and size check assume the current device layout.

Before adding firmware CI, provide a reproducible ESP toolchain installation, portable linker/dependency configuration, explicit build-output location, and documented image/partition configuration. Keep the included HAL patch and its provenance. Validate those changes on a clean machine. The existing local build can continue while this gap is documented; it must not be described as a verified clean-clone firmware build.

## Upload procedure at v0.2.10 and subsequent milestones

1. Collect the required evidence and prepare release notes, changelog, verification metadata, and matching firmware/asset hashes locally.
2. For the first milestone, create or select the requested private GitHub repository. Inspect exactly what will be uploaded before the initial commit/push. Keep the source repository rooted at `wanted-round`, so the workflow paths are correct.
3. Upload the milestone source, run host CI, and inspect its result. Tag the validated commit `v0.2.10` (then `v0.2.20`, etc.). Do not retag an already published version to different content.
4. Attach the matching firmware, changed asset images if redistribution is permitted for that repository, checksums, device-specific flashing instructions, and validation results to the milestone release. Describe any limitations plainly. Keep the repository and release private unless a different visibility has been explicitly decided.
5. Confirm the remote commit/tag and release attachments match the reviewed local hashes. Record upload status separately from device installation and physical validation.

No workflow automatically uploads every development version or publishes on every commit. [Display validation](docs/DISPLAY_VALIDATION.md) records the current evidence and its limits.

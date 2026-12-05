# Publication and releases

The user requested **publication now**, under `xberenguer/wanted-dead-or-a-wild`. This overrides the earlier plan to wait for v0.2.10 before the first upload. Publish the current coherent **v0.2.5 development** checkpoint with its actual evidence and unfinished scope. For a new repository, default to private. This repository now exists; preserve its observed visibility when publishing a checkpoint.

Future GitHub checkpoints remain **v0.2.10, v0.2.20, v0.2.30, and every tenth patch thereafter**. Keep intermediate development versions local unless the user requests an additional upload. Version numbers do not establish validation, and publishing does not complete the full-fidelity goal.

Every tenth-version push includes the README and showcase refresh in the same
publication checkpoint: current release information, feature and control
descriptions, screenshots, graphics and recorded gameplay GIFs. Match these to
the version being published and its demonstrated behavior. Keep any older
reference or historical media explicitly labelled with its actual version.

## Keep the front page current

`release/current.json` records the latest **published** build. Its optional `latest_device` pointer identifies a later local installation through a separate development record. Update that pointer when installation or acceptance changes; preserve published build/media facts. The records must distinguish:

- Current source commit/version and any modifications used for the build.
- Latest compiled candidate versus actually installed app/asset hashes.
- Readback verification versus completed native/physical/reference checks.
- Current limitations and links to the exact evidence files.
- The historical v0.2.4 rollback baseline, separately labelled.

README and the gameplay guide link this pointer. Captures keep their own build/version in `docs/media/manifest.json`; an older picture must not silently acquire a newer capture label. Update current headlines when a new verified screen replaces an old rejected draft. Historical evidence stays historical.

`python3 tools/check_current_release.py` verifies recorded source files against their exact Git commits, asset/evidence hashes, media timing, and the separate recorded device installation. It does not contact the device or establish current physical acceptance. Full Git history is required; CI checks out `fetch-depth: 0`. Exported recorder files use an explicit `recorder_snapshot_commit`; this is the exact later archive of those files, distinct from the recording's earlier `source_commit` base. Existing animation manifests and captures remain unchanged.

Before publication, also run `python3 tools/check_current_release.py --match-source`. This requires both working Cargo versions and every recorded build source file to match the published record being prepared. It intentionally refuses a v0.2.7 working tree while `current.json` still publishes v0.2.5. Passing the default historical-evidence check is not publication admission. Refresh the showcase manifest and recordings for each publication checkpoint; no old GIF is relabelled as a newer build.


A user-requested offline checkpoint may publish a **compiled-only development preview** using `acceptance_profile: compiled-preview-v1`. Its installation/readback flags must both be false. Its native record must explicitly say `passed:false`, `status:not_run`, the matching app hash and why no device checks ran. A failed hardware run cannot be relabelled not-run. Preserve the separate latest-device pointer and its historical acceptance. The release checker returns `matching_native_evidence:false` for this profile. This records an uninstalled candidate; it does not satisfy hardware or full-fidelity acceptance. Ordinary installed-preview records retain all existing readback/native requirements.

`release/wanted-waveshare.bin` currently names the **frozen v0.2.4 rollback image**, SHA256 `12984dbad78d19526146ef2b7cec5b21670e8be51e2614e2064f9c0b00edccd8`. It is not the latest development image. Never select an upload merely by this generic filename. Release attachments need explicit version/build names, hashes and matching metadata.

## Before each publication

- [ ] Finish a coherent source checkpoint. Record unfinished features; do not include another agent's half-integrated source change.
- [ ] Match both Cargo versions/lockfiles, boot version, changelog and current-build record. Record the source commit and dirty-build details where relevant.
- [ ] Run `cargo +stable test --locked --all-targets`, the host workflow's compare-only Node fixtures and standalone firmware-module checks. After pushing, inspect CI on that actual commit.
- [ ] For a firmware attachment, record the real Xtensa toolchain/linker/dependencies, command, partition/asset ABI, image bytes and SHA256. A source push does not establish a portable firmware build.
- [ ] Identify the installed device/app/assets separately. Flash/readback evidence must name the exact image; retain the recovery backup outside Git/release attachments.
- [ ] Record native checks by phase, settings and sample count. Include worst panel interval and excluded transfers. State music on/off. Average FPS or zero software underruns does not establish a 30 FPS minimum, optical tearing or physical audio quality.
- [ ] Exercise changed controls, autoplay/bonus continuation and save/resume. Distinguish a controlled restart from brownout endurance.
- [ ] Refresh README/current evidence/gameplay captions. Use genuine captures; label forced diagnostics, historical builds and source-only prototypes. Do not manufacture an outcome sequence for a showcase.
- [ ] At every tenth patch, include updated screenshots, graphics and recorded gameplay GIFs with the README refresh. Verify embedded media links, capture versions and manifests before pushing.
- [ ] Review staged files and history for secrets, unrelated personal/device data, backups and build caches. Retain asset attribution and the bundled HAL/storage notices. Keep original-asset distribution scope separate from the Rust project license.
- [ ] Preserve provisional-math disclosures. Original strips/probabilities/server order are unavailable; local model measurements are not original RTP.

The [host workflow](.github/workflows/host.yml) has read-only permissions. It tests source and included converted assets; it does not build/flash Xtensa firmware, create tags, or publish releases. [GitHub/build details](docs/GITHUB.md) list remaining portability work.

## Publish and verify

1. Prepare source, documentation, current metadata, capture manifest and release notes locally.
2. Push the reviewed coherent checkpoint to the requested repository and inspect host CI.
3. If creating a release, keep unfinished game builds marked as development/prerelease. Tag only the reviewed commit; do not retag a published version to different content. Later tenth-version milestones use their actual versions.
4. Run `python3 tools/package_flasher.py --tag-commit <full-reviewed-tag-commit>` with the exact release app. Attach all fourteen BIN payloads, `flasher-release.json`, `FLASHER-SHA256SUMS`, `current.json` and the matching `.build.json` receipt. Check every checksum. Keep recovery backups and unrelated applications out of attachments.
5. Verify the remote commit/tag and uploaded attachment hashes. The website checks for the highest published numeric Wanted version approximately every fifteen minutes, including its development channel. It only promotes a complete validated package. Confirm the signed flasher offers the intended version. Record publication, device installation and physical acceptance separately.

There is no automatic publish-on-every-commit workflow. The source goal and all known fidelity/performance/math gaps remain open after this first publication.

The main README is the player guide. Keep release announcements, corrective-checkpoint narratives, test counts and build handoffs in release notes, the changelog and developer documentation. Do not prepend them to the README.

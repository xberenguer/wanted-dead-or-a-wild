# Publication and releases

The user requested **publication now**, under `xberenguer/wanted-dead-or-a-wild`. This overrides the earlier plan to wait for v0.2.10 before the first upload. Publish the current coherent **v0.2.5 development** checkpoint with its actual evidence and unfinished scope. Keep the repository **private by default** unless the user chooses otherwise.

Future milestone releases remain **v0.2.10, v0.2.20, v0.2.30, and every tenth patch thereafter**. Intermediate development updates may be pushed without claiming a completed milestone. Version numbers do not establish validation, and publishing does not complete the full-fidelity goal.

## Keep the front page current

`release/current.json` is the current-build pointer. Update it in the same checkpoint as changes to the installed build or acceptance status. It must distinguish:

- Current source commit/version and any modifications used for the build.
- Latest compiled candidate versus actually installed app/asset hashes.
- Readback verification versus completed native/physical/reference checks.
- Current limitations and links to the exact evidence files.
- The historical v0.2.4 rollback baseline, separately labelled.

README and the gameplay guide link this pointer. Captures keep their own build/version in `docs/media/manifest.json`; an older picture must not silently acquire a newer capture label. Update current headlines when a new verified screen replaces an old rejected draft. Historical evidence stays historical.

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
- [ ] Review staged files and history for secrets, unrelated personal/device data, backups and build caches. Retain asset attribution and the bundled HAL/storage notices. Keep original-asset distribution scope separate from the Rust project license.
- [ ] Preserve provisional-math disclosures. Original strips/probabilities/server order are unavailable; local model measurements are not original RTP.

The [host workflow](.github/workflows/host.yml) has read-only permissions. It tests source and included converted assets; it does not build/flash Xtensa firmware, create tags, or publish releases. [GitHub/build details](docs/GITHUB.md) list remaining portability work.

## Publish and verify

1. Prepare source, documentation, current metadata, capture manifest and release notes locally.
2. Push the reviewed coherent checkpoint to the requested private repository and inspect host CI.
3. If creating a release, mark unfinished v0.2.5 as development/prerelease. Tag only the reviewed commit; do not retag a published version to different content. Later tenth-version milestones use their actual versions.
4. Attach only explicitly matched firmware/assets/checksums/instructions for the intended device layout. Keep recovery backups and unrelated applications out of attachments.
5. Verify the remote commit/tag and uploaded attachment hashes. Record repository publication, binary publication, device installation and acceptance as separate facts.

There is no automatic publish-on-every-commit workflow. The source goal and all known fidelity/performance/math gaps remain open after this first publication.

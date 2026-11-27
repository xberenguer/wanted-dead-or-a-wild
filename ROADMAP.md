# Roadmap

This is the planned sequence supplied for v0.2.2 through v0.2.26. It is an implementation plan, not a completion record. Work may move between versions when reference comparison or device testing exposes dependencies. GitHub uploads are scheduled every tenth patch version, beginning at v0.2.10.

These first 25 versions are an initial planning window, not a cap. Development continues beyond v0.2.26 for as many versions as needed toward the full-fidelity goal, with no fixed completion version or date promised. GitHub uploads continue every tenth patch version, starting at v0.2.10.

## Verified baseline

The stored v0.2.1 device record reports 338 consecutive steady base-game reel-display completion intervals: 26.8 ms average (37.31 FPS), 27.652 ms worst, and zero audio underruns with volume at 2% and music disabled. Full and scene-change transfers are excluded. These results do not establish a 30 FPS minimum for every bonus or every future build. See [display validation](docs/DISPLAY_VALIDATION.md) and [release/verification.json](release/verification.json).

The current code contains the Rust simulator, dual-core framebuffer pipeline, physical-button controls, quiet volume handling, persistence, converted original static assets and regular-symbol win animation frames, and reference-derived normal/turbo motion curves. Full original VS/bonus presentation and exact original outcome probabilities are not verified. The original proprietary reel weights and probabilities remain unknown; simulator math must continue to be identified as provisional.

## Planned versions

| Version | Intended work | Status |
| --- | --- | --- |
| v0.2.2 | Maximum cabinet fit, reel proportions, icons, HUD, and reel seam fix. | Installed and tested; larger HUD values requested for the next update |
| v0.2.3 | Investigate physical tearing and measure the display TE signal. | Planned |
| v0.2.4 | Compare normal reel motion against the original reference. | Planned |
| v0.2.5 | Compare turbo and quick-stop behavior against the original reference. | Planned |
| v0.2.6 | Play the original VS body animation. | Planned |
| v0.2.7 | Match VS digit placement and motion. | Planned |
| v0.2.8 | Match VS cue timing. | Planned |
| v0.2.9 | Match regular-win sequencing and overlays. | Planned |
| **v0.2.10** | **First GitHub upload:** documentation, changelog, validation evidence, and explicit gaps. | Planned; no repository upload recorded |
| v0.2.11 | Train intro presentation. | Planned |
| v0.2.12 | Train sticky-wild visuals. | Planned |
| v0.2.13 | Train audio, music, and completion presentation. | Planned |
| v0.2.14 | Duel intro presentation. | Planned |
| v0.2.15 | Duel free-spin presentation. | Planned |
| v0.2.16 | Dead Man's Hand intro presentation. | Planned |
| v0.2.17 | Collection, multiplier, and respin presentation. | Planned |
| v0.2.18 | Showdown presentation. | Planned |
| v0.2.19 | Bonus exit presentation. | Planned |
| **v0.2.20** | **Second GitHub upload:** matching source, release evidence, and device validation. | Planned |
| v0.2.21 | Win counting and win tiers. | Planned |
| v0.2.22 | Music layers, transitions, relative levels, and quiet volume control. | Planned |
| v0.2.23 | HUD and menu typography closer to the original style. | Planned |
| v0.2.24 | Resume coverage for every implemented phase. | Planned |
| v0.2.25 | Extended performance, audio, and autoplay testing. | Planned |
| v0.2.26 | Full reference comparison and corrections. | Planned; does not imply unavailable proprietary math can be recovered |

## Completion rule

Change a row's status only after the implemented behavior, relevant host checks, physical-device observations, and reference comparison are recorded. Link the evidence and state remaining differences. Use [RELEASE_PROCESS.md](RELEASE_PROCESS.md) for milestone checks. Later GitHub milestones continue at v0.2.30, v0.2.40, and so on; their feature scope is not assigned here.

# Roadmap

This is the planned sequence supplied for v0.2.2 through v0.2.26. It is an implementation plan, not a completion record. Work may move between versions when reference comparison or device testing exposes dependencies. GitHub uploads are scheduled every tenth patch version, beginning at v0.2.10.

These first 25 versions are an initial planning window, not a cap. Development continues beyond v0.2.26 for as many versions as needed toward the full-fidelity goal, with no fixed completion version or date promised. GitHub uploads continue every tenth patch version, starting at v0.2.10.

## Verified baseline

The last completed verification milestone is **v0.2.4**, with 167 host/standalone checks passing and final app readback verified. Its historical normal/Turbo/five-VS panel-completion averages were 31.74 / 31.58 / 31.38 FPS; the broader 1,981-interval motion run averaged 35.54 FPS, with a 100.382 ms worst interval and zero audio underruns or VS decoder errors. Music and the user's 1% volume were preserved. Controlled hard-reset entry/settings/award recovery checks passed without a second stake or duplicate payout. Full/scene transfers and USB snapshots are excluded, and averages do not establish a 30 FPS minimum or tear-free output. See [release/verification-v0.2.4.json](release/verification-v0.2.4.json).

The installed build is now **v0.2.5 development**, with source-corrected Train sticky/backing composition, original sticky glow and sound, expanded effect transfers and compatible visual saves. It passes 254 host checks, with 33 checks retained for unchanged standalone modules, plus quiet regular/Train device checks. Audio is serviced between sticky draws; the repeated muted diagnostic drops from two underruns to zero. Heavy Train runs at 16.579 FPS for 25 synchronized glows, below target; performance, complete ordinary wins/countups, moving-object depth/lifecycle, bonus cinematics, lighting, music/audio synchronization and optical acceptance remain unfinished. See [current development evidence](release/development-audio-poll-v0.2.5.json). Proprietary ordered reel strips, outcome probabilities and server action order are unknown; provisional weights and local left-to-right VS action order remain explicit. Earlier version measurements remain historical evidence.

VS work originally assigned to v0.2.6–v0.2.8 was consolidated into v0.2.4. Those rows record work done early, not three additional releases of the same feature. Later unimplemented work can move forward as device/reference checks establish the next scope; version numbers must not be padded to preserve the initial allocation.

The latest source includes a measured [math audit](docs/MATH_AUDIT.md), original
bonus-buy card, static Duel introduction and source Reel-offset correction. The title/card app and icon data are now installed/readback verified, with quiet native captures and controls passing; see [current evidence](release/development-title-card-v0.2.5.json). The static Duel draft failed proportion review and is deliberately uninstalled. Train carriage/rails have an isolated
source-derived textured-quad prototype; the installed blue scene remains incomplete.
Original probabilities are still unavailable, and the measured local model has
large RTP discrepancies. Probability fidelity remains a separate outstanding task.

## Planned versions

| Version | Intended work | Status |
| --- | --- | --- |
| v0.2.2 | Maximum cabinet fit, reel proportions, icons, HUD, and reel seam fix. | Installed and tested; larger HUD values requested for the next update |
| v0.2.3 | Larger 16px HUD values and 9px labels, separate FREE SPINS badge, direct left/right Volume editor, button-chord handling; investigate physical tearing and measure the display TE signal. | Installed and device-tested; 122 checks, 37.35 FPS recorded, 1% preserved, startup TE measured; user visual feedback remains open |
| v0.2.4 | Integrate original VS body/numerals/choreography/audio, resume state, upper-flash staging, exact copy/mask optimizations, and two-buffer RAMWRC streaming. | Installed/readback verified; 167 checks, normal/Turbo/five-VS and controlled restart checks passed; 100 ms peaks and optical/audio acceptance remain open |
| v0.2.5 | Replace improvised win presentation with original green payline/sticky assets and source sequencing; correct reference-backed HUD/bet gaps and investigate heavy frame-time peaks. | Development installed/readback verified; original sticky art/clock/sound and corrected backing/stencil/order/overflow are active. Source grouping/fonts/ordinary-win actors are staged; green lines and full countups remain unconnected. Heavy30FPS and reference acceptance remain open |
| v0.2.6 (original allocation) | Play the original VS body animation. | Installed early in v0.2.4; no separate duplicate release reserved |
| v0.2.7 (original allocation) | Match VS digit placement and motion. | Installed early in v0.2.4; device/reference acceptance remains part of its validation |
| v0.2.8 (original allocation) | Match VS cue timing. | Routing/choreography installed early in v0.2.4; physical audio validation pending |
| v0.2.9 | Match regular-win sequencing and overlays. | Planned |
| **v0.2.10** | **First GitHub upload:** documentation, changelog, validation evidence, and explicit gaps. | Planned; no repository upload recorded |
| v0.2.11 | Train intro presentation. | Planned |
| v0.2.12 | Train sticky-wild visuals. | Original glow/clock/sound integrated early in v0.2.5 development; persistent carriage/rails/focus and complete scene presentation remain |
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

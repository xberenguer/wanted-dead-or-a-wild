# v0.2.8 builder and native owner review

**No remaining blocker found within the read-only source/artifact scope.** Exact reviewed hashes are in `REPORT.json`. No compiler, tests, serial port or flash operation was invoked by this reviewer.

## Build artifact guards

Independently verified the actual versioned image: **1,167,296 bytes**, SHA-256 `16505ae1e5b157d34dae4844387cef5374c3b1f9b118714ba0c3b5f35b7dec74`. Its descriptor has ESP32-S3 chip ID9, magic0xabcd5432, version0.2.8, project `wanted-waveshare`, and actual ELF SHA `ad8c9d2a7a10d03e8fe643df9e1330673ae4264ba597497a66747e6e79aa7f9e`. The actual ELF was independently hashed; all **477** build fingerprints match current files, including the native policy JSON.

The image is **53,184 bytes too large for the old slot**. OTA0 capacity leaves **4,534,336 bytes**; capacity does not perform or authorize migration. The generic v0.2.4 rollback and named v0.2.7 image remain byte-identical to their pinned12984d/400c hashes.

The builder's default remains the old slot, with exact CSV geometry checks. It creates versioned images only, requires explicit replacement of a differing versioned image, and hard-refuses the generic recovery name. Descriptor/source/size gates run before artifact promotion. The revised metadata-first/image-last sequence preserves the old image on metadata failure and restores prior metadata if image promotion fails. Two filesystem names are not power-fail atomic; consumers must verify matching hashes. No build automatically flashes.

The11 build-tool cases include actual pipeline logic with mocked executables, metadata/image rename failure, stale descriptor version and source mutation. Root reports them passing; this review read their source without rerunning them.

## PSRAM and initialization

The owner allocation follows the active background, using compiler-derived `size_of`/`align_of` plus the existing total-extent assertion. It is disjoint from immutable banks, both exchange framebuffers, VS, FX and background. The retained type's reference target layout is **77,544 bytes, align8**: owner range **7,419,336..7,496,880**, leaving **891,728 bytes** in8MiB. Actual main derives these extents from the compiler instead of a hardcoded arena size.

`MaybeUninit` initialization writes every model/draw/scope field in place before exposing typed references; no whole77KiB aggregate is constructed on the main stack. Owner initialization follows asset loading and clock rebasing. `sound.pump()` brackets both initialization and timed updates. These are bounded unpolled operations internally; native latency, stack high-water and audio underrun acceptance remain unmeasured for this candidate.

## Update and draw lifecycle

There are three observer sites: after physical events, after each handled USB command, and after the App.tick position. Observation admits mutations without advancing deferred state. One `owner.update` call exists, inside the same **elapsed≥25ms** traversal as `advance_effects`. Draws, USB snapshots, audio callbacks and repeated observers cannot advance it. Only actual T/Y and J/K forced-state writes explicitly invalidate; diagnostic ?/C and proof traffic do not opt out the owner.

The owner Frame wraps the existing native FX frame, forwarding its before/after/poll responsibilities. Complete retained admission skips both legacy static and rolling backings; incoherent snapshots use the complete legacy pass for that draw. Unsupported/faulted sessions permanently opt out, without silently reseeding identities. The frame/closure/FX/audio borrows end before VS rendering and framebuffer submission, so neither core1 nor USB retains owner/model borrows.

The declared policy file's SHA exactly matches `POLICY_SHA256`. It remains an explicit native registration/content/completion policy; original strips/server probabilities and full win/feature actor lifecycles are not established by this work. Root reports12 focused owner/producer checks passed; the full host suite was still running at this review handoff.

This review verifies source structure and actual compiled artifacts, not native gameplay FPS, optical parity, physical audio quality, or completion of the guarded larger-slot migration.

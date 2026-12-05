# v0.2.30 — shared source-animation storage and fade rendering

**Compiled development preview; not installed or device-tested.** Five fresh
continuous host recordings and five full-size previews accompany this tenth
version. They demonstrate actual current simulator play, not original casino
footage, device FPS or proof that unconnected source actors are active.

Production source `7e1ee297dee3ab599dc2b0d1dc90a236bdbfb0e1`. Normal app5,140,096bytes,
SHA256 `b37aafd5854ef7b5eb1ae8f340e54cbfebdbe2d7fd99f4a3d866c09805815638`; ELF
`ad590956ddaad43a1eef152ca134266b6efa152a8c8abefda6b528eece55d800`. App slot5,701,632bytes, spare561,536bytes.
[Compiler receipt](../../../release/wanted-waveshare-v0.2.30.build.json).
No USB, flash, readback, listening, optical or physical-performance check.
Last verified device build18 remains a separate historical record.

## Changes since the20 checkpoint

Original cabinet/reel actors now fade separately for250ms before results while
scene RGB dims independently. Real feature scenery remains behind countups and
exit fades. RGB565 dim/mask work uses exact channel lookup tables, preserving
reference pixels while reducing measured host CPU work. These are the21/22
changes; host timings do not establish device FPS.

Source win parents, complete phase-list traversal, target selection, original
symbol/global property recipes, named/tween bodies and common starts/ends are
ported and tested. Their complete normal-game start/parent/renderer integration
is unfinished. The normal award timeout/highlight cycle remains active.

Normal firmware does allocate retained symbol targets and the real named
animator update/cancel path, with construction keys, pool-reuse lifetimes,
zero-time callbacks, source cache reset and cancellation order. Native blank
owns a real empty holder. Independent per-object catalog descriptors retain
first-tile/name assignments and mapped playback speeds without leaking across
symbols sharing atlas frames. Unexpected unconnected completions fail closed.

Shared line storage retains complete per-material queues and all actor/end
joins, reserving selected materials only. Full-grid original-source stress
cases match every callback/snapshot with240 retained materials. A512-material
arena provides explicit planning capacity without evicting source tails.
Text/property records store axis presence masks and one shared four-entry bank
per channel, preserving the existing active+scheduled admission limit. Capture
records retain actual transforms and reference immutable input/binding metadata;
clone resources retain their used step/style rather than duplicate snapshots.

## Target memory and bounds

|Actual S3 type/layout|Previous29 bytes|30 bytes|
|---|---:|---:|
|One property wrapper|3472|1040|
|Normal native reel arena|436256|358432|
|Retained target resources within that arena|245680|167856|
|Proposed32-actor keyed text layer|300320|189728|
|Proposed32-actor line arena,512 shared materials|721312|240800|

The declared additional controllers total533232bytes against a historical
arithmetic610840-byte remainder, leaving77608bytes before remaining glue.
This is a preliminary plan, **not complete runtime admission**. Actual WinArena
ownership, parent/attachment/Spine costs, whole-game tails, reentrancy and stack
peaks still need validation. Exported target entry frames are not call-stack
peaks. [Warnings-denied target probe](target-layout.json)
· [Shared lines](../v0.2.30-line-storage/README.md)
· [Packed text regression scope](../../../tests/fixtures/text_storage/README.md).

## Verification and media

753 Rust tests across138 executables,40 standalone firmware
checks,34 workflow source/crypto/math/tool steps and18 release-verifier tests
pass. The independent original-source corpora remain unchanged; old simulator
baselines are explicitly separate from original-game oracles. Mixed public
operations preserve every cached float bit, completion and refusal. All11 text
profiles match11508 old-engine observations and74 measurements. Resource tests
retain original text/fitting and independent PNG pixel checks.

Five silent continuous host GIFs total77.2seconds, each with exact encoded
source-window duration. Five466x466 previews show current Menu, Settings and
settled results from public bonus purchases; they do not prove device boot or
funding. Source snapshots, traces, hashes, inputs and encoder settings are
retained. [Recordings](../../media/animations.json)
· [Preview provenance](../../media/v0.2.30-host/manifest.json).

Payout, entropy, save-format and external asset bytes are unchanged. The existing
115M complete-paid-round local-model audit remains valid; this is no new
calibration, original server weighting or certification claim.

## Still open

Normal win starts, parent/phase dispatch, attachment/Spine material binding,
renderer takeover and Game continuation; complete feature cinematics/lighting,
remaining audio/big-win presentation; device/autoplay/optical/listening acceptance
and sustained30FPS. The full recreation goal remains active after publication.

## Storage and artifact preservation

Complete753-test executable archive SHA256
`7c96cd976f37cec603d3e8dd8020cc92355f774931c5cc0e2dc318b8c91c748c`; every member re-read and verified. Matched30, previous29
and rollback17 app/ELF pairs, codegen and both media executables are preserved.
Stopped own host/codegen/SDK/recorder/preview caches and only the exact superseded
750-test host-only archive were cleared after verification. Source, firmware,
reference assets, goldens, reports, backups and journals remain. Measured free
space after cleanup: 11.12GiB. [Storage report](storage-checks.json)
· [Protected pairs](protected-firmware-check.json). No other project's cache or
personal data was deleted. Host/SDK disk stop floors remained2GiB/3GiB.

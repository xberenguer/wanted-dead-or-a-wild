# Disk hygiene

The user requested ongoing cleanup of obsolete builds because the Mac nearly
ran out of space. Check free space before large SDK builds, host builds or image
bakes. After a validated milestone, remove inactive, regenerable build caches
when useful; preserve the current firmware image and its rollback image first.
Keep at least 10 GiB free when safe cache cleanup can achieve it.

`tools/cleanup_builds.py` is dry-run by default. Inspect its plan, then add
`--execute` for inactive Cargo caches. Normally use `--min-age-hours 168`; when
free space is below 10 GiB, use 48. Pass the intended root explicitly, such as the
workspace or `/Users/xyz/Documents/Codex`. It checks Cargo markers, metadata,
age and advisory build locks. Explicitly exclude active agent/build directories.
Immediate cleanup with age 0 is appropriate only after confirming all affected
builds have stopped and archiving any needed ELF/binary evidence.

Preserve all source checkouts, Git history, original/reference assets, test
goldens, reports, deliverables, device backups, save journals, current flash
candidate and rollback files. Never treat a directory named `build` or `target`
alone as authorization to delete it. Do not delete personal files or system
files. The daily app automation performs aged-cache checks; do the same during
large development sessions rather than relying on the scheduled run alone.

Private host-test executable archives are regenerable build outputs. Keep the
latest complete validated archive and its manifest. Once a replacement archive
and the current/rollback firmware pairs have been hash-verified, superseded
host-only archives may be removed by exact path and matching manifest hash.
Preserve their JSON manifests, source commits, fixtures and raw reports. This
does not authorize deleting firmware, recovery, original-asset or deliverable
archives. Do not accumulate a full host binary bundle at every source substep.

# GitHub checkpoints

The user requested GitHub updates every tenth patch version: v0.2.10,
v0.2.20, v0.2.30 and onward. The initial v0.2.5 preview is an explicitly
authorized exception. At each checkpoint, update matching source and firmware,
checksums, current release facts, README, changelog, feature/control guides, screenshots,
graphics and actual recorded animation previews for demonstrated features.

Preserve capture provenance and identify host recordings, native framebuffer
captures, original-reference material and forced diagnostic cases accurately.
Host recording frame rate is not physical-device performance. Do not assemble
separate outcomes into alleged recorded gameplay or claim original math/GPU
parity from the simulator's own reference frames. Keep old evidence historical.
Follow RELEASE_PROCESS.md and validate tools/check_current_release.py before
publication. A source push, CI pass, release upload, flash readback and physical
acceptance are separate outcomes. Never retag a published release to new code.

# Volume and menu preferences

The user requested a10% factory default, retaining saved levels including mute.
Do not reintroduce forced1% or10% startup caps. In Volume, the large button raises,
the small button lowers, and small hold returns without an extra level change.
Keep1% increments through10%, then10% increments. The Menu shows the built version.
If quiet device QA temporarily lowers a user's volume, restore the prior level
before handing the device back; do not silently leave a test override saved.

# Mathematics

The local balanced model lives in `src/math_model.rs`. Probability/payout changes
require a fresh complete-paid-round audit of Base and all three buys, with
separate calibration and validation seeds and actual purchase-cost denominators.
Run `tools/check_math_balance.py` and preserve the source fingerprints and
confidence limits. Never suppress rare outcomes, truncate feature tails, adjust
results against session history or describe local tuning as original server math.

# Isolated prototypes and exports

Shared source assets and fixture symlinks in a work copy are read-only. Resolve
the destination and every existing parent before creating directories or
writing exports; require the resolved path to stay inside the intended work
directory. Do not follow fixture symlinks when exporting new files. Root owns
adoption into the production checkout, including test fixtures and documentation.

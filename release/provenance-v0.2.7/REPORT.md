# Release provenance review

**No blocker found.** Read-only review of the checker, its14 adversarial cases, host workflow, release process, published v0.2.5 pointer and separate v0.2.7 device record. Exact reviewed hashes are pinned in `REPORT.json`. No tests or SDK builds were duplicated for this review.

The default check remains strict against exact historical Git blobs, recorded build identity, immutable recorder archive, assets/evidence/media hashes, GIF timing, source clock, and continuous captured-frame indices. It never substitutes current source for a missing historical snapshot. The additional `--match-source` path requires current package versions and all recorded build source fingerprints, so default historical validation is not publication admission.

The v0.2.7 `latest_device` record is independently bound to its own source commit/version, build bytes/hash, successful install/readback, and host/standalone/native evidence. It does not relabel v0.2.5 captures. Return metadata explicitly says `live_device_checked=false`; the release process and workflow make the same distinction. Explicit `require` checks survive Python optimization; this review did not rerun root's normal/-O checks.

CI fetches full Git history and preserves read-only permissions. There is no native build/flash or automatic publication path. The optional local versioned firmware is checked if present; absence does not masquerade as a live device check. This is retained-evidence integrity, not independent authentication or repetition of prior device observations.

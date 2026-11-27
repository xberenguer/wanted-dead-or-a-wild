# Build-cache cleanup

On 27 November 2026, cleanup removed 88 obsolete Cargo cache directories and
reclaimed about 12.9 GiB. Available disk space increased from about 0.95 GiB to
13.85 GiB. These are recorded measurements, not a guarantee about future disk use.

Source checkouts, original/reference assets, test goldens, release evidence,
device backup, current firmware and rollback images were retained. The device
backup and current/new firmware SHA256 values were checked unchanged afterward.
The current SDK ELF was archived before its generated target cache was removed.
An active Train-renderer cache was excluded.

The user requested ongoing cleanup. A daily app heartbeat checks aged Cargo
caches; the project's AGENTS.md also requires space checks during large build
sessions. Normal cache age is seven days, reduced to two days below 10 GiB free.
The automation does not delete other personal or system files.

The utility requires both the standard Cargo CACHEDIR.TAG signature and valid
.rustc_info.json. It rejects source roots, follows no directory symlinks,
respects exclusions, skips recent data and active advisory Cargo locks, and
protects recognized backup filenames. It is dry-run by default:

```sh
python3 tools/cleanup_builds.py --root /path/to/Codex --min-age-hours 168
```

Review that plan before repeating with `--execute` and an optional `--log` path.
Never delete a directory solely because it is named target or build. Four
disposable-filesystem tests cover age/dry-run, source/metadata guards, live
locks, exclusions, backup sentinels and symlink escape.

Detailed local inventories remain in the workspace work directory; they are
excluded from the repository because they include other local project paths.

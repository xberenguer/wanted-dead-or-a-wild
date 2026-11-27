#!/usr/bin/env python3
"""Remove inactive, reproducible Cargo caches. Dry-run unless --execute."""
from contextlib import ExitStack
from pathlib import Path
import argparse
import fcntl
import json
import os
import shutil
import time

SIGNATURE = 'Signature: 8a477f597d28d172789f06886806bc55'
SKIP = {'.git', '.venv', 'venv', 'node_modules'}


def is_cache(path):
    if path.is_symlink() or not path.is_dir():
        return False
    if any((path / name).exists() for name in ['Cargo.toml', 'src', '.git']):
        return False
    marker, rust = path / 'CACHEDIR.TAG', path / '.rustc_info.json'
    if marker.is_symlink() or rust.is_symlink():
        return False
    try:
        return SIGNATURE in marker.read_text() and isinstance(json.loads(rust.read_text()), dict)
    except (OSError, ValueError):
        return False


def discover(root):
    for directory, dirs, files in os.walk(root, followlinks=False):
        dirs[:] = [name for name in dirs
                   if name not in SKIP and not Path(directory, name).is_symlink()]
        path = Path(directory)
        if 'CACHEDIR.TAG' in files and is_cache(path):
            yield path
            dirs[:] = []


def inspect_cache(path):
    size, modified, locks = 0, path.stat().st_mtime, []
    for directory, dirs, files in os.walk(path, followlinks=False):
        dirs[:] = [name for name in dirs if not Path(directory, name).is_symlink()]
        modified = max(modified, Path(directory).stat().st_mtime)
        for name in files:
            file = Path(directory, name)
            if file.is_symlink():
                continue
            stat = file.stat()
            size += stat.st_size
            modified = max(modified, stat.st_mtime)
            if name == '.cargo-lock':
                locks.append(file)
            if name.startswith(('device-before-', 'save-journal-')):
                raise ValueError('Protected backup inside cache: ' + str(file))
    return size, modified, locks


def _free_bytes(fd):
    stats = os.fstatvfs(fd)
    return stats.f_bavail * stats.f_frsize


def clean(root, min_age_hours=168, execute=False, excludes=()):
    root = Path(root).resolve(strict=True)
    # Keep a handle on the same filesystem even if root itself is a cache and
    # gets removed. Its parent may be a different mount, so measure by fd.
    with ExitStack() as disk:
        root_fd = os.open(root, os.O_RDONLY)
        disk.callback(os.close, root_fd)
        excludes = [Path(path).resolve() for path in excludes]
        cutoff = time.time() - min_age_hours * 3600
        report = {'root': str(root), 'execute': execute, 'minimum_age_hours': min_age_hours,
                  'free_before_bytes': _free_bytes(root_fd),
                  'eligible': [], 'removed': [], 'skipped': []}
        for path in discover(root):
            resolved = path.resolve()
            if any(resolved == e or resolved.is_relative_to(e) or e.is_relative_to(resolved)
                   for e in excludes):
                report['skipped'].append({'path': str(path), 'reason': 'explicitly excluded'})
                continue
            try:
                size, modified, locks = inspect_cache(path)
                if modified > cutoff:
                    report['skipped'].append({'path': str(path), 'reason': 'recently modified'})
                    continue
                with ExitStack() as held:
                    for lock in locks:
                        fd = held.enter_context(lock.open('rb'))
                        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    # Check again after locking. Never follow a replaced link or
                    # delete source merely because it acquired a familiar name.
                    if path.is_symlink() or path.resolve() != resolved or not resolved.is_relative_to(root):
                        raise ValueError('Cache path changed')
                    if not is_cache(path) or inspect_cache(path)[1] > cutoff:
                        raise ValueError('Cache changed while inspecting')
                    record = {'path': str(path), 'logical_bytes': size, 'last_modified': modified}
                    report['eligible'].append(record)
                    if execute:
                        shutil.rmtree(path)
                        report['removed'].append(record)
            except (OSError, ValueError) as error:
                report['skipped'].append({'path': str(path), 'reason': str(error)})
        report['free_after_bytes'] = _free_bytes(root_fd)
        report['reclaimed_bytes'] = report['free_after_bytes'] - report['free_before_bytes']
        return report

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', required=True, type=Path)
    parser.add_argument('--min-age-hours', type=float, default=168)
    parser.add_argument('--exclude', action='append', default=[], type=Path)
    parser.add_argument('--log', type=Path)
    parser.add_argument('--execute', action='store_true')
    args = parser.parse_args()
    if args.min_age_hours < 0:
        parser.error('minimum age must be nonnegative')
    report = clean(args.root, args.min_age_hours, args.execute, args.exclude)
    text = json.dumps(report, indent=2) + '\n'
    if args.log:
        args.log.parent.mkdir(parents=True, exist_ok=True)
        args.log.write_text(text)
    print(text, end='')


if __name__ == '__main__':
    main()

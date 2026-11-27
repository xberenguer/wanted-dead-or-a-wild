"""Safety checks with disposable caches, genuine locks and outside sentinels."""
from pathlib import Path
import fcntl
import json
import os
import tempfile
import time
import unittest
import cleanup_builds as tool


class CleanupTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()

    def cache(self, name):
        path = self.root / name
        path.mkdir(parents=True)
        (path / 'CACHEDIR.TAG').write_text(tool.SIGNATURE)
        (path / '.rustc_info.json').write_text(json.dumps({'rustc_fingerprint': 1}))
        (path / 'debug').mkdir()
        (path / 'debug' / 'artifact').write_bytes(b'x' * 8192)
        old = time.time() - 30 * 86400
        for item in sorted(path.rglob('*'), reverse=True):
            os.utime(item, (old, old))
        os.utime(path, (old, old))
        return path

    def test_dry_run_and_age_cutoff_preserve_recent_and_source_files(self):
        old = self.cache('old/target')
        recent = self.cache('recent/target')
        (recent / 'debug' / 'artifact').write_bytes(b'recent')
        source = self.root / 'project/src'
        source.mkdir(parents=True)
        (source / 'main.rs').write_text('source')
        report = tool.clean(self.root)
        self.assertEqual([r['path'] for r in report['eligible']], [str(old)])
        self.assertTrue(old.exists())
        report = tool.clean(self.root, execute=True)
        self.assertEqual(len(report['removed']), 1)
        self.assertTrue(recent.exists())
        self.assertEqual((source / 'main.rs').read_text(), 'source')

    def test_exclusions_symlink_escape_and_backup_sentinels_survive(self):
        excluded = self.cache('excluded')
        with tempfile.TemporaryDirectory() as outside:
            sentinel = Path(outside) / 'keep'
            sentinel.write_text('outside')
            (self.root / 'linked').symlink_to(outside, target_is_directory=True)
            backup = self.cache('backup')
            (backup / 'device-before-wanted.bin').write_bytes(b'backup')
            report = tool.clean(self.root, min_age_hours=0, execute=True, excludes=[excluded])
            self.assertFalse(report['removed'])
            self.assertTrue(excluded.exists())
            self.assertTrue(backup.exists())
            self.assertEqual(sentinel.read_text(), 'outside')

    def test_busy_cargo_lock_prevents_deletion(self):
        cache = self.cache('target')
        lock = cache / 'debug' / '.cargo-lock'
        lock.write_bytes(b'')
        with lock.open('rb') as held:
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            report = tool.clean(self.root, min_age_hours=0, execute=True)
            self.assertFalse(report['removed'])
            self.assertTrue(cache.exists())

    def test_markers_alone_do_not_authorize_source_checkout_deletion(self):
        source = self.cache('source')
        (source / 'Cargo.toml').write_text('[package]')
        invalid = self.cache('bad-marker')
        (invalid / '.rustc_info.json').write_text('not metadata')
        report = tool.clean(self.root, min_age_hours=0, execute=True)
        self.assertFalse(report['removed'])
        self.assertTrue(source.exists() and invalid.exists())

    def test_cache_root_can_be_removed_and_still_returns_a_complete_report(self):
        cache = self.cache('direct-cache-root')
        sibling = self.root / 'source-to-keep'
        sibling.write_text('preserved')
        report = tool.clean(cache, min_age_hours=0, execute=True)
        self.assertFalse(cache.exists())
        self.assertEqual([row['path'] for row in report['removed']], [str(cache)])
        self.assertGreater(report['free_before_bytes'], 0)
        self.assertGreater(report['free_after_bytes'], 0)
        self.assertIn('reclaimed_bytes', report)
        self.assertEqual(sibling.read_text(), 'preserved')
        json.dumps(report)


if __name__ == '__main__':
    unittest.main()

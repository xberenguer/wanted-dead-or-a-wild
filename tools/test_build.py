#!/usr/bin/env python3
"""Exercise firmware artifact boundaries without invoking a compiler or device."""
import tempfile
import unittest
from pathlib import Path

import build


class BuildArtifactTests(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.addCleanup(self.scratch.cleanup)
        self.root = Path(self.scratch.name)
        (self.root / 'firmware').mkdir()
        for file in ['Cargo.toml', 'firmware/Cargo.toml']:
            (self.root / file).write_text('[package]\nversion="0.2.8"\n')
        (self.root / 'firmware/partitions.csv').write_text(
            '# app slots\nblackjack,app,ota_0,0x200000,5568K,\n'
            'wanted,app,ota_1,0xef0000,1088K,\n')

    def test_versions_must_agree_and_cannot_escape_artifact_directory(self):
        self.assertEqual(build.package_version(self.root), '0.2.8')
        (self.root / 'firmware/Cargo.toml').write_text('[package]\nversion="0.2.9"\n')
        with self.assertRaisesRegex(ValueError, 'versions differ'):
            build.package_version(self.root)
        for file in ['Cargo.toml', 'firmware/Cargo.toml']:
            (self.root / file).write_text('[package]\nversion="../../outside"\n')
        with self.assertRaisesRegex(ValueError, 'Invalid package version'):
            build.package_version(self.root)

    def test_old_and_larger_slot_have_explicit_distinct_geometry(self):
        self.assertEqual(build.slot_geometry(self.root, 'ota1'), (0xef0000, 0x110000))
        self.assertEqual(build.slot_geometry(self.root, 'ota0'), (0x200000, 0x570000))
        table = self.root / 'firmware/partitions.csv'
        table.write_text(table.read_text().replace('0xef0000', '0xee0000'))
        with self.assertRaisesRegex(ValueError, 'pinned geometry'):
            build.slot_geometry(self.root, 'ota1')

    def test_oversize_and_empty_outputs_leave_previous_image_unchanged(self):
        candidate, destination = self.root / 'candidate.bin', self.root / 'wanted-waveshare-v0.2.8.bin'
        destination.write_bytes(b'previous')
        for payload in [b'', b'x' * 17]:
            candidate.write_bytes(payload)
            with self.assertRaisesRegex(ValueError, 'exceeds selected app slot'):
                build.promote(candidate, destination, 16, replace=True)
            self.assertEqual(destination.read_bytes(), b'previous')

    def test_generic_recovery_image_is_never_replaced_even_with_replace(self):
        candidate, recovery = self.root / 'candidate.bin', self.root / 'wanted-waveshare.bin'
        candidate.write_bytes(b'new')
        recovery.write_bytes(b'recovery')
        with self.assertRaisesRegex(ValueError, 'recovery image is protected'):
            build.promote(candidate, recovery, 16, replace=True)
        self.assertEqual(recovery.read_bytes(), b'recovery')

    def test_differing_versioned_image_requires_explicit_replace(self):
        candidate, destination = self.root / 'candidate.bin', self.root / 'wanted-waveshare-v0.2.8.bin'
        candidate.write_bytes(b'new')
        destination.write_bytes(b'old')
        with self.assertRaisesRegex(ValueError, 'Versioned image differs'):
            build.promote(candidate, destination, 16)
        self.assertEqual(destination.read_bytes(), b'old')
        build.promote(candidate, destination, 16, replace=True)
        self.assertEqual(destination.read_bytes(), b'new')

    def test_output_symlink_cannot_overwrite_another_artifact(self):
        candidate, outside, destination = self.root / 'candidate.bin', self.root / 'old.bin', self.root / 'versioned.bin'
        candidate.write_bytes(b'new')
        outside.write_bytes(b'old')
        destination.symlink_to(outside)
        with self.assertRaisesRegex(ValueError, 'symlink'):
            build.promote(candidate, destination, 16, replace=True)
        self.assertEqual(outside.read_bytes(), b'old')


if __name__ == '__main__':
    unittest.main()

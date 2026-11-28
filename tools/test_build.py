#!/usr/bin/env python3
"""Exercise firmware artifact boundaries without invoking a compiler or device."""
import tempfile
import unittest
from unittest import mock
import hashlib
import json
import os
from pathlib import Path

import build


class BuildArtifactTests(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.addCleanup(self.scratch.cleanup)
        self.root = Path(self.scratch.name)
        (self.root / 'firmware').mkdir()
        for file in ['Cargo.toml', 'firmware/Cargo.toml']:
            (self.root / file).write_text('[package]\nname="wanted-waveshare"\nversion="0.2.8"\n')
        (self.root / 'firmware/.cargo').mkdir()
        (self.root / 'src').mkdir()
        for file in ['Cargo.lock', 'firmware/Cargo.lock', 'firmware/.cargo/config.toml',
                     'firmware/rust-toolchain.toml', 'src/lib.rs']:
            (self.root / file).write_text('fixture input\n')
        (self.root / 'firmware/partitions.csv').write_text(
            '# app slots\nblackjack,app,ota_0,0x200000,5568K,\n'
            'wanted,app,ota_1,0xef0000,1088K,\n')
        self.converter_version = '0.2.8'
        self.mutate_source = False

    def pipeline(self, replace=True, features=()):
        """Mock only external executables; run all actual artifact/metadata gates."""
        target = self.root / 'sdk-target'
        elf = target / 'xtensa-esp32s3-none-elf/release/wanted-waveshare'
        def external(argv, **kwargs):
            if argv[1] == 'build':
                self.assertIn('--locked', argv)
                elf.parent.mkdir(parents=True, exist_ok=True)
                elf.write_bytes(b'test ELF payload; no executable/native claim')
                if self.mutate_source:
                    (self.root / 'src/lib.rs').write_text('changed during compilation\n')
            else:
                self.assertIn('elf2image', argv)
                payload = bytearray(256)
                payload[0], payload[1], payload[12] = 0xe9, 1, 9
                payload[0x20:0x24] = (0xabcd5432).to_bytes(4, 'little')
                version = self.converter_version.encode()
                project = b'wanted-waveshare'
                payload[0x30:0x30 + len(version)] = version
                payload[0x50:0x50 + len(project)] = project
                payload[0xb0:0xd0] = hashlib.sha256(elf.read_bytes()).digest()
                Path(argv[argv.index('-o') + 1]).write_bytes(payload)
        with mock.patch.dict(os.environ, {'CARGO_TARGET_DIR': str(target)}), \
             mock.patch.object(build.subprocess, 'run', side_effect=external), \
             mock.patch.object(build.subprocess, 'check_output', return_value='test compiler\n'):
            return build.build(self.root, slot='ota0', replace=replace, features=features)

    def test_explicit_diagnostic_features_are_validated_and_bound_to_receipt(self):
        manifest = self.root / 'firmware/Cargo.toml'
        manifest.write_text(manifest.read_text() + '\n[features]\ndiagnostics=[]\nrng-self-test=[]\n')
        record = self.pipeline(features=['rng-self-test', 'diagnostics'])
        self.assertEqual(record['requested_features'], ['diagnostics', 'rng-self-test'])
        self.assertEqual(record['build_command'][-2:], ['--features', 'diagnostics,rng-self-test'])
        for features in [['unknown'], ['diagnostics', 'diagnostics'], 'diagnostics']:
            with self.assertRaises(ValueError):
                self.pipeline(features=features)

    def test_normal_build_records_default_primitive_self_test_without_diagnostics(self):
        manifest = self.root / 'firmware/Cargo.toml'
        manifest.write_text(manifest.read_text() + '\n[features]\ndefault=["rng-self-test"]\nrng-self-test=[]\ndiagnostics=[]\n')
        record = self.pipeline()
        self.assertEqual(record['requested_features'], [])
        self.assertEqual(record['declared_default_features'], ['rng-self-test'])
        self.assertNotIn('--no-default-features', record['build_command'])
        self.assertNotIn('--features', record['build_command'])

    def previous_pair(self):
        output = self.root / 'release'
        output.mkdir()
        image = output / 'wanted-waveshare-v0.2.8.bin'
        receipt = output / 'wanted-waveshare-v0.2.8.build.json'
        image.write_bytes(b'previous retained image')
        receipt.write_bytes(b'previous retained metadata')
        return image, receipt

    def test_versions_must_agree_and_cannot_escape_artifact_directory(self):
        self.assertEqual(build.package_version(self.root), '0.2.8')
        (self.root / 'firmware/Cargo.toml').write_text('[package]\nversion="0.2.9"\n')
        with self.assertRaisesRegex(ValueError, 'versions differ'):
            build.package_version(self.root)
        for file in ['Cargo.toml', 'firmware/Cargo.toml']:
            (self.root / file).write_text('[package]\nversion="../../outside"\n')
        with self.assertRaisesRegex(ValueError, 'Invalid package version'):
            build.package_version(self.root)

    def test_receipt_fingerprints_bind_native_crypto_and_its_build_configuration(self):
        native_inputs = ['build.rs', 'native/crypto_bridge.c',
                         'third_party/wanted_crypto/config.h',
                         'third_party/wanted_crypto/library/ctr_drbg.c',
                         'third_party/wanted_crypto/PROVENANCE.json']
        for relative in native_inputs:
            path = self.root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b'original input')
        original = build.fingerprints(self.root)
        for relative in native_inputs:
            self.assertIn(relative, original)
            path = self.root / relative
            path.write_bytes(b'changed input')
            self.assertNotEqual(build.fingerprints(self.root), original)
            path.write_bytes(b'original input')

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

    def test_full_pipeline_success_preserves_generic_and_binds_versioned_pair(self):
        output = self.root / 'release'
        output.mkdir()
        recovery = output / 'wanted-waveshare.bin'
        recovery.write_bytes(b'frozen recovery')
        record = self.pipeline()
        image = output / record['filename']
        receipt = output / 'wanted-waveshare-v0.2.8.build.json'
        self.assertEqual(json.loads(receipt.read_text()), record)
        self.assertEqual(record['app_sha256'], hashlib.sha256(image.read_bytes()).hexdigest())
        self.assertEqual(record['app_slot'], 'ota0')
        self.assertEqual(record['app_offset'], '0x200000')
        self.assertEqual(recovery.read_bytes(), b'frozen recovery')

    def test_full_pipeline_receipt_failure_never_replaces_retained_image(self):
        image, receipt = self.previous_pair()
        original = os.replace
        def fail_metadata(source, target):
            if Path(target).resolve() == receipt.resolve():
                raise OSError('injected metadata rename failure')
            return original(source, target)
        with mock.patch.object(build.os, 'replace', side_effect=fail_metadata):
            with self.assertRaisesRegex(OSError, 'metadata rename failure'):
                self.pipeline()
        self.assertEqual(image.read_bytes(), b'previous retained image')
        self.assertEqual(receipt.read_bytes(), b'previous retained metadata')

    def test_full_pipeline_image_rename_failure_restores_prior_metadata(self):
        image, receipt = self.previous_pair()
        original = os.replace
        def fail_image(source, target):
            if Path(target).resolve() == image.resolve():
                raise OSError('injected image rename failure')
            return original(source, target)
        with mock.patch.object(build.os, 'replace', side_effect=fail_image):
            with self.assertRaisesRegex(OSError, 'image rename failure'):
                self.pipeline()
        self.assertEqual(image.read_bytes(), b'previous retained image')
        self.assertEqual(receipt.read_bytes(), b'previous retained metadata')

    def test_stale_elf_cannot_acquire_the_current_source_version(self):
        image, receipt = self.previous_pair()
        self.converter_version = '0.2.7'
        with self.assertRaisesRegex(ValueError, 'descriptor version/project differs'):
            self.pipeline()
        self.assertEqual(image.read_bytes(), b'previous retained image')
        self.assertEqual(receipt.read_bytes(), b'previous retained metadata')

    def test_source_change_during_compile_preserves_prior_pair(self):
        image, receipt = self.previous_pair()
        self.mutate_source = True
        with self.assertRaisesRegex(ValueError, 'source changed during compilation'):
            self.pipeline()
        self.assertEqual(image.read_bytes(), b'previous retained image')
        self.assertEqual(receipt.read_bytes(), b'previous retained metadata')


if __name__ == '__main__':
    unittest.main()

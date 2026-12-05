#!/usr/bin/env python3
"""Regression checks for historical media and publication admission boundaries."""
import copy
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import check_current_release as checker


class Overlay(checker.Evidence):
    """Mutate test inputs in memory; production evidence is always read-only."""
    def __init__(self, original, files=None, blobs=None):
        super().__init__(original.root)
        self.blobs = original.blobs.copy()
        self.files = files or {}
        self.changed_blobs = blobs or {}

    def read(self, path):
        return self.files[path] if path in self.files else super().read(path)

    def committed(self, commit, path):
        key = commit, path
        return self.changed_blobs[key] if key in self.changed_blobs else super().committed(commit, path)


class ReleaseEvidenceTests(unittest.TestCase):
    def compiled_preview(self):
        current = copy.deepcopy(self.current)
        app = current['firmware']['sha256']
        install_path, native_path = 'test/compiled-install.json', 'test/compiled-native.json'
        install = dict(compiled=True, installed=False, readback_verified=False,
                       status='compiled_only', new_sha256=app)
        native = dict(passed=False, status='not_run', app_sha256=app,
                      reason='Device disconnected; user requested offline progress')
        current['acceptance_profile'] = 'compiled-preview-v1'
        current['installation'].update(installed=False, readback_verified=False, evidence=install_path)
        current['checks']['native'].update(passed=False, status='not_run', evidence=native_path)
        files = {install_path:json.dumps(install).encode(), native_path:json.dumps(native).encode()}
        current['evidence_sha256'].update({p:hashlib.sha256(v).hexdigest() for p,v in files.items()})
        return current, files

    def test_compiled_preview_is_explicitly_uninstalled_and_has_no_native_pass(self):
        current, files = self.compiled_preview()
        result = self.check(Overlay(self.evidence, files), current)
        self.assertFalse(result['matching_native_evidence'])
        self.assertFalse(result['recorded_installation'])
        self.assertEqual(result['recorded_device_version'], self.current['latest_device']['version'])

    def test_compiled_preview_cannot_claim_readback_or_installation(self):
        for key in ['installed','readback_verified']:
            current, files = self.compiled_preview()
            current['installation'][key] = True
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, 'installation claims mismatch'):
                self.check(Overlay(self.evidence, files), current)

    def test_compiled_preview_cannot_relabel_a_failed_native_run_as_not_run(self):
        current, files = self.compiled_preview()
        path = current['checks']['native']['evidence']
        native = json.loads(files[path]); native['status'] = 'failed'
        files[path] = json.dumps(native).encode()
        current['evidence_sha256'][path] = hashlib.sha256(files[path]).hexdigest()
        with self.assertRaisesRegex(ValueError, 'native claims mismatch'):
            self.check(Overlay(self.evidence, files), current)

    def test_compiled_preview_requires_exact_profile_and_matching_app(self):
        for change in ['profile','app','native_pass']:
            current, files = self.compiled_preview()
            if change == 'profile': current['acceptance_profile'] = 'unknown-preview'
            elif change == 'native_pass': current['checks']['native']['passed'] = True
            else:
                path = current['checks']['native']['evidence']
                native = json.loads(files[path]); native['app_sha256'] = '0'*64
                files[path] = json.dumps(native).encode()
                current['evidence_sha256'][path] = hashlib.sha256(files[path]).hexdigest()
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.check(Overlay(self.evidence, files), current)

    @classmethod
    def setUpClass(cls):
        cls.evidence = checker.Evidence(checker.ROOT)
        cls.current = cls.evidence.json('release/current.json')
        cls.result = checker.check_record(cls.evidence, cls.current, False)
        cls.source = cls.current['source']
        cls.fingerprints = cls.evidence.json(cls.source['fingerprints'])['source_files']
        cls.publication_files = {path: cls.evidence.committed(cls.source['commit'], path)
                                 for path in cls.fingerprints}

    def check(self, evidence=None, current=None, match_source=False):
        return checker.check_record(evidence or self.evidence, current or self.current, match_source)

    def test_historical_record_survives_new_working_version_and_code(self):
        changed = Overlay(self.evidence, {
            'Cargo.toml': b'[package]\nversion="999.0.0"\n',
            'src/app.rs': b'new development code',
        })
        result = self.check(changed)
        self.assertEqual(result['version'], self.current['version'])
        self.assertTrue(result['recorded_source_checked'])
        self.assertFalse(result['working_source_checked'])
        self.assertFalse(result['live_device_checked'])

    def test_publication_accepts_exact_recorded_source(self):
        result = self.check(Overlay(self.evidence, self.publication_files), match_source=True)
        self.assertTrue(result['working_source_checked'])

    def test_publication_refuses_different_working_version(self):
        files = dict(self.publication_files)
        files['Cargo.toml'] = b'[package]\nversion="999.0.0"\n'
        with self.assertRaisesRegex(ValueError, 'Publication version mismatch'):
            self.check(Overlay(self.evidence, files), match_source=True)

    def test_publication_refuses_code_drift_with_matching_version(self):
        files = dict(self.publication_files)
        files['src/app.rs'] += b'\n// unrecorded change\n'
        with self.assertRaisesRegex(ValueError, 'drift: src/app.rs'):
            self.check(Overlay(self.evidence, files), match_source=True)

    def test_recorded_source_cannot_be_replaced_by_current_files(self):
        changed = Overlay(self.evidence, self.publication_files,
                          {(self.source['commit'], 'src/app.rs'): b'wrong archived source'})
        with self.assertRaisesRegex(ValueError, 'Committed source drift: src/app.rs'):
            self.check(changed)

    def test_source_record_must_name_the_published_image(self):
        path = self.source['fingerprints']
        record = self.evidence.json(path)
        record['app_sha256'] = '0' * 64
        with self.assertRaisesRegex(ValueError, 'Recorded build mismatch'):
            self.check(Overlay(self.evidence, {path: json.dumps(record).encode()}))

    def test_missing_source_snapshot_never_falls_back_to_working_tree(self):
        current = copy.deepcopy(self.current)
        current['source']['commit'] = '0' * 40
        with self.assertRaisesRegex(ValueError, 'Missing committed source'):
            self.check(Overlay(self.evidence, self.publication_files), current)

    def test_recorder_can_evolve_without_relabelling_old_gifs(self):
        result = self.check(Overlay(self.evidence, {
            'docs/media/recorder/src/main.rs': b'new recorder implementation',
        }))
        self.assertEqual(result['host_animations'], self.result['host_animations'])

    def test_archived_recorder_drift_is_rejected(self):
        commit = self.current['showcase_media']['recorder_snapshot_commit']
        changed = Overlay(self.evidence, blobs={
            (commit, 'docs/media/recorder/src/main.rs'): b'wrong archived recorder',
        })
        with self.assertRaisesRegex(ValueError, 'Committed source drift: docs/media/recorder/src/main.rs'):
            self.check(changed)

    def test_recorded_device_cannot_borrow_another_app_identity(self):
        actual = self.current['latest_device']['firmware_sha256']
        # At a publication checkpoint the published and device images may be
        # identical. Always supply a genuinely different negative identity.
        candidates = {self.current['firmware']['sha256'], '0' * 64} - {actual}
        self.assertTrue(candidates)
        for identity in candidates:
            current = copy.deepcopy(self.current)
            current['latest_device']['firmware_sha256'] = identity
            with self.subTest(identity=identity), self.assertRaisesRegex(ValueError, 'Device pointer mismatch'):
                self.check(current=current)

    def test_failed_native_smoke_is_rejected_even_with_updated_file_digest(self):
        pointer = self.current['latest_device']['evidence']
        record = self.evidence.json(pointer)
        path = record['checks']['native_evidence']
        native = self.evidence.json(path)
        native['passed'] = False
        payload = json.dumps(native).encode()
        record['evidence_sha256'][path] = hashlib.sha256(payload).hexdigest()
        changed = Overlay(self.evidence, {path: payload, pointer: json.dumps(record).encode()})
        # Check the device boundary directly, even when the published release
        # legitimately refers to that same native report and rejects it first.
        with self.assertRaisesRegex(ValueError, 'Device native evidence mismatch'):
            checker.check_development(changed, self.current['latest_device'])
        with self.assertRaisesRegex(ValueError, '(Device native|Native) evidence mismatch'):
            self.check(changed)

    def test_asset_corruption_is_rejected(self):
        path = next(iter(self.current['required_assets']))
        with self.assertRaisesRegex(ValueError, 'Asset drift:'):
            self.check(Overlay(self.evidence, {path: b'wrong original asset bytes'}))

    def test_contiguous_clocked_frames_cannot_hide_a_missing_frame(self):
        path = 'docs/media/animations.json'
        manifest = self.evidence.json(path)
        animation = manifest['animations'][0]
        trace_path = 'docs/media/' + animation['trace_file']
        records = [json.loads(line) for line in self.evidence.read(trace_path).decode().splitlines()]
        captured = [row for row in records if row.get('type') == 'frame' and row.get('captured')]
        captured[1]['frame'] = captured[0]['frame']
        captured[1]['now_ms'] = captured[0]['now_ms']
        trace = ('\n'.join(json.dumps(row) for row in records) + '\n').encode()
        animation['trace_sha256'] = hashlib.sha256(trace).hexdigest()
        payload = json.dumps(manifest).encode()
        current = copy.deepcopy(self.current)
        current['evidence_sha256'][path] = hashlib.sha256(payload).hexdigest()
        with self.assertRaisesRegex(ValueError, 'Recording frames are not continuous'):
            self.check(Overlay(self.evidence, {path: payload, trace_path: trace}), current)

    def test_paths_and_commit_names_are_not_commands_or_external_reads(self):
        for path in ['/etc/passwd', '../outside', 'src/../Cargo.toml', 'Cargo.toml\n']:
            with self.subTest(path=path), self.assertRaises(ValueError):
                self.evidence.read(path)
        with self.assertRaisesRegex(ValueError, 'full Git commit'):
            self.evidence.committed('HEAD', 'Cargo.toml')
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / 'root'
            root.mkdir()
            outside = Path(directory) / 'outside'
            outside.write_text('not evidence')
            (root / 'linked').symlink_to(outside)
            with self.assertRaisesRegex(ValueError, 'escapes repository'):
                checker.Evidence(root).read('linked')


if __name__ == '__main__':
    unittest.main()

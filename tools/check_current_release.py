#!/usr/bin/env python3
"""Check that the current release points to matching, recorded build evidence."""
import argparse
import hashlib
import json
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--match-source', action='store_true', help='Also check the build source fingerprints before publication.')
args = parser.parse_args()
current = json.loads((ROOT / 'release/current.json').read_text())
version = current['version']
assert all(tomllib.loads((ROOT / p).read_text())['package']['version'] == version for p in ['Cargo.toml', 'firmware/Cargo.toml']), 'Version mismatch'
firmware = current['firmware']
assert firmware['filename'] == f'wanted-waveshare-v{version}.bin', 'Use the named current image, never the generic rollback'
assert re.fullmatch(r'[0-9a-f]{64}', firmware['sha256'])
assert 0 < firmware['bytes'] <= firmware['app_limit_bytes']
install = json.loads((ROOT / current['installation']['evidence']).read_text())
assert install['installed'] and install['readback_verified'] and install['new_sha256'] == firmware['sha256'], 'Installed image mismatch'
native = json.loads((ROOT / current['checks']['native']['evidence']).read_text())
assert native['passed'] and native['app_sha256'] == firmware['sha256'], 'Native evidence mismatch'
assert current['checks']['host']['passed'] and current['checks']['standalone']['passed']
host = json.loads((ROOT / current['checks']['host']['evidence']).read_text())
host_result = host.get('full_host', host)
host_count = host_result.get('tests', host_result.get('full_host_tests_passed'))
assert host_count == current['checks']['host']['tests'] and host_result['failed'] == 0, 'Host evidence mismatch'
standalone = json.loads((ROOT / current['checks']['standalone']['evidence']).read_text())
assert standalone['passed'] and standalone['standalone_tests'] == current['checks']['standalone']['tests'], 'Standalone evidence mismatch'
for path, expected in current['required_assets'].items():
    payload = (ROOT / path).read_bytes()
    assert len(payload) == expected['bytes'] and hashlib.sha256(payload).hexdigest() == expected['sha256'], f'Asset drift: {path}'
for path, expected in current['evidence_sha256'].items():
    assert hashlib.sha256((ROOT / path).read_bytes()).hexdigest() == expected, f'Evidence drift: {path}'
gallery = json.loads((ROOT / 'docs/media/manifest.json').read_text())
for capture in gallery['captures']:
    path = ROOT / 'docs/media' / capture['file']
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture['png_sha256'], f'Capture drift: {path.name}'
image = ROOT / 'release' / firmware['filename']
if image.exists():
    payload = image.read_bytes()
    assert len(payload) == firmware['bytes'] and hashlib.sha256(payload).hexdigest() == firmware['sha256'], 'Local firmware mismatch'
if args.match_source:
    record = json.loads((ROOT / current['source']['fingerprints']).read_text())
    for path, expected in record['source_files'].items():
        assert hashlib.sha256((ROOT / path).read_bytes()).hexdigest() == expected, f'Build source drift: {path}'
print(json.dumps({'version': version, 'firmware_sha256': firmware['sha256'], 'matching_native_evidence': True, 'capture_count': len(gallery['captures']), 'local_firmware_checked': image.exists(), 'source_checked': args.match_source}))

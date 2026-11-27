#!/usr/bin/env python3
"""Check that the current release points to matching, recorded build evidence."""
import argparse
import hashlib
import json
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def gif_info(data):
    """Read logical dimensions, image count and encoded playback duration."""
    assert data[:6] in (b'GIF87a', b'GIF89a'), 'Invalid GIF header'
    width = int.from_bytes(data[6:8], 'little')
    height = int.from_bytes(data[8:10], 'little')
    at = 13
    if data[10] & 128:
        at += 3 * (1 << ((data[10] & 7) + 1))
    frames = duration = delay = 0
    def skip_blocks(offset):
        while True:
            size = data[offset]
            offset += 1
            if not size:
                return offset
            offset += size
            assert offset <= len(data), 'Truncated GIF block'
    while at < len(data):
        marker = data[at]
        at += 1
        if marker == 0x3b:
            return width, height, frames, duration
        if marker == 0x21:
            label = data[at]
            at += 1
            if label == 0xf9:
                assert data[at] == 4
                delay = int.from_bytes(data[at + 2:at + 4], 'little') * 10
            at = skip_blocks(at)
        elif marker == 0x2c:
            packed = data[at + 8]
            at += 9
            if packed & 128:
                at += 3 * (1 << ((packed & 7) + 1))
            at = skip_blocks(at + 1)
            frames += 1
            duration += delay
            delay = 0
        else:
            raise AssertionError('Unexpected GIF block')
    raise AssertionError('Missing GIF trailer')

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
animations_path = ROOT / 'docs/media/animations.json'
animations = json.loads(animations_path.read_text())['animations'] if animations_path.exists() else []
for animation in animations:
    path = ROOT / 'docs/media' / animation['file']
    payload = path.read_bytes()
    assert len(payload) == animation['bytes'] <= 10 * 1024 * 1024
    assert hashlib.sha256(payload).hexdigest() == animation['sha256'], f'Animation drift: {path.name}'
    width, height, frames, duration = gif_info(payload)
    assert [width, height] == animation['dimensions'] and frames == animation['encoded_frames'] > 1
    assert duration == animation['gif_duration_ms'] == animation['source_duration_ms']
    assert animation['native_build_sha256'] == firmware['sha256']
    assert animation['production_source_commit'] == current['source']['commit']
    fingerprints = ROOT / animation['production_fingerprints_file']
    assert hashlib.sha256(fingerprints.read_bytes()).hexdigest() == animation['production_fingerprints_sha256']
    for path_name, expected in {**animation['source_files_sha256'], **animation['recorder_files_sha256']}.items():
        assert hashlib.sha256((ROOT / path_name).read_bytes()).hexdigest() == expected, f'Recording source drift: {path_name}'
    trace = ROOT / 'docs/media' / animation['trace_file']
    assert hashlib.sha256(trace.read_bytes()).hexdigest() == animation['trace_sha256']
    records = [json.loads(line) for line in trace.read_text().splitlines()]
    captured = [row for row in records if row.get('type') == 'frame' and row.get('captured')]
    assert len(captured) == animation['input_frames']
    assert captured[0]['now_ms'] == animation['source_start_ms']
    assert all(row['now_ms'] == row['frame'] * 1000 // animation['source_fps'] for row in captured)
    assert records[-1]['type'] == 'complete' and records[-1]['cue_overflows'] == records[-1]['vs_errors'] == 0
image = ROOT / 'release' / firmware['filename']
if image.exists():
    payload = image.read_bytes()
    assert len(payload) == firmware['bytes'] and hashlib.sha256(payload).hexdigest() == firmware['sha256'], 'Local firmware mismatch'
if args.match_source:
    record = json.loads((ROOT / current['source']['fingerprints']).read_text())
    for path, expected in record['source_files'].items():
        assert hashlib.sha256((ROOT / path).read_bytes()).hexdigest() == expected, f'Build source drift: {path}'
print(json.dumps({'version': version, 'firmware_sha256': firmware['sha256'], 'matching_native_evidence': True, 'capture_count': len(gallery['captures']), 'host_animations': len(animations), 'local_firmware_checked': image.exists(), 'source_checked': args.match_source}))

#!/usr/bin/env python3
"""Check that the current release points to matching, recorded build evidence."""
import argparse
import hashlib
import json
import re
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def gif_info(data):
    """Read logical dimensions, image count and encoded playback duration."""
    require(data[:6] in (b'GIF87a', b'GIF89a'), 'Invalid GIF header')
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
            require(offset <= len(data), 'Truncated GIF block')
    while at < len(data):
        marker = data[at]
        at += 1
        if marker == 0x3b:
            return width, height, frames, duration
        if marker == 0x21:
            label = data[at]
            at += 1
            if label == 0xf9:
                require(data[at] == 4, 'Invalid GIF control block')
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
            raise ValueError('Unexpected GIF block')
    raise ValueError('Missing GIF trailer')

def require(condition, message):
    if not condition:
        raise ValueError(message)


class Evidence:
    """Read retained evidence and exact Git blobs, never substitute today's source."""
    def __init__(self, root):
        self.root = Path(root).resolve()
        self.blobs = {}

    @staticmethod
    def relative(path):
        value = Path(path)
        require(not value.is_absolute() and '..' not in value.parts
                and value.as_posix() == path and '\n' not in path
                and '\r' not in path and '\0' not in path,
                f'Invalid repository path: {path!r}')
        return value

    def read(self, path):
        target = (self.root / self.relative(path)).resolve()
        require(target.is_relative_to(self.root), f'Path escapes repository: {path}')
        return target.read_bytes()

    def json(self, path):
        return json.loads(self.read(path))

    def committed(self, commit, path):
        require(re.fullmatch(r'[0-9a-f]{40}', commit) is not None,
                'Source snapshot requires a full Git commit')
        self.relative(path)
        key = commit, path
        if key not in self.blobs:
            result = subprocess.run(['git', '-C', str(self.root), 'show', f'{commit}:{path}'],
                                    capture_output=True, check=False)
            require(result.returncode == 0,
                    f'Missing committed source: {commit}:{path}; fetch full Git history')
            self.blobs[key] = result.stdout
        return self.blobs[key]

    def hashes(self, files, commit=None):
        require(bool(files), 'Empty source/evidence fingerprint set')
        for path, expected in files.items():
            payload = self.committed(commit, path) if commit else self.read(path)
            require(hashlib.sha256(payload).hexdigest() == expected,
                    f'{"Committed source" if commit else "Evidence"} drift: {path}')


def check_development(evidence, pointer):
    """Check recorded installation facts; this does not contact a live device."""
    record = evidence.json(pointer['evidence'])
    firmware = record['firmware']
    require(record['version'] == pointer['version']
            and firmware['sha256'] == pointer['firmware_sha256'], 'Device pointer mismatch')
    evidence.hashes(record['evidence_sha256'])
    source = record['source']
    build = evidence.json(source['fingerprints'])
    require(source['commit'] == record['source_equivalent_commit'], 'Device source mismatch')
    evidence.hashes(build['source_files'], source['commit'])
    require(build['app_sha256'] == firmware['sha256'] and build['bytes'] == firmware['bytes'],
            'Device build mismatch')
    for path in ['Cargo.toml', 'firmware/Cargo.toml']:
        require(tomllib.loads(evidence.committed(source['commit'], path).decode())['package']['version']
                == record['version'], 'Device source version mismatch')
    require(firmware['filename'] == f'wanted-waveshare-v{record["version"]}.bin'
            and 0 < firmware['bytes'] <= firmware['app_limit_bytes'], 'Invalid device image')
    install = evidence.json(record['installation']['evidence'])
    for key in ['installed', 'readback_verified']:
        require(pointer[key] is True and record['installation'][key] is True
                and install[key] is True, f'Device installation missing {key}')
    require(install['new_sha256'] == firmware['sha256'], 'Device installed image mismatch')
    checks = record['checks']
    host = evidence.json(checks['host_evidence'])
    standalone = evidence.json(checks['standalone_evidence'])
    native = evidence.json(checks['native_evidence'])
    require(host['tests'] == checks['host_tests'] and host['failed'] == 0,
            'Device host evidence mismatch')
    require(standalone['passed'] is True
            and standalone['standalone_tests'] == checks['standalone_tests'],
            'Device standalone evidence mismatch')
    require(native['passed'] is True and checks['native_smoke_passed'] is True
            and native['app_sha256'] == firmware['sha256'], 'Device native evidence mismatch')
    image = evidence.root / 'release' / firmware['filename']
    if image.exists():
        payload = image.read_bytes()
        require(len(payload) == firmware['bytes']
                and hashlib.sha256(payload).hexdigest() == firmware['sha256'],
                'Local device firmware mismatch')
    return record['version']


def check_release(root=ROOT, match_source=False):
    evidence = Evidence(root)
    current = evidence.json('release/current.json')
    return check_record(evidence, current, match_source)


def check_record(evidence, current, match_source):
    # A published record remains tied to its actual commit during later development.
    version = current['version']
    source = current['source']
    record = evidence.json(source['fingerprints'])
    require(record['app_sha256'] == current['firmware']['sha256']
            and record['bytes'] == current['firmware']['bytes'], 'Recorded build mismatch')
    evidence.hashes(record['source_files'], source['commit'])
    for path in ['Cargo.toml', 'firmware/Cargo.toml']:
        require(tomllib.loads(evidence.committed(source['commit'], path).decode())['package']['version']
                == version, 'Recorded source version mismatch')
    if match_source:
        for path in ['Cargo.toml', 'firmware/Cargo.toml']:
            require(tomllib.loads(evidence.read(path).decode())['package']['version'] == version,
                    'Publication version mismatch')
        evidence.hashes(record['source_files'])
    return check_media_and_build(evidence, current, match_source)


def check_acceptance(evidence, current):
    """Validate the declared level; a compiled preview never becomes a device pass."""
    app = current['firmware']['sha256']
    install = evidence.json(current['installation']['evidence'])
    native = evidence.json(current['checks']['native']['evidence'])
    profile = current.get('acceptance_profile', 'installed-preview-v1')
    if profile == 'compiled-preview-v1':
        require(current['channel'] == 'development preview'
                and current['installation']['installed'] is False
                and current['installation']['readback_verified'] is False
                and install.get('compiled') is True
                and install.get('installed') is False
                and install.get('readback_verified') is False
                and install.get('status') == 'compiled_only'
                and install.get('new_sha256') == app,
                'Compiled preview installation claims mismatch')
        require(current['checks']['native']['passed'] is False
                and current['checks']['native'].get('status') == 'not_run'
                and native.get('passed') is False
                and native.get('status') == 'not_run'
                and bool(native.get('reason'))
                and native.get('app_sha256') == app,
                'Compiled preview native claims mismatch')
        return False
    require(profile == 'installed-preview-v1', 'Unknown acceptance profile')
    require(current['installation']['installed'] is True
            and current['installation']['readback_verified'] is True
            and install['installed'] is True and install['readback_verified'] is True
            and install['new_sha256'] == app, 'Installed image mismatch')
    require(current['checks']['native']['passed'] is True
            and native['passed'] is True and native['app_sha256'] == app,
            'Native evidence mismatch')
    return True


def check_media_and_build(evidence, current, match_source):
    version = current['version']
    firmware = current['firmware']
    require(firmware['filename'] == f'wanted-waveshare-v{version}.bin',
            'Use the named current image, never the generic rollback')
    require(re.fullmatch(r'[0-9a-f]{64}', firmware['sha256']) is not None,
            'Invalid firmware hash')
    require(0 < firmware['bytes'] <= firmware['app_limit_bytes'], 'Invalid app size')
    native_passed = check_acceptance(evidence, current)
    require(current['checks']['host']['passed'] and current['checks']['standalone']['passed'],
            'Missing host checks')
    host = evidence.json(current['checks']['host']['evidence'])
    host_result = host.get('full_host', host)
    host_count = host_result.get('tests', host_result.get('full_host_tests_passed'))
    require(host_count == current['checks']['host']['tests'] and host_result['failed'] == 0,
            'Host evidence mismatch')
    standalone = evidence.json(current['checks']['standalone']['evidence'])
    require(standalone['passed']
            and standalone['standalone_tests'] == current['checks']['standalone']['tests'],
            'Standalone evidence mismatch')
    for path, expected in current['required_assets'].items():
        payload = evidence.read(path)
        require(len(payload) == expected['bytes']
                and hashlib.sha256(payload).hexdigest() == expected['sha256'], f'Asset drift: {path}')
    evidence.hashes(current['evidence_sha256'])
    gallery = evidence.json('docs/media/manifest.json')
    require(len(gallery['captures']) == current['showcase_media']['native_captures'],
            'Capture manifest count mismatch')
    for capture in gallery['captures']:
        payload = evidence.read('docs/media/' + capture['file'])
        require(hashlib.sha256(payload).hexdigest() == capture['png_sha256'],
                f'Capture drift: {capture["file"]}')
    animations_path = evidence.root / 'docs/media/animations.json'
    animations = evidence.json('docs/media/animations.json')['animations'] if animations_path.exists() else []
    require(len(animations) == current['showcase_media']['host_animations'],
            'Animation manifest count mismatch')
    for animation in animations:
        payload = evidence.read('docs/media/' + animation['file'])
        require(len(payload) == animation['bytes'] <= 10 * 1024 * 1024,
                f'Animation size mismatch: {animation["file"]}')
        require(hashlib.sha256(payload).hexdigest() == animation['sha256'],
                f'Animation drift: {animation["file"]}')
        width, height, frames, duration = gif_info(payload)
        require([width, height] == animation['dimensions']
                and frames == animation['encoded_frames'] > 1, 'Animation frames mismatch')
        require(duration == animation['gif_duration_ms'] == animation['source_duration_ms'],
                'Animation playback duration mismatch')
        require(animation['native_build_sha256'] == firmware['sha256']
                and animation['production_source_commit'] == current['source']['commit'],
                'Animation production build mismatch')
        fingerprints = evidence.read(animation['production_fingerprints_file'])
        require(hashlib.sha256(fingerprints).hexdigest() == animation['production_fingerprints_sha256'],
                'Animation production fingerprints drift')
        evidence.hashes(animation['source_files_sha256'], animation['production_source_commit'])
        # source_commit is the recording base, not a claim that the exported recorder
        # files were already committed there. Pin their later exact archival snapshot.
        recorder_commit = animation.get('recorder_snapshot_commit',
                                       current['showcase_media'].get('recorder_snapshot_commit'))
        require(recorder_commit is not None, 'Missing recorder source snapshot')
        evidence.hashes(animation['recorder_files_sha256'], recorder_commit)
        encoder_log = evidence.read('docs/media/' + animation['encoder_log_file'])
        require(hashlib.sha256(encoder_log).hexdigest() == animation['encoder_log_sha256'],
                'Recording encoder log drift')
        trace = evidence.read('docs/media/' + animation['trace_file'])
        require(hashlib.sha256(trace).hexdigest() == animation['trace_sha256'], 'Recording trace drift')
        records = [json.loads(line) for line in trace.decode().splitlines()]
        captured = [row for row in records if row.get('type') == 'frame' and row.get('captured')]
        require(len(captured) == animation['input_frames'] and captured
                and captured[0]['now_ms'] == animation['source_start_ms'], 'Recording window mismatch')
        require(all(row['now_ms'] == row['frame'] * 1000 // animation['source_fps'] for row in captured),
                'Recording clock mismatch')
        require(all(row['frame'] == captured[0]['frame'] + index for index, row in enumerate(captured)),
                'Recording frames are not continuous')
        require(records[-1]['type'] == 'complete'
                and records[-1]['cue_overflows'] == records[-1]['vs_errors'] == 0,
                'Recording completion mismatch')
    image = evidence.root / 'release' / firmware['filename']
    if image.exists():
        payload = image.read_bytes()
        require(len(payload) == firmware['bytes']
                and hashlib.sha256(payload).hexdigest() == firmware['sha256'], 'Local firmware mismatch')
    device_version = check_development(evidence, current['latest_device']) if 'latest_device' in current else None
    return {'version': version, 'firmware_sha256': firmware['sha256'],
            'matching_native_evidence': native_passed,
            'acceptance_profile': current.get('acceptance_profile', 'installed-preview-v1'),
            'recorded_installation': current['installation']['installed'],
            'capture_count': len(gallery['captures']),
            'host_animations': len(animations), 'local_firmware_checked': image.exists(),
            'recorded_source_checked': True, 'working_source_checked': match_source,
            'recorded_device_version': device_version, 'live_device_checked': False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--match-source', action='store_true',
                        help='Require the working source to match the published build before publication.')
    args = parser.parse_args()
    print(json.dumps(check_release(match_source=args.match_source)))


if __name__ == '__main__':
    main()

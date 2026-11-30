#!/usr/bin/env python3
"""Package an existing Wanted development release without modifying it or opening USB."""

import argparse
import csv
import hashlib
import json
import re
import struct
import subprocess
import tempfile
import zlib
from pathlib import Path

from check_current_release import Evidence, require

ROOT = Path(__file__).resolve().parents[1]
PROJECT = 'wanted-dead-or-a-wild'
REPOSITORY = f'xberenguer/{PROJECT}'
DEVICE = 'waveshare175c'
FLASH_BYTES = 0x2000000
SECTOR = 0x1000
TABLE_ADDRESS = 0x8000
TABLE_PAYLOAD_BYTES = 0xc00
ASSET_FILES = {
    'assets/wanted-assets.bin': ('wanted-assets.bin', 'wantedassets'),
    'assets/feature-intro/duel.bin': ('wanted-duel-intro.bin', 'wantedassets'),
    'assets/vs/header.bin': ('wanted-vs-header.bin', 'wantedvs'),
    'assets/vs/body.bin': ('wanted-vs-body.bin', 'wantedvs'),
    'assets/vs/metadata.bin': ('wanted-vs-metadata.bin', 'wantedvs'),
    'assets/vs/glyphs.bin': ('wanted-vs-glyphs.bin', 'wantedvs'),
    'assets/winfx/header.bin': ('wanted-winfx-header.bin', 'wantedvs'),
    'assets/winfx/sticky.bin': ('wanted-winfx-sticky.bin', 'wantedvs'),
    'assets/winfx/winline.bin': ('wanted-winfx-winline.bin', 'wantedvs'),
    'assets/countup/fonts.bin': ('wanted-countup-fonts.bin', 'wantedvs'),
    'assets/feature-buy/art.bin': ('wanted-feature-buy-art.bin', 'wantedvs'),
}
PARTITION_TYPES = {'app': 0, 'data': 1}
APP_SUBTYPES = {'factory': 0, 'ota_0': 0x10, 'ota_1': 0x11}
DATA_SUBTYPES = {'ota': 0, 'phy': 1, 'nvs': 2, 'spiffs': 0x82}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def partition_size(value):
    if value.endswith('K'):
        return int(value[:-1], 0) * 1024
    if value.endswith('M'):
        return int(value[:-1], 0) * 1024 * 1024
    return int(value, 0)


def partitions_from_csv(raw):
    lines = (line for line in raw.decode('ascii').splitlines()
             if line.strip() and not line.lstrip().startswith('#'))
    partitions = []
    names = set()
    previous_end = TABLE_ADDRESS + SECTOR
    types = set()
    for label, kind, subtype, address, size, flags in csv.reader(lines, skipinitialspace=True):
        require(not flags.strip(), f'Unsupported flags in {label}')
        require(re.fullmatch(r'[a-z][a-z0-9_]{0,15}', label) and label not in names,
                f'Invalid or repeated partition label: {label}')
        names.add(label)
        kind_id = PARTITION_TYPES[kind]
        if kind == 'app':
            subtype_id = APP_SUBTYPES[subtype]
            alignment = 0x10000
        else:
            subtype_id = DATA_SUBTYPES[subtype] if subtype in DATA_SUBTYPES else int(subtype, 0)
            alignment = SECTOR
        require(0 <= subtype_id <= 255, f'Invalid partition subtype: {label}')
        duplicate_allowed = kind == 'data' and subtype_id == DATA_SUBTYPES['nvs']
        require(duplicate_allowed or (kind_id, subtype_id) not in types,
                f'Repeated partition type: {label}')
        types.add((kind_id, subtype_id))
        offset = int(address, 0)
        length = partition_size(size)
        require(offset % alignment == 0 and length > 0 and length % SECTOR == 0
                and previous_end <= offset and offset + length <= FLASH_BYTES,
                f'Invalid or overlapping partition: {label}')
        previous_end = offset + length
        partitions.append(dict(type=kind_id, subtype=subtype_id, offset=offset, size=length,
                               label=label, flags=0))
    return partitions


def partition_sector(partitions):
    entries = b''.join(struct.pack(
        '<HBBII16sI', 0x50aa, row['type'], row['subtype'], row['offset'], row['size'],
        row['label'].encode('ascii'), row['flags']
    ) for row in partitions)
    table = entries + b'\xeb\xeb' + b'\xff' * 14 + hashlib.md5(entries).digest()
    require(len(table) + 32 <= TABLE_PAYLOAD_BYTES, 'Partition table has no room for a terminator')
    return table.ljust(SECTOR, b'\xff')


def ota0_selector():
    # ESP-IDF selects (ota_seq - 1) % ota slots. State 2 is ESP_OTA_IMG_VALID.
    # ROM CRC32-LE starts with UINT32_MAX and covers only ota_seq.
    sequence = struct.pack('<I', 1)
    entry = sequence + b'\xff' * 20 + struct.pack('<II', 2, zlib.crc32(sequence, 0xffffffff))
    return entry.ljust(2 * SECTOR, b'\xff')


def verify_record(evidence, tag_commit):
    current_path = 'release/current.json'
    current_raw = evidence.committed(tag_commit, current_path)
    current = json.loads(current_raw)
    version = current['version']
    require(current['schema'] == 1 and re.fullmatch(r'\d+\.\d+\.\d+', version)
            and current['tag'] == f'v{version}'
            and current['repository'] == f'https://github.com/{REPOSITORY}'
            and current['channel'] == 'development preview', 'Unexpected release record')
    require(current['device']['target'] == 'Waveshare ESP32-S3-Touch-AMOLED-1.75C'
            and current['device']['flash_bytes'] == FLASH_BYTES, 'Unexpected release target')

    source = current['source']
    fingerprint_path = source['fingerprints']
    build_raw = evidence.committed(tag_commit, fingerprint_path)
    require(sha(build_raw) == current['evidence_sha256'][fingerprint_path],
            'Tagged build receipt differs from release evidence')
    build = json.loads(build_raw)
    app = current['firmware']
    require(build['version'] == version and app['filename'] == f'wanted-waveshare-v{version}.bin'
            and all(build[key] == app[key] for key in ('filename', 'bytes', 'app_slot', 'app_offset'))
            and build['app_sha256'] == app['sha256']
            and build['maximum_app_bytes'] == app['app_limit_bytes'], 'Release and build receipts differ')
    evidence.hashes(build['source_files'], source['commit'])
    binding = dict(commit=source['commit'], fingerprints=fingerprint_path,
                   fingerprintsSha256=sha(build_raw), current=current_path, currentSha256=sha(current_raw))
    return current, binding, build


def stage_release(evidence, tag_commit, app_path):
    current, source, build = verify_record(evidence, tag_commit)
    version = current['version']
    csv_path = 'firmware/partitions.csv'
    csv_bytes = evidence.committed(source['commit'], csv_path)
    require(sha(csv_bytes) == build['source_files'][csv_path], 'Partition CSV changed after compilation')
    partitions = partitions_from_csv(csv_bytes)
    ranges = {row['label']: row for row in partitions}
    table = partition_sector(partitions)
    require(sha(table[:TABLE_PAYLOAD_BYTES]) == current['device']['partition_table_sha256'],
            'CSV-generated table differs from verified release layout')
    selector = ota0_selector()
    require(ranges['otadata'] == dict(type=1, subtype=0, offset=0x10d000, size=len(selector),
                                      label='otadata', flags=0), 'OTA selector partition differs')

    app = current['firmware']
    name = app['filename']
    app_bytes = app_path.read_bytes() if app_path else evidence.read(f'release/{name}')
    require(len(app_bytes) == app['bytes'] and sha(app_bytes) == app['sha256'],
            'Application does not match the release receipt')
    require(app_bytes[0] == 0xe9 and struct.unpack_from('<H', app_bytes, 12)[0] == 9
            and app_bytes[3] >> 4 == 5 and app_bytes[32:36] == b'2T\xcd\xab'
            and app_bytes[48:80].split(b'\0', 1)[0].decode('ascii') == version,
            'Application descriptor is not the exact 32 MB ESP32-S3 release')
    ota0 = next(row for row in partitions if row['type'] == 0 and row['subtype'] == 0x10)
    require(app['app_slot'] == 'ota0' and int(app['app_offset'], 0) == ota0['offset'] == 0x200000
            and app['app_limit_bytes'] == ota0['size'], 'Application target is not the expected OTA0')
    payloads = {
        'wanted-partitions.bin': (table, TABLE_ADDRESS, 'partitions'),
        'wanted-ota0.bin': (selector, ranges['otadata']['offset'], 'ota'),
        name: (app_bytes, ota0['offset'], 'application'),
    }

    assets = current['required_assets']
    require(set(assets) == set(ASSET_FILES), 'Release does not list all 11 required assets')

    def check_region(data, address, row):
        tail = address + (-len(data) % SECTOR) + len(data)
        require(address % SECTOR == 0 and row['offset'] <= address
                and address < tail <= row['offset'] + row['size'],
                f'Write exceeds partition {row["label"]}')

    check_region(app_bytes, ota0['offset'], ota0)
    for path, (asset_name, partition) in ASSET_FILES.items():
        info = assets[path]
        data = evidence.committed(source['commit'], path)
        require(len(data) == info['bytes'] and sha(data) == info['sha256'],
                f'Bundled asset differs from the build: {path}')
        address = int(info['offset'], 0)
        check_region(data, address, ranges[partition])
        payloads[asset_name] = data, address, 'assets'

    files, parts = [], []
    previous_end = 0
    for filename, (data, address, kind) in sorted(payloads.items(), key=lambda pair: pair[1][1]):
        require(address >= previous_end, f'Overlapping write: {filename}')
        previous_end = address + len(data) + (-len(data) % SECTOR)
        files.append(dict(id=filename, url=filename, bytes=len(data), sha256=sha(data)))
        parts.append(dict(file=filename, sourceOffset=0, length=len(data), address=address, kind=kind))
    require(len(files) == 14, 'Incomplete install')
    release = dict(device=DEVICE, version=version, contract='wanted-waveshare175c-v1',
                   wantedLayout=1, files=files, parts=parts, partitions=partitions)
    manifest = dict(schemaVersion=1, project=PROJECT, repository=REPOSITORY,
                    tag=current['tag'], commit=tag_commit, source=source, releases=[release])
    result = {name: data for name, (data, _, _) in payloads.items()}
    result['flasher-release.json'] = (json.dumps(manifest, indent=2) + '\n').encode()
    for path in (source['current'], source['fingerprints']):
        result[Path(path).name] = evidence.committed(tag_commit, path)
    result['FLASHER-SHA256SUMS'] = ''.join(f'{sha(data)}  {name}\n' for name, data in sorted(result.items())).encode()
    return version, result


def write_package(output, files):
    # Never overwrite an existing bundle. Byte-identical repeat packaging is a no-op.
    if output.exists():
        require(output.is_dir() and set(path.name for path in output.iterdir()) == files.keys()
                and all(path.is_file() and not path.is_symlink()
                        and files[path.name] == path.read_bytes() for path in output.iterdir()),
                f'Existing package differs at {output}')
        return
    with tempfile.TemporaryDirectory(prefix='.wanted-flasher-', dir=output.parent) as scratch:
        staged = Path(scratch) / output.name
        staged.mkdir()
        for name, data in files.items():
            (staged / name).write_bytes(data)
        staged.rename(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--tag-commit', required=True, help='Full verified commit of the existing release tag')
    parser.add_argument('--app', type=Path, help='Downloaded application binary, otherwise use release/<app>')
    parser.add_argument('--out', type=Path, help='Package directory, otherwise use release/flasher-v<version>')
    args = parser.parse_args()
    evidence = Evidence(ROOT)
    version, files = stage_release(evidence, args.tag_commit, args.app)
    tag = subprocess.run(['git', '-C', str(ROOT), 'rev-parse', '--verify', f'refs/tags/v{version}^{{commit}}'],
                         capture_output=True, text=True)
    if tag.returncode == 0:
        require(tag.stdout.strip() == args.tag_commit, 'Tag differs from --tag-commit')
    output = args.out or ROOT / 'release' / f'flasher-v{version}'
    require(not output.is_symlink() and output.parent.is_dir(), 'Use a new directory under an existing parent')
    output = output.resolve()
    write_package(output, files)
    print(f'{output} · 14 verified payloads · {sum(len(data) for data in files.values()):,} bytes')


if __name__ == '__main__':
    try:
        main()
    except (KeyError, OSError, ValueError) as error:
        raise SystemExit(str(error)) from error

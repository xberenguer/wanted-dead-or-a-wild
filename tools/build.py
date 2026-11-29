#!/usr/bin/env python3
"""Build a versioned ESP32-S3 image. This command never flashes a device."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SLOTS = {'ota1': (0xef0000, 0x110000), 'ota0': (0x200000, 0x570000)}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def package_version(root):
    versions = [tomllib.loads((root / path).read_text())['package']['version']
                for path in ['Cargo.toml', 'firmware/Cargo.toml']]
    require(versions[0] == versions[1], 'Core and firmware versions differ')
    require(re.fullmatch(r'\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?', versions[0]),
            'Invalid package version for artifact filename')
    return versions[0]


def partition_number(value):
    value = value.strip()
    return int(value[:-1], 0) * {'K': 1024, 'M': 1024 * 1024}[value[-1]] if value[-1:] in ('K', 'M') else int(value, 0)


def slot_geometry(root, slot):
    expected = SLOTS[slot]
    with (root / 'firmware/partitions.csv').open() as source:
        rows = csv.reader(line for line in source if line.strip() and not line.lstrip().startswith('#'))
        actual = [(partition_number(row[3]), partition_number(row[4])) for row in rows
                  if row[1].strip() == 'app' and row[2].strip() == 'ota_' + slot[-1]]
    require(actual == [expected], 'Selected app partition differs from pinned geometry')
    return expected


def fingerprints(root):
    paths = [*root.glob('src/**/*.rs'), *root.glob('firmware/src/**/*.rs')]
    # These native sources/configurations affect the linked crypto provider.
    # Include provenance/license too, so a receipt identifies the exact import.
    paths += [path for path in root.glob('native/**/*') if path.is_file()]
    paths += [path for path in root.glob('third_party/**/*') if path.is_file()]
    if (root / 'build.rs').exists():
        paths.append(root / 'build.rs')
    for patch in ['hal-patch', 'storage-patch']:
        base = root / 'firmware' / patch
        paths += [path for path in base.rglob('*') if path.is_file()
                  and (path.suffix in ('.rs', '.x', '.ld', '.toml') or path.name == 'Cargo.lock')]
    paths += list(root.glob('assets/**/*.bin'))
    paths += list(root.glob('assets/ui-icons/*.alpha'))
    paths += list(root.glob('assets/startup/*.rgb565'))
    policy = root / 'assets/native-reel-policy.json'
    if policy.exists():
        paths.append(policy)
    paths += [root / path for path in ['Cargo.toml', 'Cargo.lock', 'firmware/Cargo.toml',
                                      'firmware/Cargo.lock', 'firmware/.cargo/config.toml',
                                      'firmware/rust-toolchain.toml', 'firmware/partitions.csv']]
    return {path.relative_to(root).as_posix(): sha(path) for path in sorted(paths)}


def validate_promotion(candidate, destination, limit, replace=False):
    require(not destination.is_symlink() and not destination.parent.is_symlink(), 'Artifact symlink')
    require(destination.name != 'wanted-waveshare.bin', 'Generic recovery image is protected')
    require(0 < candidate.stat().st_size <= limit, 'Image exceeds selected app slot')
    if destination.exists():
        require(replace or destination.read_bytes() == candidate.read_bytes(),
                'Versioned image differs; bump the version or explicitly use --replace')


def promote(candidate, destination, limit, replace=False):
    """Refuse failed/oversized output and preserve an existing differing artifact."""
    validate_promotion(candidate, destination, limit, replace)
    os.replace(candidate, destination)


def publish(candidate, staged_receipt, destination, receipt, limit, replace=False):
    """Commit metadata first, image last. A failed image rename restores metadata.

    The two names are not power-fail atomic: consumers must verify their hashes.
    Image promotion is the final required mutation, so metadata failure never
    destroys a retained binary. Recovery metadata is preserved if restoration fails.
    """
    validate_promotion(candidate, destination, limit, replace)
    require(not receipt.is_symlink(), 'Build receipt symlink')
    backup = None
    if receipt.exists():
        with tempfile.NamedTemporaryFile(prefix='.wanted-receipt-recovery-', suffix='.json',
                                         dir=receipt.parent, delete=False) as saved:
            backup = Path(saved.name)
            saved.write(receipt.read_bytes())
            saved.flush()
            os.fsync(saved.fileno())
    try:
        os.replace(staged_receipt, receipt)
    except BaseException:
        if backup is not None:
            backup.unlink(missing_ok=True)
        raise
    try:
        promote(candidate, destination, limit, replace)
    except BaseException:
        try:
            if backup is None:
                receipt.unlink()
            else:
                os.replace(backup, receipt)
        except BaseException as error:
            raise RuntimeError(f'Image promotion failed; metadata restoration failed; retained backup: {backup}') from error
        raise
    if backup is not None:
        # Cleanup is optional once the matching pair is committed.
        try:
            backup.unlink(missing_ok=True)
        except OSError:
            pass


def validate_descriptor(payload, version, project, elf_hash):
    require(len(payload) >= 0xd0 and payload[0] == 0xe9
            and int.from_bytes(payload[12:14], 'little') == 9,
            'Not an ESP32-S3 app image')
    require(int.from_bytes(payload[0x20:0x24], 'little') == 0xabcd5432,
            'Invalid application descriptor magic')
    def text(start):
        return payload[start:start + 32].split(b'\0', 1)[0].decode()
    require(text(0x30) == version and text(0x50) == project,
            'Application descriptor version/project differs from current source')
    require(payload[0xb0:0xd0] == bytes.fromhex(elf_hash),
            'Image descriptor does not contain the actual ELF hash')


def build(root=ROOT, slot='ota1', replace=False, features=()):
    root = Path(root).resolve()
    version = package_version(root)
    project = tomllib.loads((root / 'firmware/Cargo.toml').read_text())['package']['name']
    declared_features = tomllib.loads((root / 'firmware/Cargo.toml').read_text()).get('features', {})
    require(isinstance(features, (tuple, list)) and all(isinstance(f, str) and f in declared_features for f in features),
            'Requested firmware feature is not declared')
    require(len(set(features)) == len(features), 'Duplicate firmware features')
    features = sorted(features)
    offset, limit = slot_geometry(root, slot)
    output = root / 'release'
    require(not output.is_symlink(), 'Release directory must not be a symlink')
    output.mkdir(exist_ok=True)
    destination = output / f'wanted-waveshare-v{version}.bin'
    receipt = output / f'wanted-waveshare-v{version}.build.json'
    require(not receipt.is_symlink(), 'Build receipt symlink')
    cargo = os.environ.get('CARGO', str(Path.home() / '.cargo/bin/cargo'))
    esptool = os.environ.get('ESPTOOL_PY', '/Users/xyz/.platformio/packages/tool-esptoolpy/esptool.py')
    python = os.environ.get('ESP_PYTHON', '/Users/xyz/Documents/Codex/2026-11-10/i-want/work/build-venv/bin/python')
    target = Path(os.environ.get('CARGO_TARGET_DIR', str(root.parents[1] / 'work/firmware-build'))).resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    before = fingerprints(root)
    compile_command = [cargo, 'build', '--release', '--offline', '--locked']
    if features:
        compile_command += ['--features', ','.join(features)]
    subprocess.run(compile_command, cwd=root / 'firmware', env=env, check=True)
    elf = target / 'xtensa-esp32s3-none-elf/release/wanted-waveshare'
    with tempfile.TemporaryDirectory(prefix='.wanted-image-', dir=output) as scratch:
        temporary = Path(scratch) / destination.name
        image_command = [python, esptool, '--chip', 'esp32s3', 'elf2image', '--flash_mode', 'dio',
                         '--flash_freq', '80m', '--flash_size', '32MB', '--elf-sha256-offset', '0xb0',
                         '-o', str(temporary), str(elf)]
        subprocess.run(image_command, check=True)
        require(fingerprints(root) == before, 'Build source changed during compilation')
        elf_hash = sha(elf)
        validate_descriptor(temporary.read_bytes(), version, project, elf_hash)
        record = {'version': version, 'status': 'Compiled only; not flashed or published',
                  'filename': destination.name, 'app_slot': slot, 'app_offset': hex(offset),
                  'maximum_app_bytes': limit, 'bytes': temporary.stat().st_size,
                  'requested_features': features,
                  'declared_default_features': declared_features.get('default', []),
                  'app_sha256': sha(temporary), 'elf_sha256': elf_hash, 'source_files': before,
                  'build_command': compile_command, 'image_command': image_command,
                  'rustc': subprocess.check_output(['rustc', '-Vv'], cwd=root / 'firmware', env=env, text=True)}
        # Serialize first so a metadata error cannot replace a retained image.
        staged_receipt = Path(scratch) / receipt.name
        staged_receipt.write_text(json.dumps(record, indent=2) + '\n')
        publish(temporary, staged_receipt, destination, receipt, limit, replace)
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app-slot', choices=SLOTS, default='ota1',
                        help='Capacity check only; ota0 requires a separate guarded migration before use.')
    parser.add_argument('--replace', action='store_true', help='Replace a differing versioned build, never the generic recovery image.')
    parser.add_argument('--feature', action='append', default=[], help='Enable a declared firmware feature; repeat for multiple features. Recorded in the receipt.')
    args = parser.parse_args()
    record = build(slot=args.app_slot, replace=args.replace, features=args.feature)
    print(json.dumps({key: value for key, value in record.items() if key != 'source_files'}))


if __name__ == '__main__':
    main()

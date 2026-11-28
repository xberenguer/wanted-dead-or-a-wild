"""Execute original JS and independent PNG composition; compare frozen bytes only."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys
sys.dont_write_bytecode = True
from exports import export_path

here = Path(__file__).resolve().parent
out = export_path(sys.argv[1], fresh=True)
for manifest in [here / 'SHA256SUMS', here / '../text_presentation/SHA256SUMS',
                 here / '../number_text/SHA256SUMS']:
    for line in manifest.read_text().splitlines():
        digest, name = line.split('  ', 1)
        assert hashlib.sha256((manifest.parent / name).read_bytes()).hexdigest() == digest, name

out.mkdir(parents=True)
rows = json.loads((here / '../text_presentation/cases.json').read_text())
for environment in range(3):
    destination = out / str(environment)
    destination.mkdir()
    for row in rows:
        subprocess.run(['node', str(here / 'probe.cjs'), ','.join(map(str, row['deltas'])),
                        row['name'], 'chain' if row['has_multipliers'] else 'plain',
                        str(row['variant']), str(destination), '0', str(environment)],
                       check=True, stdout=subprocess.DEVNULL)
subprocess.run([sys.executable, str(here / 'pack.py'), str(out)], check=True)
assert (out / 'resource-source.bin').read_bytes() == (here / 'resource-source.bin').read_bytes(), \
       'resource replay differs; frozen baseline remains unchanged'
subprocess.run([sys.executable, str(here / 'pixels.py'), str(out), str(out / 'pixels')], check=True)
for name in ['pixels-source.bin', 'pixel-frames.bin', 'pixels-source.json']:
    assert (out / 'pixels' / name).read_bytes() == (here / name).read_bytes(), name
print(json.dumps({'passed': True, 'cases': 126, 'resource_frames': 6957,
                  'pixel_frames': 17, 'pixels_per_frame': 466 * 466,
                  'resource_sha256': hashlib.sha256((out / 'resource-source.bin').read_bytes()).hexdigest(),
                  'frozen_fixture_written': False}))

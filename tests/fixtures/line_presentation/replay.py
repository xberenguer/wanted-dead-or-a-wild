"""Compare original shader/registration corpora; never rewrite source goldens."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys
sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
sys.path.insert(0, str(here / '../text_resources'))
from exports import export_path

out = export_path(sys.argv[1], fresh=True)
for line in (here / 'SHA256SUMS').read_text().splitlines():
    digest, name = line.split('  ', 1)
    assert hashlib.sha256((here / name).read_bytes()).hexdigest() == digest, name
out.mkdir(parents=True)
for script in ['probe.cjs', 'registration-probe.cjs', 'repeated-probe.cjs', 'lifecycle-probe.cjs']:
    subprocess.run(['node', str(here / script), str(out)], check=True)
for generated, frozen in [('line-source-traces.bin', 'shader-source.bin'),
                          ('registration-source.bin', 'registration-source.bin'),
                          ('repeat-source.bin', 'repeat-source.bin'),
                          ('repeat-summary.json', 'repeat-summary.json'),
                          ('lifecycle-source.bin', 'lifecycle-source.bin'),
                          ('lifecycle-summary.json', 'lifecycle-summary.json')]:
    assert (out / generated).read_bytes() == (here / frozen).read_bytes(), frozen
provenance = json.loads((here / 'provenance.json').read_text())
assert hashlib.sha256((out / 'registration-summary.json').read_bytes()).hexdigest() == provenance['full_registration']['export_summary_sha256']
print('Original shader, registration, repeated-end and multi/empty lifecycle oracles replay unchanged.')

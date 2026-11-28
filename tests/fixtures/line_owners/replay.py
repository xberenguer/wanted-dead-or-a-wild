"""Compare literal original shared line ownership; never rewrite the goldens."""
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
source = json.loads((here / 'source.json').read_text())
prior = json.loads((here / '../line_presentation/registration-source.json').read_text())
assert source['client_sha256'] == prior['client_sha256']
out.mkdir(parents=True)
subprocess.run(['node', str(here / 'probe.cjs'), str(out)], check=True)
for name in ['source-owners.bin', 'source-summary.json']:
    assert (out / name).read_bytes() == (here / name).read_bytes(), name
print('Original shared line registrations, real material factories/ObjectMap, durations and callback scopes replay unchanged.')

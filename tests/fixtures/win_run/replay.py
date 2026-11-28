"""Compare original summary/currency output without rewriting the baseline."""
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
subprocess.run(['node', str(here / 'probe.cjs'), str(out)], check=True)
assert (out / 'summary-source.bin').read_bytes() == (here / 'summary-source.bin').read_bytes()
provenance = json.loads((here / 'provenance.json').read_text())
assert hashlib.sha256((out / 'summary-source.json').read_bytes()).hexdigest() == provenance['source_export_sha256']
print('Original summary/currency replay matches; frozen source fixture unchanged.')

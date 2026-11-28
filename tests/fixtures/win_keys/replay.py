"""Compare literal source key outputs without rewriting frozen fixtures."""
from pathlib import Path
import hashlib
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
assert (out / 'source-keys.bin').read_bytes() == (here / 'source-keys.bin').read_bytes()
assert (out / 'source-summary.json').read_bytes() == (here / 'source-summary.json').read_bytes()
print('Original rl.id replay matches; frozen keys unchanged.')

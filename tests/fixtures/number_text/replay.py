"""Compare only. Never regenerate the frozen source fixture in tests/assets."""
from pathlib import Path
import hashlib,json,subprocess,sys
here=Path(__file__).resolve().parent
for manifest in [here/'SHA256SUMS',here/'../text_presentation/SHA256SUMS']:
    for line in manifest.read_text().splitlines():
        digest,name=line.split('  ',1)
        assert hashlib.sha256((manifest.parent/name).read_bytes()).hexdigest()==digest,name
out=Path(sys.argv[1]).resolve()
assert not out.exists()
for forbidden in [here.parents[1],here.parents[2]/'assets']:
    assert not out.is_relative_to(forbidden.resolve())
out.mkdir(parents=True)
for row in json.loads((here/'../text_presentation/cases.json').read_text()):
    subprocess.run(['node',str(here/'probe.cjs'),','.join(map(str,row['deltas'])),row['name'],
                    'chain'if row['has_multipliers']else'plain',str(row['variant']),str(out)],
                   check=True,stdout=subprocess.DEVNULL)
subprocess.run(['python3',str(here/'pack.py'),str(out)],check=True)
for name in ['number-source.bin','number-order-source.bin']:
    assert (out/name).read_bytes()==(here/name).read_bytes(),name
print('Original numeric resource replay matches; frozen fixture unchanged.')

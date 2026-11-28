from pathlib import Path
import hashlib,subprocess,sys
here=Path(__file__).resolve().parent
for line in (here/'SHA256SUMS').read_text().splitlines():
    digest,name=line.split('  ',1)
    assert hashlib.sha256((here/name).read_bytes()).hexdigest()==digest,name
out=Path(sys.argv[1]).resolve();assert not out.exists()
for forbidden in [here.parents[1],here.parents[2]/'assets']:
    assert not out.is_relative_to(forbidden.resolve())
out.mkdir(parents=True)
subprocess.run(['node',str(here/'probe.cjs'),str(out)],check=True)
assert (out/'placement-source.bin').read_bytes()==(here/'placement-source.bin').read_bytes()
print('Original placement replay matches; frozen source fixture unchanged.')

"""Compare-only replay of the original line-owner full15-path extension."""
from pathlib import Path
import hashlib,json,subprocess,sys
sys.dont_write_bytecode=True
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here/'../text_resources'))
from exports import export_path
out=export_path(sys.argv[1],fresh=True)
for line in (here/'SHA256SUMS').read_text().splitlines():
 digest,name=line.split('  ',1)
 assert hashlib.sha256((here/name).read_bytes()).hexdigest()==digest,name
out.mkdir(parents=True)
subprocess.run(['node',str(here/'probe.cjs'),str(out)],check=True)
for name in ['source-owners.bin','source-summary.json']:assert (out/name).read_bytes()==(here/name).read_bytes(),name
print('All15 configured paths, full-grid line-owner extension unchanged.')

"""Replay original entity/controller methods; compare to the frozen widget bytes.
No source fixtures are regenerated. Export only to a fresh external work folder.
"""
from pathlib import Path
import hashlib,json,subprocess,sys
here=Path(__file__).resolve().parent
for line in (here/'SHA256SUMS').read_text().splitlines():
 digest,name=line.split('  ',1);assert hashlib.sha256((here/name).read_bytes()).hexdigest()==digest,'source fixture drift: '+name
out=Path(sys.argv[1]).resolve()
assert not out.exists(),'use a new output directory'
repo=here.parents[2]
for forbidden in [repo/'tests',repo/'assets']:
 assert not out.is_relative_to(forbidden.resolve()),'fixture/asset exports forbidden'
out.mkdir(parents=True)
for row in json.loads((here/'cases.json').read_text()):
 subprocess.run(['node',str(here/'engine-widget.cjs'),','.join(map(str,row['deltas'])),row['name'],'chain'if row['has_multipliers']else'plain',str(row['variant']),str(out)],check=True,stdout=subprocess.DEVNULL)
subprocess.run(['python3',str(here/'pack-widget.py'),str(out)],check=True)
a=(out/'widget-source-traces.bin').read_bytes();b=(here/'widget-source-traces.bin').read_bytes();assert a==b,'Original widget replay differs; baseline remains unchanged'
print(json.dumps({'passed':True,'cases':42,'frames':2319,'bytes':len(a),'sha256':hashlib.sha256(a).hexdigest(),'frozen_fixture_written':False}))

for name in ['fit','registration']:
 subprocess.run(['node',str(here/(name+'-probe.cjs')),str(out)],check=True)
 assert (out/(name+'-source.bin')).read_bytes()==(here/(name+'-source.bin')).read_bytes(),name+' replay drift; baseline remains unchanged'
print('Original fit and registration replays match (compare only).')

"""Validate frozen simulator baselines; these are not original-game oracles."""
from pathlib import Path
import hashlib,json,re,subprocess
here=Path(__file__).resolve().parent
root=here.parents[2]
source=json.loads((here/'source.json').read_text())
sha=lambda b:hashlib.sha256(b).hexdigest()
def original(path):return subprocess.check_output(['git','show',source['git_commit']+':'+path],cwd=root)
assert sha(original(source['path']))==source['sha256']
assert (here/'frozen-v0.2.29.rs').read_bytes()==original(source['path'])
assert sha(original(source['recipes']['path']))==source['recipes']['sha256']
assert (here/'recipes.rs').read_bytes()==original(source['recipes']['path'])
a=source['actor'];body=original(a['path'])
assert sha(body)==a['original_sha256']
assert re.sub(rb'^pub mod \w+;\n',b'',body,flags=re.M)==(here/'actor-v0.2.29.rs').read_bytes()
assert sha((here/'actor-v0.2.29.rs').read_bytes())==a['frozen_sha256']
assert original('src/countup.rs')==(root/'src/countup.rs').read_bytes(),'baseline uses unchanged countup controller'
print(json.dumps({'passed':True,'commit':source['git_commit'],'scope':source['scope']}))

"""Verify the frozen old local evaluator; never generate a replacement."""
from pathlib import Path
import hashlib,json,subprocess
here=Path(__file__).resolve().parent
j=json.loads((here/'provenance.json').read_text())
raw=subprocess.check_output(['git','show',j['baseline_commit']+':'+j['path']],cwd=here)
assert hashlib.sha256(raw).hexdigest()==j['baseline_file_sha256']
f=(here/'evaluate-v011.rs').read_bytes();assert hashlib.sha256(f).hexdigest()==j['fixture_sha256']
source=raw.decode();fixture=f.decode()
for marker in ['pub const LINES:','pub const PAY:','pub struct LineWin','pub struct Evaluation','pub fn evaluate(']:
    start=fixture.index(marker)
    if marker.startswith('pub const'):
        end=fixture.index('\n];',start)+3
    else:
        depth=0
        for end in range(fixture.index('{',start),len(fixture)):
            if fixture[end]=='{':depth+=1
            elif fixture[end]=='}':
                depth-=1
                if depth==0:end+=1;break
    assert fixture[start:end]in source,marker
print('Frozen v0.2.11 local evaluator matches its exact Git source; no original-RTP claim.')

"""Finite install, compare, exact restoration and normal-state verification."""
from pathlib import Path
import json,subprocess,sys,hashlib
root=Path(__file__).resolve().parent;base=root.parents[1];pins=json.loads((base/'work/ota0-staging-planner/v027-baseline.json').read_text());python=pins['python']['executable'];report={'installed':False,'comparison_completed':False,'restored':False,'verified_normal':False}
f=json.loads((root/'native-run-inputs.json').read_text())
assert hashlib.sha256((base/'work/update_train_row_trial.py').read_bytes()).hexdigest()==f['frozen_writer_sha256']
for n,h in f['files'].items():assert hashlib.sha256((root/n).read_bytes()).hexdigest()==h,n
def run(label,args):
 print('PHASE '+label,flush=True)
 with(root/(label+'.log')).open('x')as f:r=subprocess.run([python,*args],cwd=base,stdout=f,stderr=subprocess.STDOUT)
 print('PHASE '+label+' exit='+str(r.returncode),flush=True);return r.returncode==0
try:
 report['installed']=run('install',[str(root/'control.py'),'install','--execute','--run','certified32-profile-20261128'])
 if not report['installed']:raise RuntimeError('install failed; inspect automatic rollback evidence')
 try:report['comparison_completed']=run('measure',[str(root/'collect.py')])
 finally:
  report['restored']=run('restore',[str(root/'control.py'),'restore','--execute','--run','restore-v016-certified32-20261128'])
  if report['restored']:report['verified_normal']=run('verify',[str(root/'verify_restored.py')])
 if not all(report.values()):raise RuntimeError('comparison/restoration verification incomplete')
finally:(root/'run-result.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report),flush=True)

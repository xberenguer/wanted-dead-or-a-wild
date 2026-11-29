"""Private finite full-frame raster trial; frozen MAC/security/write/readback logic unchanged.
Exact before-envelope restoration, including actual tails. Dry-run by default.
"""
from pathlib import Path
import importlib.util, hashlib, json, sys
ROOT=Path(__file__).resolve().parent
BASE=ROOT.parents[1]
spec=importlib.util.spec_from_file_location('gather_previous_control',BASE/'work/artwork-composition/control.py')
previous=importlib.util.module_from_spec(spec);spec.loader.exec_module(previous)
prior=previous.prior
u=previous.u
require=previous.require
sha=lambda b:hashlib.sha256(b).hexdigest()
VERSION='0.2.16-gather.1'
INSTALL_RUN='gather-profile-20261128'
NORMAL_SHA=previous.NORMAL_SHA
NORMAL_ELF=previous.NORMAL_ELF
NORMAL_VERSION=previous.NORMAL_VERSION
NORMAL_DIR=previous.NORMAL_DIR
PINS=ROOT/'qa-pins.json'
def baseline():
    normal,data,inspector=previous.baseline()
    a=u.GUARD/'runs/composition-profile-20261128';b=u.GUARD/'runs/restore-v016-composition-20261128'
    left=json.loads((a/'result.json').read_text());right=json.loads((b/'result.json').read_text())
    before=(a/'before-envelope.bin').read_bytes();after=(b/'stage-readback.bin').read_bytes()
    require(all(r.get(k)for r in [left,right]for k in ['installed','stage_verified','active_proof_verified']),'previous composition trial incomplete')
    require(left['candidate']['app_sha256']=='a63ba8f2948a36034f63b02b2b995d517f898e9761c7b6f7f70ef3c32949192c'and right['candidate']['app_sha256']==NORMAL_SHA,'previous composition roles differ')
    require(before==after==data['target'][:len(before)]and sha(after)=='f43bf88ffe1baf0b5f61639cf780f9db9a54ee65e133f2b21f4a75fe5c6c901f'==right['stage_readback_sha256'],'previous composition exact restoration differs')
    return normal,data,inspector

def candidate():
    pins=json.loads(PINS.read_text())
    repo=ROOT/'trial';r=json.loads((repo/f'release/wanted-waveshare-v{VERSION}.build.json').read_text());image=(repo/'release'/r['filename']).read_bytes()
    require(r['version']==VERSION and r['app_slot']=='ota0' and r['app_offset']=='0x200000','QA geometry differs')
    require(r['requested_features']==['diagnostics'] and r['declared_default_features']==['rng-self-test'],'QA diagnostics/self-test differ')
    require('--no-default-features'not in r['build_command'] and r['build_command'][-2:]==['--features','diagnostics'],'QA invocation differs')
    for n,h in r['source_files'].items():require(sha((repo/n).read_bytes())==h,'QA source differs '+n)
    require(sha(image)==r['app_sha256']==pins['app_sha256'] and u.p.image(image)['elf_sha256']==r['elf_sha256']==pins['elf_sha256'],'QA artifact differs')
    require(r['bytes']==len(image)==pins['bytes'] and u.p.image(image)['secure_version']==0 and image[0x30:0x50].split(b'\0')[0].decode()==VERSION,'QA descriptor differs')
    return r,image

def install_inputs():
    r,image=candidate();normal,data,inspector=baseline();length=(max(len(normal),len(image))+65535)//65536*65536
    require(length<=len(data['target'])==0x570000,'candidate exceeds owned OTA0 partition')
    return r,image,prior.envelope(image,length),normal,data,inspector

def restore_inputs():
    qa,image=candidate();normal,data,inspector=baseline();directory=u.GUARD/'runs'/INSTALL_RUN
    installed=json.loads((directory/'result.json').read_text());recovery=json.loads((directory/'recovery.json').read_text())
    stage=(directory/'stage-readback.bin').read_bytes();before=(directory/'before-envelope.bin').read_bytes()
    require(all(installed.get(k)for k in ['installed','stage_verified','active_proof_verified']),'QA install must be verified')
    require(installed['candidate']==qa and stage==prior.envelope(image,len(before)) and sha(stage)==installed['stage_readback_sha256'],'QA stage differs')
    require(before==data['target'][:len(before)] and sha(before)==recovery['sha256'] and recovery['old_image_sha256']==NORMAL_SHA and recovery['old_elf_sha256']==NORMAL_ELF,'exact whole restoration differs')
    data['target']=stage+data['target'][len(stage):]
    r=json.loads((NORMAL_DIR/'wanted-v0.2.16.build.json').read_text())
    require(r['version']==NORMAL_VERSION and r['app_sha256']==NORMAL_SHA and r['elf_sha256']==NORMAL_ELF and r['requested_features']==[] and r['declared_default_features']==['rng-self-test'],'retained normal role differs')
    require(sha(normal)==NORMAL_SHA and u.p.image(normal)['elf_sha256']==NORMAL_ELF,'normal binary/ELF differ')
    return r,normal,before,image,data,inspector

def admit(table,selector,prefix,old,data):
    prior.admit(table,selector,prefix,old,data)
    require(prefix==data['target'][:len(prefix)],'actual whole app/tail differs')

def configure(action):
    require(action in ['install','restore'],'install or restore required')
    pins=json.loads(PINS.read_text())
    u.inputs=install_inputs if action=='install'else restore_inputs;u.admit=admit
    u.REPO=ROOT/'trial';u.VERSION=VERSION if action=='install'else NORMAL_VERSION
    u.OLD_SHA=NORMAL_SHA if action=='install'else pins['app_sha256'];u.OLD_ELF=NORMAL_ELF if action=='install'else pins['elf_sha256']

if __name__=='__main__':
    action=sys.argv.pop(1)if len(sys.argv)>1 else '';configure(action);u.main()

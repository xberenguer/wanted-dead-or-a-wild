"""Corrective normal v0.2.18 app-only install over exact verified v16 restoration."""
from pathlib import Path
import importlib.util,json,hashlib
ROOT=Path(__file__).resolve().parent;BASE=ROOT.parents[1];REPO=BASE/'outputs/wanted-round'
spec=importlib.util.spec_from_file_location('latest_span_control',BASE/'work/shader-spans/control.py');c=importlib.util.module_from_spec(spec);spec.loader.exec_module(c)
u=c.u;require=c.require;sha=lambda b:hashlib.sha256(b).hexdigest();VERSION='0.2.18'
OLD_SHA='3acaab7c6521ef63967810d2be123cebd4e238863ead8918af404459d8870db0';OLD_ELF='a3f3c254a6fa6444206876a1f2f21c3220ce5a29eea5905afc6dd4cec35863f6'

def inputs():
 normal,data,inspector=c.baseline()
 completed=json.loads((BASE/'work/shader-spans/run-result.json').read_text());require(all(completed.values()),'last trial/restoration must be complete')
 a=u.GUARD/'runs/spans-profile-20261129';b=u.GUARD/'runs/restore-v016-spans-20261129';left=json.loads((a/'result.json').read_text());right=json.loads((b/'result.json').read_text());before=(a/'before-envelope.bin').read_bytes();after=(b/'stage-readback.bin').read_bytes()
 require(all(r.get(k)for r in [left,right]for k in ['installed','stage_verified','active_proof_verified']),'last trial proof incomplete')
 require(left['candidate']['app_sha256']=='05b179ac6d130ffd46c1ebe21148866a63ddc0755bd91ec6775c8df6fe401947'and right['candidate']['app_sha256']==c.NORMAL_SHA,'last trial identities differ')
 require(before==after==data['target'][:len(before)]and sha(after)=='01ac65c65e76d85b2ee0913257d8ee4ceea73caea46fec604b5be0f0d9636319'==right['stage_readback_sha256'],'last exact whole restoration differs')
 d=u.GUARD/'runs/active-v017-20261129';installed=json.loads((d/'result.json').read_text());recovery=json.loads((d/'recovery.json').read_text());before17=(d/'before-envelope.bin').read_bytes();stage17=(d/'stage-readback.bin').read_bytes();normal17=(BASE/'work/wrap-up/artifacts/wanted-v0.2.17.bin').read_bytes()
 require(all(installed.get(k)for k in ['installed','stage_verified','active_proof_verified']),'verified17 install required')
 require(installed['candidate']['app_sha256']==sha(normal17)==OLD_SHA and installed['candidate']['elf_sha256']==OLD_ELF,'retained17 identity differs')
 require(before17==data['target'][:len(before17)]and sha(before17)==recovery['sha256']and recovery['old_image_sha256']==c.NORMAL_SHA,'actual17 recovery differs')
 require(stage17==c.prior.envelope(normal17,len(stage17))and sha(stage17)==installed['stage_readback_sha256'],'actual17 staged envelope differs')
 data['target']=stage17+data['target'][len(stage17):];normal=normal17
 r=json.loads((REPO/f'release/wanted-waveshare-v{VERSION}.build.json').read_text());raw=(REPO/'release'/r['filename']).read_bytes()
 require(r['version']==VERSION and r['app_slot']=='ota0'and r['app_offset']=='0x200000','normal geometry differs')
 require(r['requested_features']==[]and r['declared_default_features']==['rng-self-test']and r['build_command'][-4:]==['build','--release','--offline','--locked'],'normal feature invocation differs')
 for n,h in r['source_files'].items():require(sha((REPO/n).read_bytes())==h,'build source differs '+n)
 require(sha(raw)==r['app_sha256']=='3befa08da6faf8c4ddfa0186bba5959b1abf78beb17149e0869bcee7af7d4b8f','candidate app differs')
 require(u.p.image(raw)['elf_sha256']==r['elf_sha256']=='0389a92b347ddf9f51b40665574fb22f0659c921e2b615bad444d7268512d56a','candidate ELF differs')
 require(u.p.image(raw)['secure_version']==0 and raw[0x30:0x50].split(b'\0')[0]==VERSION.encode(),'normal descriptor differs')
 length=(max(len(normal),len(raw))+65535)//65536*65536;require(length<=len(data['target'])==0x570000,'candidate fits fully preserved OTA0 target; writer reads/backs up the entire expanded envelope before programming')
 return r,raw,c.prior.envelope(raw,length),normal,data,inspector
u.inputs=inputs;u.admit=c.admit;u.REPO=REPO;u.VERSION=VERSION;u.OLD_SHA=OLD_SHA;u.OLD_ELF=OLD_ELF
if __name__=='__main__':u.main()

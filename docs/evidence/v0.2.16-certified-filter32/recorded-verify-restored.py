"""Fresh normal16 mapped proof, healthy runtime and original saved preferences."""
from pathlib import Path
import json,re,secrets,sys,time
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT));import control as c
sys.path.insert(0,str(c.BASE/'work'));import qa_menu_volume_v010 as shared;import framing
c.configure('restore');u=c.u
result=json.loads((u.GUARD/'runs/restore-v016-certified32-20261128/result.json').read_text());assert all(result.get(k)for k in ['installed','stage_verified','active_proof_verified']);assert result['candidate']['app_sha256']==c.NORMAL_SHA
preferences=json.loads((u.GUARD/'runs'/c.INSTALL_RUN/'result.json').read_text())['actual_preferences']
import serial.tools.list_ports
ports=[p.device for p in serial.tools.list_ports.comports()if(p.serial_number or '').lower()=='c4:9e:7e:0c:52:58'];assert len(ports)==1
out=ROOT/'restored';assert not out.exists();out.mkdir();pins=json.loads((u.GUARD/'v027-baseline.json').read_text());b=shared.Recorded(ports[0],out,pins['esptool'],pins['python'],expected_device_identity_sha256=u.DEVICE,timeout=60)
expected={'contract':u.p.CONTRACT,'offset':u.TARGET,'subtype':16,'elf_sha256':c.NORMAL_ELF,'table_sha256':u.p.TABLE_SHA,'xip_psram':False,'probe_error':None};report={'passed':False,'app_sha256':c.NORMAL_SHA,'role':'restored exact normal16'}
def query():
 start=len(b.log);b.serial.write(b'?');b.serial.flush();end=time.monotonic()+10
 while time.monotonic()<end:
  b.log.extend(b.serial.read(16384));data=b.log[start:];states=re.findall(rb'WANTED ms=[^\r\n]+pipeline=dual-core Rust',data);owners=re.findall(rb'WANTED REELS usable=(true|false) faults=(\d+) last_error=([^\r\n]+)',data);rng=re.findall(rb'WANTED RNG algorithm=AES256-CTR-DRBG entropy_captures=(\d+) fault=([^ ]+) diagnostics=(true|false)',data)
  if states and owners and rng:
   state=dict(re.findall(r'(\w+)=([^ ]+)',states[-1].decode()));assert owners[-1]==(b'true',b'0',b'None');assert rng[-1][1:]==(b'None',b'false');return state
 raise ValueError('normal status timeout')
try:
 cap=b.boot_capability(secrets.token_hex(16));assert all(cap.get(k)==v for k,v in expected.items());nonce=secrets.token_bytes(16);proof=b.request_proof(framing.encode(nonce));assert proof.get('nonce')==nonce.hex()and all(proof.get(k)==v for k,v in expected.items());report['proof']=proof;assert b'WANTED RNG primitive_self_test=Ok(())'in b.log
 initial=query();report['initial']=initial;assert initial['screen']=='Splash'and initial['credits']=='0'and initial['auto']=='0'
 for k in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','store_errors','pref_accounting_errors']:assert initial[k]=='0',k
 assert int(initial['volume'])==preferences['volume_percent'];assert (initial['sound']=='true')==preferences['sound'];assert (initial['music']=='true')==preferences['music']
 b.serial.write(b's');b.serial.flush();time.sleep(.1);state=query();report['handback']=state;assert state['screen']=='Game'and state['credits']=='0'and state['auto']=='0'
 for k in ['volume','sound','music']:assert initial[k]==state[k],k
 assert b'PANIC'not in b.log;report['passed']=True;print(json.dumps({'passed':True,'version':'0.2.16','volume':state['volume'],'diagnostics':False,'screen':state['screen'],'credits':state['credits']}),flush=True)
except BaseException as e:report['error']=repr(e);raise
finally:b.close();(out/'serial.log').write_bytes(b.log);(out/'checks.json').write_text(json.dumps(report,indent=2)+'\n')

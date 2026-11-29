"""Finite same-image native four-mode profiling; complete serial lines only."""
from pathlib import Path
import json,re,secrets,time,sys
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT));import control as c
sys.path.insert(0,str(c.BASE/'work'));import qa_menu_volume_v010 as shared;import framing
c.configure('install');u=c.u
PINS=json.loads(c.PINS.read_text());HOST=[json.loads(s)for s in(ROOT/'native-host-preflight.log').read_text().splitlines()if s.startswith('{')];assert len(HOST)==7 and HOST[0]['preflight'];EXPECTED={(r['mode'],r['profile']):r for r in HOST[1:]};assert len(EXPECTED)==6 and all(r['passed']for r in EXPECTED.values())
MODES=[0,1,2,3,3,2,1,0,0,3]
def main():
 import serial.tools.list_ports
 install=json.loads((u.GUARD/'runs'/c.INSTALL_RUN/'result.json').read_text());c.require(all(install.get(k)for k in['installed','stage_verified','active_proof_verified']),'verified QA install required')
 ports=[p.device for p in serial.tools.list_ports.comports()if(p.serial_number or '').lower()=='c4:9e:7e:0c:52:58'];c.require(len(ports)==1,'one matched Waveshare')
 out=ROOT/'device';c.require(not out.exists(),'fresh device output');out.mkdir();pins=json.loads((u.GUARD/'v027-baseline.json').read_text());b=shared.Recorded(ports[0],out,pins['esptool'],pins['python'],expected_device_identity_sha256=u.DEVICE,timeout=60)
 expected={'contract':u.p.CONTRACT,'offset':u.TARGET,'subtype':16,'elf_sha256':PINS['elf_sha256'],'table_sha256':u.p.TABLE_SHA,'xip_psram':False,'probe_error':None};report={'comparison_completed':False,'scope':'Same-image native source-RGBA8 artwork, separate constant normalization and resident original 16x16-page lookup. Eight unprofiled symmetric passes and two instrumented passes. Instrumentation overhead reported, no complete-game/panel/FPS claim. Missing source pages return errors. Paged-file validation included equally in every render.','passes':[],'stages':[]}
 def pump(seconds):
  end=time.monotonic()+seconds
  while time.monotonic()<end:b.log.extend(b.serial.read(16384))
 def query():
  start=len(b.log);b.serial.write(b'?');b.serial.flush();end=time.monotonic()+10
  while time.monotonic()<end:
   pump(.03);data=b.log[start:];states=re.findall(rb'WANTED ms=[^\r\n]+pipeline=dual-core Rust',data);owners=re.findall(rb'WANTED REELS usable=(true|false) faults=(\d+) last_error=([^\r\n]+)',data);rng=re.findall(rb'WANTED RNG algorithm=AES256-CTR-DRBG entropy_captures=(\d+) fault=([^ ]+) diagnostics=(true|false)',data)
   if states and owners and rng:
    s=dict(re.findall(r'(\w+)=([^ ]+)',states[-1].decode()));c.require(owners[-1]==(b'true',b'0',b'None'),'owner unhealthy');c.require(rng[-1][1:]==(b'None',b'true'),'private RNG unhealthy or wrong role');return s
  raise ValueError('status timeout')
 try:
  cap=b.boot_capability(secrets.token_hex(16));c.require(all(cap.get(k)==v for k,v in expected.items()),'mapped QA capability differs');nonce=secrets.token_bytes(16);proof=b.request_proof(framing.encode(nonce));c.require(proof.get('nonce')==nonce.hex()and all(proof.get(k)==v for k,v in expected.items()),'fresh QA proof differs');report['proof']=proof
  c.require(b'WANTED RNG primitive_self_test=Ok(())'in b.log,'normal self-test absent');before=query();report['before']=before;c.require(before['screen']=='Splash'and before['credits']=='0'and before['auto']=='0','unfunded overview required')
  start=len(b.log);b.serial.write(b'P');b.serial.flush();end=time.monotonic()+300;observed=0
  while time.monotonic()<end:
   pump(.05);data=b.log[start:];rows=re.findall(rb'WANTED SPEED [^\r\n]*\r?\n',data)
   if len(rows)>observed:
    for row in rows[observed:]:print(row.decode().rstrip(),flush=True)
    observed=len(rows)
   if re.search(rb'WANTED SPEED result=true[^\r\n]*\r?\n',data):break
  data=b.log[start:];c.require(re.search(rb'WANTED SPEED result=true[^\r\n]*\r?\n',data),'native diagnostic did not complete')
  def one(prefix):
   rows=re.findall(prefix+rb'([^\r\n]*)\r?\n',data);c.require(len(rows)==1,'one summary required');return dict(re.findall(r'(\w+)=([^ ]+)',rows[0].decode()))
  report['begin']=one(rb'WANTED SPEED begin ');report['result']=one(rb'WANTED SPEED result=');begin=report['begin'];c.require(begin['cases']=='25'and begin['frame_bytes']=='868624'and begin['normalization_errors']=='0','frame geometry or native normalization differs');c.require(begin['timer_pairs']=='8192'and 0<int(begin['timer_min'])<=int(begin['timer_max'])and int(begin['timer_sum'])>=8192*int(begin['timer_min']),'invalid timer calibration')
  seen=set()
  for raw in re.findall(rb'WANTED SPEED pass=[^\r\n]*\r?\n',data):
   p=dict(re.findall(r'(\w+)=([^ ]+)',raw.decode().strip()));k=int(p['pass']);c.require(k in range(10)and k not in seen,'unexpected or duplicate pass');seen.add(k);mode=MODES[k];profile=k>=8;c.require(p['mode']==str(mode)and p['profile']==str(profile).lower(),'symmetric/profile order differs');host=EXPECTED[mode,profile]
   c.require(p['errors']=='0'and p['equal']=='true'and p['sha256']==host['sha256'],'native artwork hash differs')
   for key in ['fragments','shaded','triangles','polls','fetches','mismatches','nonzero']:c.require(int(p[key])==host[key],'native work differs '+key)
   c.require(p['compared']=='217156'and p['coverage_mismatches']=='0'and p['max_channel_delta']=='0','pixel comparison differs');us=int(p['render_us']);cy=int(p['render_cycles']);c.require(0<us<15000000 and int(p['digest_us'])>0 and abs(cy-us*240)<24000,'cycle wrap or clock/timing mismatch');report['passes'].append(p)
  c.require(seen==set(range(10)),'complete ten-pass native frame set required')
  seen=set()
  for raw in re.findall(rb'WANTED SPEED stages pass=[^\r\n]*\r?\n',data):
   p={k:int(v)for k,v in re.findall(r'(\w+)=(\d+)',raw.decode())};k=p.pop('pass');c.require(k in range(10)and k not in seen,'unexpected or duplicate stages');seen.add(k)
   if k<8:c.require(all(v==0 for v in p.values()),'unprofiled counters not removed')
   else:
    c.require(all(v>0 for v in p.values()),'missing profiled stage');c.require(p['sample']>=p['fetch']and p['callback']>=p['map']+p['sample']+p['blend']+p['callback_poll']and p['draw']>=p['callback']and p['poll']>=p['callback_poll'],'nested cycle accounting differs')
   report['stages'].append({'pass':k,**p})
  c.require(seen==set(range(10)),'complete stage set required');result=report['result'];c.require(result['all_equal']=='true','device summary disagrees');c.require(result['fcr_before']==result['fcr_after']and result['fsr_before']==result['fsr_restored'],'FP environment changed')
  after=query();report['after']=after
  for k in ['screen','credits','auto','volume','sound','music']:c.require(before[k]==after[k],'state changed '+k)
  for k in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','store_errors','pref_accounting_errors']:c.require(after[k]=='0','native error '+k)
  c.require(b'PANIC'not in b.log,'native panic');report.update(comparison_completed=True,native_frame_pixels_match_original_shader=217156,unprofiled_passes=8,profiled_passes=2,full_game_fps_claim=False);print(json.dumps({k:report[k]for k in ['comparison_completed','native_frame_pixels_match_original_shader','unprofiled_passes','profiled_passes']}),flush=True)
 except BaseException as e:report['error']=repr(e);raise
 finally:b.close();(out/'serial.log').write_bytes(b.log);(out/'checks.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()

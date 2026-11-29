"""Finite same-image three-path gathering comparison and full original-float check."""
from pathlib import Path
import json,re,secrets,time,sys
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT));import control as c
sys.path.insert(0,str(c.BASE/'work'));import qa_menu_volume_v010 as shared;import framing
c.configure('install');u=c.u
PINS=json.loads(c.PINS.read_text());HOST=[json.loads(s)for s in(ROOT/'native-host-preflight.log').read_text().splitlines()if s.startswith('{')];assert len(HOST)==6 and all(r['passed']for r in HOST[:4])and HOST[4]['rgba8_check']and HOST[5]['selftest'];EXPECTED={r['mode']:r for r in HOST[:4]};assert set(EXPECTED)=={0,1,2,3}
assert json.loads((ROOT/'proof.json').read_text())['passed']
PROPERTIES=[json.loads(s)for s in(ROOT/'properties.log').read_text().splitlines()if s.startswith('{')];assert len(PROPERTIES)==1 and PROPERTIES[0]['passed']
MODES=[0,1,2,3,3,2,1,0]
def main():
 import serial.tools.list_ports
 install=json.loads((u.GUARD/'runs'/c.INSTALL_RUN/'result.json').read_text());c.require(all(install.get(k)for k in['installed','stage_verified','active_proof_verified']),'verified QA install required')
 ports=[p.device for p in serial.tools.list_ports.comports()if(p.serial_number or '').lower()=='c4:9e:7e:0c:52:58'];c.require(len(ports)==1,'one matched Waveshare')
 out=ROOT/'device';c.require(not out.exists(),'fresh device output');out.mkdir();pins=json.loads((u.GUARD/'v027-baseline.json').read_text());b=shared.Recorded(ports[0],out,pins['esptool'],pins['python'],expected_device_identity_sha256=u.DEVICE,timeout=60)
 expected={'contract':u.p.CONTRACT,'offset':u.TARGET,'subtype':16,'elf_sha256':PINS['elf_sha256'],'table_sha256':u.p.TABLE_SHA,'xip_psram':False,'probe_error':None};report={'comparison_completed':False,'scope':'Same-image row-owned RGB565 output with original separate Float32 sampler/blend, combined Float32 path, or bounded opaque integer certificate with wide/narrow exact weights and original Float32 fallback. Same work and polling. Eight unprofiled passes plus separate untimed RGBA8 and arithmetic/FP-environment checks. No complete-game/panel/FPS claim.','passes':[],'stages':[]}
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
   pump(.05);data=b.log[start:];rows=re.findall(rb'WANTED CERTIFIED [^\r\n]*\r?\n',data)
   if len(rows)>observed:
    for row in rows[observed:]:print(row.decode().rstrip(),flush=True)
    observed=len(rows)
   if re.search(rb'WANTED CERTIFIED result=true[^\r\n]*\r?\n',data):break
  data=b.log[start:];c.require(re.search(rb'WANTED CERTIFIED result=true[^\r\n]*\r?\n',data),'native diagnostic did not complete')
  def one(prefix):
   rows=re.findall(prefix+rb'([^\r\n]*)\r?\n',data);c.require(len(rows)==1,'one summary required');return dict(re.findall(r'(\w+)=([^ ]+)',rows[0].decode()))
  report['begin']=one(rb'WANTED CERTIFIED begin ');report['result']=one(rb'WANTED CERTIFIED result=');begin=report['begin'];c.require(begin['cases']=='25'and begin['frame_bytes']=='868624','native frame geometry differs')
  seen=set()
  for raw in re.findall(rb'WANTED CERTIFIED pass=[^\r\n]*\r?\n',data):
   p=dict(re.findall(r'(\w+)=([^ ]+)',raw.decode().strip()));k=int(p['pass']);c.require(k in range(8)and k not in seen,'unexpected or duplicate pass');seen.add(k);mode=MODES[k];c.require(p['mode']==str(mode),'symmetric order differs');host=EXPECTED[mode]
   c.require(p['errors']=='0'and p['equal']=='true'and p['sha256']==host['sha256'],'native artwork hash differs')
   for key in ['fragments','shaded','rows','polls','logical_taps','mismatches','route_float','route_transparent','route_opaque']:c.require(int(p[key])==host[key],'native work differs '+key)
   c.require(p['compared']=='217156','pixel comparison differs');us=int(p['render_us']);cy=int(p['render_cycles']);c.require(0<us<15000000 and int(p['digest_us'])>0 and abs(cy-us*240)<24000,'cycle wrap or clock/timing mismatch');report['passes'].append(p)
  c.require(seen==set(range(8)),'complete eight-pass native frame set required');result=report['result'];c.require(result['all_equal']=='true','device summary disagrees');c.require(result['fcr_before']==result['fcr_after']and result['fsr_before']==result['fsr_restored'],'FP environment changed')
  report['rgba8_check']=one(rb'WANTED CERTIFIED validate ');v=report['rgba8_check'];c.require(v['rgba8_pixels']=='868624'and v['mismatches']=='0'and v['errors']=='0'and result['rgba8_equal']=='true','native pre-conversion RGBA8 check failed')
  report['selftest']=one(rb'WANTED CERTIFIED selftest ');v=report['selftest'];c.require(v['checked']=='30455'and v['mismatches']=='0'and v['environment_checks']=='4'and v['environment_errors']=='0'and result['selftest_equal']=='true','native arithmetic/FP admission test failed')
  for i,key in enumerate(['route_float','route_transparent','route_opaque']):c.require(int(v[key])==HOST[5]['routes'][i],'native selftest route differs')
  after=query();report['after']=after
  for k in ['screen','credits','auto','volume','sound','music']:c.require(before[k]==after[k],'state changed '+k)
  for k in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','store_errors','pref_accounting_errors']:c.require(after[k]=='0','native error '+k)
  c.require(b'PANIC'not in b.log,'native panic');report.update(comparison_completed=True,native_frame_pixels_match_original_shader=217156,unprofiled_passes=8,profiled_passes=0,full_game_fps_claim=False);print(json.dumps({k:report[k]for k in ['comparison_completed','native_frame_pixels_match_original_shader','unprofiled_passes','profiled_passes']}),flush=True)
 except BaseException as e:report['error']=repr(e);raise
 finally:b.close();(out/'serial.log').write_bytes(b.log);(out/'checks.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()

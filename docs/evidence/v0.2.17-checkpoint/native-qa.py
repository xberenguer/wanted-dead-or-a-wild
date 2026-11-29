"""Normal-image UI checks using real buttons/credits and matched USB identity."""
from pathlib import Path
import json,re,secrets,time,zlib,hashlib,sys
ROOT=Path(__file__).resolve().parent;BASE=ROOT.parents[1];sys.path.insert(0,str(ROOT));import install as c
u=c.u;sys.path.insert(0,str(BASE/'work'));from qa_menu_volume_v010 import Recorded
import framing
out=ROOT/'device';assert not out.exists();out.mkdir()
installed=json.loads((u.GUARD/'runs/active-v017-20261129/result.json').read_text());assert all(installed.get(k)for k in ['installed','stage_verified','active_proof_verified'])
r=installed['candidate'];assert r['version']=='0.2.17'and r['requested_features']==[]
import serial.tools.list_ports
ports=[p.device for p in serial.tools.list_ports.comports()if(p.serial_number or '').lower()=='c4:9e:7e:0c:52:58'];assert len(ports)==1
pins=json.loads((u.GUARD/'v027-baseline.json').read_text());b=Recorded(ports[0],out,pins['esptool'],pins['python'],expected_device_identity_sha256=u.DEVICE,timeout=60)
report={'passed':False,'version':'0.2.17','app_sha256':r['app_sha256'],'states':[],'frames':{},'scope':'Mapped native proof, actual startup/credit/infinite-auto controls, native frame checks. Not optical/FPS acceptance.'}
expected={'contract':u.p.CONTRACT,'offset':u.TARGET,'subtype':16,'elf_sha256':r['elf_sha256'],'table_sha256':u.p.TABLE_SHA,'xip_psram':False,'probe_error':None}
def pump(seconds):
 end=time.monotonic()+seconds
 while time.monotonic()<end:b.log.extend(b.serial.read(16384))
def boot():
 cap=b.boot_capability(secrets.token_hex(16));assert all(cap.get(k)==v for k,v in expected.items());nonce=secrets.token_bytes(16);proof=b.request_proof(framing.encode(nonce));assert proof.get('nonce')==nonce.hex()and all(proof.get(k)==v for k,v in expected.items());return proof
def query(keys=b'', volume=None):
 assert set(keys)<=set(b'slhR');start=len(b.log);b.serial.write(keys+b'?');b.serial.flush();end=time.monotonic()+8
 while time.monotonic()<end:
  pump(.03);rows=re.findall(rb'WANTED ms=[^\r\n]+pipeline=dual-core Rust',b.log[start:])
  if rows:
   state=dict(re.findall(r'(\w+)=([^ ]+)',rows[-1].decode()));assert b'PANIC'not in b.log
   for k in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','bg_load_errors','store_errors','pref_accounting_errors']:assert state[k]=='0',(k,state)
   prefs=installed['actual_preferences'];assert int(state['volume'])==(prefs['volume_percent'] if volume is None else volume) and(state['sound']=='true')==prefs['sound']and(state['music']=='true')==prefs['music']
   report['states'].append(state);return state
 raise AssertionError('state timeout')
def frame(name):
 pump(.3);b.serial.write(b'f');b.serial.flush();buf=bytearray();prefix=None;marker=b'WANTED_FRAME 466 466 RGB565LE\n';size=466*466*2;end=time.monotonic()+30
 while time.monotonic()<end:
  buf.extend(b.serial.read(16384))
  if prefix is None:
   at=buf.find(marker)
   if at>=0:prefix=bytes(buf[:at]);del buf[:at+len(marker)]
  if prefix is not None and len(buf)>=size:break
 assert prefix is not None and len(buf)>=size,'complete pinned frame';raw=bytes(buf[:size]);b.log.extend(prefix);b.log.extend(buf[size:]);crc=re.findall(rb'crc32=([0-9a-f]{8})',prefix);assert crc and zlib.crc32(raw)==int(crc[-1],16)
 (out/(name+'.rgb565')).write_bytes(raw);report['frames'][name]={'sha256':hashlib.sha256(raw).hexdigest(),'crc32':crc[-1].decode()};return raw
def icon(raw):return b''.join(raw[(y*466+333)*2:(y*466+357)*2]for y in range(400,428))
try:
 report['proof']=boot();assert b'WANTED RNG primitive_self_test=Ok(())'in b.log
 s=query();assert(s['screen'],s['credits'],s['auto'])==('Splash','0','0');overview=frame('overview');assert hashlib.sha256(overview).hexdigest()==hashlib.sha256((BASE/'work/hud-row/overview-native-expected.rgb565').read_bytes()).hexdigest()
 assert re.search(rb'WANTED LOADER source=1.75.1 complete_bytes=(\d+) total_bytes=\1 copy_ms=\d+ amp_muted=true',b.log)
 s=query(b's');assert(s['screen'],s['credits'],s['auto'])==('Game','0','0');idle=frame('reels-zero');off=icon(idle);assert off==(BASE/'work/hud-row/icon-off-expected.rgb565').read_bytes()
 s=query(b'h');assert s['screen']=='Menu';frame('menu-version')
 query(b'l'*((11-int(s['selected']))%16));s=query(b's');assert s['screen']=='Volume';frame('volume-ten')
 s=query(b'l',volume=9);assert s['volume']=='9';s=query(b's');assert s['volume']=='10'
 query(b'h');query(b'h')
 s=query(b's');assert s['screen']=='Credits'and s['credits']=='0';frame('credits-zero')
 query(b's');frame('credits-first-increment');query(b'l'*6);s=query(b's');assert s['screen']=='Game'and s['credits']=='100000'
 for index,name in [(2,'train'),(3,'duel'),(4,'dead')]:
  s=query(b'h');query(b'l'*((index-int(s['selected']))%16));s=query(b's');assert s['screen']=='Confirm';frame('buy-'+name);query(b'h');query(b'h')
 s=query(b'R');assert s['auto']=='65535';on=icon(frame('autoplay-base'));assert on!=off and on==(BASE/'work/hud-row/icon-on-expected.rgb565').read_bytes()
 s=query(b'R');assert s['auto']=='0';assert icon(frame('autoplay-stopped'))==off
 # Wait for the already-started paid round to settle without another spin.
 end=time.monotonic()+180
 while time.monotonic()<end:
  s=query()
  if s['mode']=='Base'and s['phase']=='Ready':break
  if s['phase']in ['Intro','Summary']or(s['mode']!='Base'and s['phase']=='Ready'):query(b's')
  pump(.2)
 assert s['mode']=='Base'and s['phase']=='Ready'
 s=query(b'h');assert s['screen']=='Menu';query(b'l'*((3-int(s['selected']))%16));query(b's');query(b's');s=query(b's');assert s['mode']=='Duel'and s['phase']=='Intro'
 frame('duel-intro');query(b'R');end=time.monotonic()+15
 while time.monotonic()<end:
  pump(.15);s=query()
  if s['mode']=='Duel'and s['phase']!='Intro':break
 assert s['auto']=='65535'and s['mode']=='Duel';assert icon(frame('autoplay-free-spins'))==on
 query(b'R')
 b.close();report['fresh_restart_proof']=boot();s=query();assert(s['screen'],s['credits'],s['auto'])==('Splash','0','0');s=query(b's');assert(s['screen'],s['credits'],s['auto'])==('Game','0','0');report['final']=s;report['passed']=True
 print(json.dumps({'passed':True,'version':'0.2.17','final':'zero-credit reels; saved audio unchanged'}),flush=True)
except BaseException as e:report['error']=repr(e);raise
finally:b.close();(out/'serial.log').write_bytes(b.log);(out/'checks.json').write_text(json.dumps(report,indent=2)+'\n')

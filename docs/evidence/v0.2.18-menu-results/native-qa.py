"""Final normal18 public-button menu, genuine feature result and continuation QA."""
from pathlib import Path
import sys,json,re,time,secrets,hashlib,zlib,subprocess
ROOT=Path(__file__).resolve().parent;BASE=ROOT.parents[1];sys.path.insert(0,str(ROOT));import install as c
u=c.u;sys.path.insert(0,str(BASE/'work'));from qa_menu_volume_v010 import Recorded
import framing,serial.tools.list_ports
out=ROOT/'device';assert not out.exists();out.mkdir();installed=json.loads((u.GUARD/'runs/active-v018-20261129/result.json').read_text());assert all(installed[k]for k in ['installed','stage_verified','active_proof_verified']);r=installed['candidate'];assert r['version']=='0.2.18'and r['requested_features']==[]
ports=[p.device for p in serial.tools.list_ports.comports()if(p.serial_number or '').lower()=='c4:9e:7e:0c:52:58'];assert len(ports)==1;pins=json.loads((u.GUARD/'v027-baseline.json').read_text());b=Recorded(ports[0],out,pins['esptool'],pins['python'],expected_device_identity_sha256=u.DEVICE,timeout=60)
report={'passed':False,'version':'0.2.18','app_sha256':r['app_sha256'],'states':[],'frames':{},'cases':[],'scope':'Actual public-button navigation and feature purchases; whole native result frames versus independently parameterized host renderer. Not original GPU/optical/audio acceptance or sustainedFPS.'};expected={'contract':u.p.CONTRACT,'offset':u.TARGET,'subtype':16,'elf_sha256':r['elf_sha256'],'table_sha256':u.p.TABLE_SHA,'xip_psram':False,'probe_error':None}
original=None
def pump(seconds):
 end=time.monotonic()+seconds
 while time.monotonic()<end:b.log.extend(b.serial.read(16384))
def query(keys=b''):
 assert set(keys)<=set(b'slhR');start=len(b.log);b.serial.write(keys+b'?');b.serial.flush();end=time.monotonic()+8
 while time.monotonic()<end:
  pump(.025);rows=re.findall(rb'WANTED ms=[^\r\n]+pipeline=dual-core Rust',b.log[start:]);owner=re.findall(rb'WANTED REELS usable=(true|false) faults=(\d+) last_error=([^\r\n]+)',b.log[start:]);rng=re.findall(rb'WANTED RNG algorithm=AES256-CTR-DRBG entropy_captures=(\d+) fault=([^ ]+) diagnostics=(true|false)',b.log[start:])
  if rows and owner and rng:
   s=dict(re.findall(r'(\w+)=([^ ]+)',rows[-1].decode()));assert owner[-1]==(b'true',b'0',b'None')and rng[-1][1:]==(b'None',b'false');s['entropy_captures']=int(rng[-1][0])
   for k in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','bg_load_errors','store_errors','pref_accounting_errors']:assert s[k]=='0',(k,s)
   assert b'PANIC'not in b.log;report['states'].append(s);return s
 raise AssertionError('fresh status timeout')
def boot():
 cap=b.boot_capability(secrets.token_hex(16));assert all(cap.get(k)==v for k,v in expected.items());n=secrets.token_bytes(16);p=b.request_proof(framing.encode(n));assert p.get('nonce')==n.hex()and all(p.get(k)==v for k,v in expected.items());report.setdefault('proofs',[]).append(p);s=query();assert(s['screen'],s['credits'],s['auto'])==('Splash','0','0');return s
def frame(name):
 pump(.3);b.serial.write(b'f');b.serial.flush();buf=bytearray();prefix=None;marker=b'WANTED_FRAME 466 466 RGB565LE\n';size=466*466*2;end=time.monotonic()+35
 while time.monotonic()<end:
  buf.extend(b.serial.read(16384))
  if prefix is None:
   at=buf.find(marker)
   if at>=0:prefix=bytes(buf[:at]);del buf[:at+len(marker)]
  if prefix is not None and len(buf)>=size:break
 assert prefix is not None and len(buf)>=size,'complete snapshot';raw=bytes(buf[:size]);b.log.extend(prefix);b.log.extend(buf[size:]);crc=re.findall(rb'crc32=([0-9a-f]{8})',prefix);assert crc and zlib.crc32(raw)==int(crc[-1],16);(out/(name+'.rgb565')).write_bytes(raw);report['frames'][name]={'sha256':hashlib.sha256(raw).hexdigest(),'crc32':crc[-1].decode()};return raw
def root_menu():
 s=query(b'h');assert(s['screen'],s['selected'],s['auto'])==('MainMenu','0','0');return s
def settings():
 s=query()
 if s['screen']=='Menu':return s
 assert s['screen']in ['Game','Splash'];root_menu();query(b'lll');s=query(b's');assert(s['screen'],s['selected'])==('Menu','11');return s
def audio(sound,music):
 s=settings();assert s['selected']=='11';s=query(b'l');assert s['selected']=='9'
 if(s['sound']=='true')!=sound:s=query(b's')
 s=query(b'l');assert s['selected']=='10'
 if(s['music']=='true')!=music:s=query(b's')
 query(b'h');query(b'h');return query()
try:
 s=boot();original={k:s[k]for k in ['volume','sound','music']};report['initial_audio']=original
 raw=frame('overview');assert raw==(BASE/'work/hud-row/overview-native-expected.rgb565').read_bytes();query(b's');frame('reels-zero');query(b's');frame('credits-zero');query(b's');frame('credits-first-increment');query(b'h')
 root_menu();frame('main-menu-first');query(b'lll');frame('main-menu-settings');s=query(b's');assert(s['screen'],s['selected'])==('Menu','11');frame('settings-first');s=query(b's');assert s['screen']=='Volume';frame('volume');query(b'h');query(b'h');query(b'h');root_menu();assert query()['selected']=='0';frame('main-menu-reopened');query(b'h')
 # Mute booleans temporarily rather than quantizing a saved non-grid volume.
 audio(False,False)
 for index,mode,price in [(0,'Train',80),(1,'Duel',200),(2,'Collect',400)]:
  s=boot();assert s['sound']=='false'and s['music']=='false'and s['volume']==original['volume'];s=query(b'ssssssslllllls');assert s['screen']=='Game'and s['credits']=='500000';stake=int(s['bet']);root_menu();query(b'l'*index);s=query(b's');assert s['screen']=='Confirm'and s['credits']=='500000';frame('buy-'+mode.lower());query(b's');s=query(b's');assert s['mode']==mode and s['phase']=='Intro'and int(s['credits'])==500000-stake*price;query(b'R');last=None;count=0;end=time.monotonic()+360
  while time.monotonic()<end:
   s=query();identity=(s['mode'],s['phase'])
   if s['phase']=='Spin'and identity!=last:count+=1
   last=identity;assert s['auto']=='65535'
   if s['phase']=='Summary':break
   pump(.025)
  assert s['phase']=='Summary',mode;s=query(b'R');assert s['auto']=='0';total=int(s['credits'])-(500000-stake*price);assert total>=0 and count>0;pump(2.4);raw=frame('result-'+mode.lower())
  ref=out/('expected-'+mode.lower()+'.rgb565');subprocess.run([str(ROOT/'preview-build/release/wanted-menu-result-preview'),'--reference',s['mode'],str(total),str(count),str(ref)],check=True);assert raw==ref.read_bytes(),('result whole-frame parity',mode,total,count)
  case={'mode':mode,'stake_minor':stake,'buy_minor':stake*price,'observed_free_spin_starts':count,'complete_round_total_minor':total,'all_217156_result_pixels_match_host':True,'native_result_sha256':hashlib.sha256(raw).hexdigest()};query(b'R');end=time.monotonic()+20
  while time.monotonic()<end:
   s=query()
   if s['mode']=='Base'and s['phase']=='Spin':break
   assert s['auto']=='65535';pump(.05)
  assert s['mode']=='Base'and s['phase']=='Spin'and s['auto']=='65535';query(b'R');case['infinite_auto_resumes_next_paid_base_spin']=True;report['cases'].append(case);print(json.dumps(case),flush=True)
 report['passed']=True
except BaseException as e:report['error']=repr(e);raise
finally:
 try:
  if original is not None:
   boot();audio(original['sound']=='true',original['music']=='true');s=boot();assert all(s[k]==original[k]for k in original)
   handoff=ROOT/'handoff-volume.json'
   if handoff.exists():
    target=json.loads(handoff.read_text())['volume'];assert target in [1,10,100];settings();s=query(b's');assert s['screen']=='Volume'
    for _ in range(30):
     current=int(s['volume'])
     if current==target:break
     s=query(b'l'if current>target else b's')
    assert int(s['volume'])==target;report['user_requested_handoff_volume']=target;frame('volume');query(b'h');frame('settings-first');query(b'h');query(b'h');s=boot();assert int(s['volume'])==target
   s=query(b's');assert(s['screen'],s['credits'],s['auto'])==('Game','0','0');report['final']=s;report['audio_preferences_restored']=True
 except BaseException as e:report['restore_error']=repr(e);report['passed']=False
 b.close();(out/'serial.log').write_bytes(b.log);(out/'checks.json').write_text(json.dumps(report,indent=2)+'\n')
assert report['passed']and report['audio_preferences_restored'];print(json.dumps({'passed':True,'version':'0.2.18','cases':len(report['cases']),'final_screen':'Game','volume':report['final']['volume']}),flush=True)

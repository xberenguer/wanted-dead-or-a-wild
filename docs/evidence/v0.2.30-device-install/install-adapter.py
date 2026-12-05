from pathlib import Path
import sys,json,hashlib,struct,datetime,secrets,time,re
B=Path(__file__).resolve().parents[2];R=B/'outputs/wanted-round';G=B/'work/ota0-staging-planner';O=G/'runs/install-v030-20261205';sys.path.insert(0,str(G))
from live_backend import LiveBackend
import planner as p,security,protocol,framing
sha=lambda b:hashlib.sha256(b).hexdigest()
pre=json.loads((O/'preflight.json').read_text());assert pre['preflight_passed'] and not pre['programming_attempted'];old=(O/pre['backup']['file']).read_bytes();assert len(old)==0x2000000 and sha(old)==pre['backup']['sha256']
cur=json.loads((R/'release/current.json').read_text());app=(R/'release'/cur['firmware']['filename']).read_bytes();assert cur['version']=='0.2.30' and sha(app)=='b37aafd5854ef7b5eb1ae8f340e54cbfebdbe2d7fd99f4a3d866c09805815638';assert p.image(app)==pre['candidate']
length=(max(len(app),pre['old_app']['bytes'])+65535)//65536*65536;assert 0<length<=p.TARGET_END-p.TARGET;envelope=app+b'\xff'*(length-len(app));prior=old[p.TARGET:p.TARGET+length];selector=old[p.SELECTOR:p.SELECTOR+8192];wanted_selector=selector
if p.selected(selector)!=0:
 valid=[]
 for i in [0,4096]:
  row=selector[i:i+32];seq,state,crc=struct.unpack_from('<I',row)[0],struct.unpack_from('<I',row,24)[0],struct.unpack_from('<I',row,28)[0]
  import zlib
  if seq!=0xffffffff and state not in [3,4] and crc==zlib.crc32(row[:4],0xffffffff):valid.append(seq)
 seq=max(valid,default=0)+1
 if seq%2==0:seq+=1
 assert seq<0xffffffff;wanted_selector=selector[:4096]+p.selector_record(seq)+b'\xff'*(4096-32);assert p.selected(wanted_selector)==0
plan={'version':'0.2.30','candidate_sha256':sha(app),'app_offset':hex(p.TARGET),'envelope_bytes':length,'envelope_sha256':sha(envelope),'old_envelope_sha256':sha(prior),'selector_change':wanted_selector!=selector,'backup_sha256':sha(old),'asset_preflight_verified':all(x['matches_release']for x in pre['assets'].values()),'write_scope':'OTA0 app envelope; selector sector1 only if OTA0 was not selected. No asset/journal/NVS/factory/rollback writes.'};(O/'install-plan.json').write_text(json.dumps(plan,indent=2)+'\n');(O/'restore-app-envelope.bin').write_bytes(prior)
class Captured(LiveBackend):
 def __init__(self,*args,**kw):super().__init__(*args,**kw);self.log=bytearray()
 def _object(self,prefix):
  deadline=time.monotonic()+self.timeout;count=0
  while time.monotonic()<deadline:
   chunk=self.serial.read(16384);self.log.extend(chunk);self.buffer.extend(chunk);count+=len(chunk);assert count<=262144
   while b'\n' in self.buffer:
    row,_,tail=self.buffer.partition(b'\n');self.buffer=bytearray(tail);v=protocol.decode_line(row,prefix)
    if v is not None:return v
   assert len(self.buffer)<=65536
  raise RuntimeError('Fresh native boot/proof timed out')
 def state(self):
  start=len(self.log);self.serial.write(b'?');self.serial.flush();deadline=time.monotonic()+8
  while time.monotonic()<deadline:
   self.log.extend(self.serial.read(16384));data=self.log[start:];rows=re.findall(rb'WANTED ms=[^\r\n]+pipeline=dual-core Rust',data);owners=re.findall(rb'WANTED REELS usable=(true|false) faults=(\d+) last_error=([^\r\n]+)',data)
   if rows and owners:
    state=dict(re.findall(r'(\w+)=([^ ]+)',rows[-1].decode()));assert owners[-1]==(b'true',b'0',b'None');assert b'PANIC'not in self.log
    for key in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','bg_load_errors','store_errors','pref_accounting_errors']:assert state[key]=='0',(key,state[key])
    assert (state['screen'],state['mode'],state['phase'],state['credits'],state['remaining'],state['auto'])==('Splash','Base','Ready','0','0','0');return state
  raise RuntimeError('Fresh native state timed out')
pins=json.loads((G/'v027-baseline.json').read_text());b=Captured('/dev/cu.usbmodem1101',O,pins['esptool'],pins['python'],expected_device_identity_sha256=pre['device']['device_identity_sha256'],timeout=60)
report={'version':'0.2.30','time_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'installed':False,'programming_attempted':False,'readback_verified':False,'selector_verified':False,'journal_preserved_before_boot':False,'fresh_boots':[],'rollback_attempted':False,'rollback_verified':False,'full_physical_acceptance':False,'scope':'Normal published image installed/readback and two fresh mapped-ELF/nonce boots. Not complete gameplay/FPS/audio/optical acceptance.'}
def save():
 (O/'install.json').write_text(json.dumps(report,indent=2)+'\n');(O/'native-boot.log').write_bytes(b.log)
try:
 assert b.identify_halted()==pre['device'];sec=b.security_observation();assert sec==pre['security'];security.validate(sec,0,0)
 assert b.read(0x8000,4096)==old[0x8000:0x9000];assert b.read(p.SELECTOR,8192)==selector;assert b.read(0xd60000,65536)==old[0xd60000:0xd70000];assert b.read(p.TARGET,length)==prior
 print('Verified same unchanged target, selector, partition table and save journal. Programming app.',flush=True);report['programming_attempted']=True;save();b.write_region(p.TARGET,envelope,'install-v030-app');rb=b.read(p.TARGET,length);assert rb==envelope;report['readback_verified']=True;report['app_sha256']=sha(rb[:len(app)]);report['envelope_sha256']=sha(rb);(O/'app-readback.bin').write_bytes(rb)
 if wanted_selector!=selector:b.write_region(p.SELECTOR+4096,wanted_selector[4096:],'select-v030-ota0')
 assert b.read(p.SELECTOR,8192)==wanted_selector;report['selector_verified']=True;assert b.read(0xd60000,65536)==old[0xd60000:0xd70000];report['journal_preserved_before_boot']=True;assert b.read(0x8000,4096)==old[0x8000:0x9000]
 print('App envelope readback matches; journal and partition table preserved. Checking boots.',flush=True)
 expected={'contract':p.CONTRACT,'offset':p.TARGET,'subtype':16,'elf_sha256':cur['firmware']['elf_sha256'],'table_sha256':p.TABLE_SHA,'xip_psram':False,'probe_error':None}
 for i in range(2):
  start=len(b.log);cap=b.boot_capability(secrets.token_hex(16));assert all(cap.get(k)==v for k,v in expected.items()),cap;n=secrets.token_bytes(16);proof=b.request_proof(framing.encode(n));assert proof.get('nonce')==n.hex() and all(proof.get(k)==v for k,v in expected.items()),proof;state=b.state();boot=bytes(b.log[start:]);assert b'WANTED SESSION fresh=true' in boot and b'credits=0 history=0' in boot;assert b'primitive_self_test=Ok(())' in boot;report['fresh_boots'].append({'capability':cap,'proof':proof,'state':state,'fresh_session_zero_credit_history':True,'native_crypto_self_test_passed':True});print('Fresh boot '+str(i+1)+' verified: credits0, history0, autoplayoff, no free spins.',flush=True);save()
 report['installed']=True
except BaseException as error:
 report['error']=repr(error);save()
 if report['programming_attempted'] and not b.writer_uncertain:
  report['rollback_attempted']=True;save();b.write_region(p.TARGET,prior,'restore-old-app');assert b.read(p.TARGET,length)==prior
  if wanted_selector!=selector:b.write_region(p.SELECTOR+4096,selector[4096:],'restore-old-selector')
  assert b.read(p.SELECTOR,8192)==selector;report['rollback_verified']=True;save()
  try:b.boot_capability(secrets.token_hex(16))
  except BaseException as e:report['rollback_boot_note']=repr(e)
 raise
finally:save();b.close()

#!/usr/bin/env python3
"""Losslessly pack the previously source-projected feature scenery/cabinets."""
from pathlib import Path
import argparse,hashlib,json,struct
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
def build():
 source=ROOT/'assets/result-layers/source';blob=bytearray(32+3*32);rows=[]
 old=json.loads((source/'projection.json').read_text())
 for index,name in enumerate(['train','duel','dead']):
  bg=Image.open(source/(name+'-background.png')).convert('RGB');cab=Image.open(source/(name+'-cabinet.png')).convert('RGBA');assert bg.size==(466,466)
  raw=cab.tobytes();colors=sorted(set(cab.get_flattened_data()));assert len(colors)<=65536;palette={color:i for i,color in enumerate(colors)}
  entry=next(e for e in old['entries']if e['mode']==name and e['layer']=='cabinet');x,y=entry['origin'];assert cab.size==(entry['w'],entry['h'])
  assert hashlib.sha256(raw).hexdigest()==entry['raw_sha256'];assert hashlib.sha256(bg.tobytes()).hexdigest()==next(e['raw_sha256']for e in old['entries']if e['mode']==name and e['layer']=='background')
  bg_at=len(blob);blob+=bg.tobytes();indices_at=len(blob)
  for pixel in cab.get_flattened_data():blob+=struct.pack('<H',palette[pixel])
  palette_at=len(blob);blob+=bytes(c for pixel in colors for c in pixel)
  struct.pack_into('<IIIIHHHHII',blob,32+index*32,bg_at,indices_at,palette_at,len(colors),x,y,cab.width,cab.height,len(raw),0)
  rows.append({'mode':name,'background_offset':bg_at,'indices_offset':indices_at,'palette_offset':palette_at,'colors':len(colors),'origin':[x,y],'size':list(cab.size),'background_sha256':hashlib.sha256(bg.tobytes()).hexdigest(),'cabinet_sha256':hashlib.sha256(raw).hexdigest()})
 struct.pack_into('<8sIIIIII',blob,0,b'WNRESBG1',1,466,3,len(blob),32,0)
 return bytes(blob),rows
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args();blob,rows=build();dest=ROOT/'assets/result-layers/layers.bin'
 if a.check:assert dest.read_bytes()==blob
 else:dest.write_bytes(blob)
 metadata={'format':'WNRESBG1','bytes':len(blob),'sha256':hashlib.sha256(blob).hexdigest(),'storage':'RGB888 scenery; lossless RGBA8888 palette indexed byu16. No quantization or extra runtime framebuffer.','entries':rows}
 report=dest.with_name('manifest.json')
 if a.check:assert json.loads(report.read_text())==metadata
 else:report.write_text(json.dumps(metadata,indent=2)+'\n')
 print(json.dumps({'bytes':len(blob),'sha256':metadata['sha256'],'check':a.check}))

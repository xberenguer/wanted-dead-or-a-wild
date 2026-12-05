"""Developer-only generation via Pillow's independent C alpha compositor."""
from pathlib import Path
from PIL import Image
import json,struct,zlib
R=Path(__file__).resolve().parents[3];P=R/'assets/result-layers/source';projection=json.loads((P/'projection.json').read_text());rows=['mode\talpha\tcrc32']
for name in ['train','duel','dead']:
 bg=Image.open(P/(name+'-background.png')).convert('RGBA');cab=Image.open(P/(name+'-cabinet.png')).convert('RGBA');x,y=next(e['origin']for e in projection['entries']if e['mode']==name and e['layer']=='cabinet')
 for a in [255,254,230,204,128,51,1,0]:
  out=bg.copy();scaled=cab.copy();scaled.putalpha(cab.getchannel('A').point([(i*a+127)//255 for i in range(256)]));out.alpha_composite(scaled,(x,y));raw=bytearray()
  for r,g,b,_ in out.get_flattened_data():raw+=struct.pack('<H',((r>>3)<<11)|((g>>2)<<5)|(b>>3))
  rows.append(f'{name}\t{a}\t{zlib.crc32(raw):08x}')
 p=Path(__file__).with_name('pixels.tsv')
assert not p.exists();p.write_text('\n'.join(rows)+'\n');print('24 full466x466 Pillow alpha-composition goldens written')

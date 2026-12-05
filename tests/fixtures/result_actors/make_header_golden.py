"""Freeze source scenery in the old logo-protection region, using native565 dim."""
from pathlib import Path
from PIL import Image
import hashlib,json,struct
R=Path(__file__).resolve().parents[3];out=Path(__file__).with_name('header-scenery-only.rgb565');assert not out.exists();data=bytearray()
for name in ['train','duel','dead']:
 im=Image.open(R/'assets/result-layers/source'/(name+'-background.png')).convert('RGB')
 for y in range(20,103):
  for x in range(150,316):
   r,g,b=im.getpixel((x,y));p=((r>>3)<<11)|((g>>2)<<5)|(b>>3);p=(((p>>11)*65//100)<<11)|((((p>>5)&63)*65//100)<<5)|((p&31)*65//100);data+=struct.pack('<H',p)
out.write_bytes(data);out.with_suffix('.json').write_text(json.dumps({'source':'Pillow projected original scenery; native RGB565 conversion then65% scene RGB dim. No Rust output.','modes':['train','duel','dead'],'rect':[150,20,166,83],'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()},indent=2)+'\n');print('Independent scenery-only protected header bytes',len(data))

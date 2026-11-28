"""Independent byte decoders + projection inversion, no Rust output/libraries."""
from pathlib import Path
import argparse,hashlib,json,struct
ROOT=Path(__file__).resolve().parents[3];HERE=Path(__file__).resolve().parent

def lz4(data,dictionary):
 out=bytearray(dictionary);start=len(out);at=0
 def extended(n):
  nonlocal at
  if n==15:
   while True:
    v=data[at];at+=1;n+=v
    if v!=255:break
  return n
 while at<len(data):
  token=data[at];at+=1;n=extended(token>>4);out.extend(data[at:at+n]);at+=n
  if at==len(data):break
  offset=struct.unpack_from('<H',data,at)[0];at+=2;assert 0<offset<=len(out)
  n=extended(token&15)+4
  for _ in range(n):out.append(out[-offset])
 assert at==len(data);return bytes(out[start:])

def sticky_images():
 b=(ROOT/'assets/winfx/sticky.bin').read_bytes();assert b[:8]==b'WAUTHFX1'
 count=struct.unpack_from('<H',b,22)[0];doff,dlen=struct.unpack_from('<II',b,28);dictionary=b[doff:doff+dlen];images=[]
 for i in range(count):
  off,n,decoded=struct.unpack_from('<III',b,64+i*12);r=lz4(b[off:off+n],dictionary);assert len(r)==decoded
  out=bytearray(96*96*3);at=0
  for y in range(96):
   x=0
   while x<96:
    token=r[at];at+=1;n=(token&127)+1;assert x+n<=96
    if token<128:out[(y*96+x)*3:(y*96+x+n)*3]=r[at:at+n*3];at+=n*3
    x+=n
  assert at==len(r);images.append(bytes(out))
 assert len(images)==25;return images

def regular_images():
 blob=(ROOT/'assets/win-animations.bin').read_bytes();meta=json.loads((ROOT/'assets/symbol-projection.json').read_text());out={}
 for clip in meta['clips']:
  palette=struct.unpack_from('<256H',blob,clip['palette_offset']);frames=[]
  for f in clip['frames']:
   b=blob[f['offset']:f['offset']+f['bytes']];at=0;words=[]
   for y in range(96):
    x=0
    while x<96:
     control=b[at];at+=1;n=(control&127)+1;assert x+n<=96
     if control>=128:words.extend([0xf81f]*n)
     else:words.extend(palette[v]for v in b[at:at+n]);at+=n
     x+=n
   assert at==len(b);frames.append(struct.pack('<9216H',*words))
  out[clip['name']]=frames
 return out

def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--write',action='store_true');ap.add_argument('--write-partial',action='store_true');args=ap.parse_args()
 a=json.loads((ROOT/'tests/fixtures/symbol_uv/atlas.json').read_text());layout=json.loads((ROOT/'assets/round-layout.json').read_text());sx=layout['cell_pitch'][0]/(512*.55);sy=layout['cell_pitch'][1]/(512*.5)
 base=(ROOT/'assets/wanted-assets.bin').read_bytes();manifest=json.loads((ROOT/'assets/manifest.json').read_text());extra=(ROOT/'assets/static-extra.bin').read_bytes();regular=regular_images();sticky=sticky_images();rows=[];opaque=0;partial=0
 for ordinal,r in enumerate(a['regions']):
  if ordinal<21:
   if ordinal<=16:
    _,off,w,h=manifest['images'][5+ordinal];assert(w,h)==(64,64);pixels=base[off:off+8192]
   else:pixels=extra[(ordinal-17)*8192:(ordinal-16)*8192]
   side=64;alpha=False
  elif r['atlas']=='wild_sticky':pixels=sticky[r['index']];side=96;alpha=True
  else:pixels=regular[r['atlas']][r['index']];side=96;alpha=False
  for y in [0,side//3,side//2,side-1]:
   for x in [0,side//3,side//2,side-1]:
    px=x+.5;py=y+.5;original=[r['original'][0]/2+(px-side/2)/sx,r['original'][1]/2+(py-side/2)/sy];aw,ah=a['atlases'][r['atlas']]['size'];offset=[r['offset'][0],r['original'][1]-r['size'][1]-r['offset'][1]]
    u=(r['xy'][0]+original[0]-offset[0])/aw;v=(r['xy'][1]+original[1]-offset[1])/ah
    index=y*side+x;word=struct.unpack_from('<H',pixels,index*(3 if alpha else 2))[0];al=pixels[index*3+2]if alpha else(0 if word==0xf81f else 255)
    if not alpha and word==0xf81f:word=0
    opaque+=al>0;partial+=0<al<255
    rows.append('\t'.join(map(str,[r['key'],u,v,px,py,word,al])))
 text='\n'.join(rows)+'\n';p=HERE/'samples.tsv'
 if args.write:assert not p.exists();p.write_text(text)
 else:assert p.read_text()==text,'Native art sample drift'
 partial_rows=[]
 for r in (r for r in a['regions']if r['atlas']=='wild_sticky'):
  pixels=sticky[r['index']];positions=[i for i,alpha in enumerate(pixels[2::3])if 0<alpha<255];assert positions
  for i in [positions[0],positions[len(positions)//2],positions[-1]]:
   x=i%96;y=i//96;px=x+.5;py=y+.5;original=[175+(px-48)/sx,175+(py-48)/sy];aw,ah=a['atlases'][r['atlas']]['size'];offset=[r['offset'][0],350-r['size'][1]-r['offset'][1]];u=(r['xy'][0]+original[0]-offset[0])/aw;v=(r['xy'][1]+original[1]-offset[1])/ah;word=struct.unpack_from('<H',pixels,i*3)[0];alpha=pixels[i*3+2];partial_rows.append('\t'.join(map(str,[r['key'],u,v,px,py,word,alpha])))
 partial_text='\n'.join(partial_rows)+'\n';p=HERE/'partial.tsv'
 if args.write or args.write_partial:assert not p.exists();p.write_text(partial_text)
 else:assert p.read_text()==partial_text,'Partial-alpha sample drift'
 print(json.dumps({'images':629,'samples':len(rows),'nonzero_alpha':opaque,'partial_alpha_samples':len(partial_rows),'sha256':hashlib.sha256(text.encode()).hexdigest()}))
if __name__=='__main__':main()

#!/usr/bin/env python3
"""Append pinned original wild/feature clips; preserve every legacy frame byte.
Run with the downloaded/transcoded reference directory from this checkpoint.
No network calls. Default compares outputs; --write adopts regenerated outputs.
"""
from pathlib import Path
import argparse,hashlib,json,struct,zlib
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
BASE_BYTES=675864
BASE_SHA='f2be0079f7f04543cc3a541bab42407303dc73944370814af5ad091f744ea746'
SOURCE={
 'wild':('0c7ad0417331143c39f8d229f8ca8d462674774113707630334af0c788c6ecdb','e20603d4909a13357721f8284826461768a1dc3530b37fe907948e4ddb752c67'),
 'fs_train':('6f267ebb51aba3da13c19dec055ca0f309914cd7a16cd3abd2e7fe732f8d6197','1e75b6c82c1f6974d640c32df4f7095722f029d9157b63171c9e0fb29799850f'),
 'fs_duel':('cf0e97c8da258189ff2ad9db9f2dd93cdd063a0ce711bb274f72d0ab52103b63','1e0c79bf3f72a02c63236e280291d9538fda0126a5ffb2066c650123f6158049'),
 'fs_dead':('7e9ddde43ac99aa28b92b512ffdff081481f0f9f9fb7554f630f10dc3b7c7cf8','1ab928d0192a337aa17e8df3d4ca5a02b1188b650719292f1ff3816d30ebe07c')}
LEGACY=[f'low_{i}'for i in range(1,6)]+[f'high_{i}'for i in range(1,6)]
def regions(path):
 out=[];current=None
 for line in path.read_text().splitlines():
  if not line.strip():continue
  if line[0].isspace() and current is not None:
   k,v=line.strip().split(':',1);current[k]=v.strip()
  elif ':'not in line and not line.endswith('.png'):
   current={'name':line.strip()};out.append(current)
 return sorted(out,key=lambda r:int(r['index']))
def original(sheet,r):
 xy=lambda k:tuple(map(int,r[k].split(',')))
 x,y=xy('xy');w,h=xy('size');ow,oh=xy('orig');ox,oy=xy('offset');assert(ow,oh)==(350,350)
 patch=sheet.crop((x,y,x+(h if r['rotate']=='true'else w),y+(w if r['rotate']=='true'else h)))
 if r['rotate']=='true':patch=patch.transpose(Image.Transpose.ROTATE_90)
 im=Image.new('RGBA',(ow,oh));im.alpha_composite(patch,(ox,oh-oy-h));return im
def project(im,sx,sy):
 return im.transform((384,384),Image.Transform.AFFINE,(1/(sx*4),0,175-96/(2*sx),0,1/(sy*4),175-96/(2*sy)),Image.Resampling.BICUBIC).resize((96,96),Image.Resampling.LANCZOS)
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('reference',type=Path);ap.add_argument('--write',action='store_true');args=ap.parse_args();ref=args.reference.resolve()
 meta=json.loads((ROOT/'assets/symbol-projection.json').read_text());sx,sy=meta['source_pixel_projection'];blob=bytearray((ROOT/'assets/win-animations.bin').read_bytes()[:BASE_BYTES]);struct.pack_into('<I',blob,8,BASE_BYTES);assert hashlib.sha256(blob).hexdigest()==BASE_SHA
 clips=[c for c in meta['clips']if c['name']in LEGACY];assert len(clips)==10;golden=[];sources=[]
 for name,hashes in SOURCE.items():
  for ext,expected in zip(['atlas','ktx2'],hashes):assert hashlib.sha256((ref/(name+'.'+ext)).read_bytes()).hexdigest()==expected,(name,ext)
  info=json.loads((ref/(name+'.info.json')).read_text());assert(info['width'],info['height'],info['bytes'])==(2048,2048,16777216)
  rgba=(ref/(name+'.rgba')).read_bytes();assert len(rgba)==info['bytes'];sheet=Image.frombytes('RGBA',(2048,2048),rgba);records=regions(ref/(name+'.atlas'));assert[int(r['index'])for r in records]==list(range(42))
  frames=[project(original(sheet,r),sx,sy)for r in records];atlas=Image.new('RGB',(96,96*len(frames)))
  for i,im in enumerate(frames):
   rgb=im.convert('RGB');rgb.putdata([p[:3]if p[3]>=90 else(0,0,0)for p in im.get_flattened_data()]);atlas.paste(rgb,(0,i*96))
  q=atlas.quantize(colors=255,method=Image.Quantize.MEDIANCUT);pal=q.getpalette();palette=[0xf81f]
  for i in range(255):
   r,g,b=pal[i*3:i*3+3];v=((r>>3)<<11)|((g>>2)<<5)|(b>>3);palette.append(0xf01f if v==0xf81f else v)
  palette_offset=len(blob);blob.extend(struct.pack('<256H',*palette));indices=q.tobytes();timeline=[];seen={};symbol={'wild':0,'fs_train':12,'fs_duel':13,'fs_dead':14}[name]
  for i,im in enumerate(frames):
   alpha=[p[3]>=90 for p in im.get_flattened_data()];indexed=bytes(v+1 if alpha[j]else 0 for j,v in enumerate(indices[i*96*96:(i+1)*96*96]));raw=struct.pack('<9216H',*(palette[v]for v in indexed));golden.append((symbol,i,zlib.crc32(raw)))
   key=hashlib.sha256(indexed).digest()
   if key in seen:timeline.append(dict(seen[key]));continue
   encoded=bytearray()
   for y in range(96):
    row=indexed[y*96:(y+1)*96];x=0
    while x<96:
     start=x;transparent=row[x]==0
     while x<96 and(row[x]==0)==transparent and x-start<128:x+=1
     encoded.append((128 if transparent else 0)|(x-start-1))
     if not transparent:encoded.extend(row[start:x])
   entry={'offset':len(blob),'bytes':len(encoded)};blob.extend(encoded);seen[key]=entry;timeline.append(dict(entry))
  clips.append({'name':name,'fps':35,'frame_count':len(frames),'unique_frames':len(seen),'palette_offset':palette_offset,'frames':timeline})
  sources.append({'name':name,'atlas_sha256':hashes[0],'ktx2_sha256':hashes[1],'decoded_rgba_sha256':hashlib.sha256(rgba).hexdigest(),'frames':42,'orig':[350,350],'urls':[f'https://static-live.hacksawgaming.com/1067/1.75.1/assets/default/common/atlas/{name}.{ext}'for ext in['atlas','ktx2']]})
 while len(blob)%4:blob.append(0)
 struct.pack_into('<I',blob,8,len(blob));meta.update({'timeline_frames':sum(c['frame_count']for c in clips),'animation_bytes':len(blob),'clips':clips,'additional_reference':{'scope':'Original wild/free-spin frame atlases with the existing declared96px palette/RGB565/alpha-threshold conversion; not GPU/alpha8 identity. Existing10clip payload bytes unchanged.','base_bytes':BASE_BYTES,'base_sha256':BASE_SHA,'sources':sources}})
 source=ROOT/'src/animation.rs';prefix=source.read_text().split('// Generated clip metadata:')[0];tail='// Generated clip metadata: duplicate atlas images retain separate timeline entries.\n'
 for c in clips:tail+='const '+c['name'].upper()+': &[Frame] = &[\n'+''.join(f"    Frame {{ offset: {f['offset']}, bytes: {f['bytes']} }},\n"for f in c['frames'])+'];\n'
 tail+='const CLIPS: &[Clip] = &[\n'
 for name in LEGACY+list(SOURCE):
  c=next(c for c in clips if c['name']==name);tail+=f"    Clip {{ palette: {c['palette_offset']}, frames: {name.upper()} }},\n"
 tail+='];\n'
 # Dense native symbol slots: WILD/MULTIPLIER share atlas; DUEL uses a source
 # zero-scale overlay and BLANK is a native sentinel, so neither is enabled here.
 tail+='const SYMBOL_CLIPS: [Option<usize>; 17] = [Some(10),Some(0),Some(1),Some(2),Some(3),Some(4),Some(5),Some(6),Some(7),Some(8),Some(9),None,Some(11),Some(12),Some(13),Some(10),None];\n'
 compatibility={'format':'WANTAN02-row-rle-palette','canonical_metadata':'symbol-projection.json','bytes':len(blob),'sha256':hashlib.sha256(blob).hexdigest(),'canvas':[96,96],'fps':35,'clips':clips}
 golden_text='// Independent Python palette/RGB565 checksums for original wild/feature clips.\npub const GOLDEN:&[(u8,usize,u32)]=&[\n'+''.join(f'({s},{i},0x{crc:08x}),\n'for s,i,crc in golden)+'];\n'
 outputs={ROOT/'assets/win-animations.bin':bytes(blob),ROOT/'assets/symbol-projection.json':(json.dumps(meta,indent=2)+'\n').encode(),ROOT/'assets/win-animations.json':(json.dumps(compatibility,indent=2)+'\n').encode(),source:(prefix+tail).encode(),ROOT/'tests/extra_animation_golden.rs':golden_text.encode()}
 import subprocess
 for p in [source,ROOT/'tests/extra_animation_golden.rs']:
  outputs[p]=subprocess.run(['rustfmt','+stable','--edition','2024','--emit','stdout'],input=outputs[p],capture_output=True,check=True).stdout
 for p,data in outputs.items():
  assert not p.is_symlink() and p.resolve().is_relative_to(ROOT)
  if args.write:p.write_bytes(data)
  else:assert p.read_bytes()==data,f'Generated output differs: {p}'
 print(json.dumps({'clips':len(clips),'frames':meta['timeline_frames'],'extra_frames':len(golden),'bytes':len(blob),'sha256':hashlib.sha256(blob).hexdigest(),'legacy_payload_preserved':True}))
if __name__=='__main__':main()

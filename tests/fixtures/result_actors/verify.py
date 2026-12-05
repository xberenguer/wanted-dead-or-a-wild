"""Compare-only PNG/pack/Pillow goldens; Python stdlib, no Rust output."""
from pathlib import Path
import hashlib,json,struct,zlib
R=Path(__file__).resolve().parents[3];P=R/'assets/result-layers';S=P/'source'
def png(p,wanted):
 b=p.read_bytes();assert b[:8]==b'\x89PNG\r\n\x1a\n';at=8;packed=bytearray()
 while at<len(b):
  n=struct.unpack_from('>I',b,at)[0];kind=b[at+4:at+8];raw=b[at+8:at+8+n];assert zlib.crc32(kind+raw)==struct.unpack_from('>I',b,at+8+n)[0]
  if kind==b'IHDR':w,h,depth,color,compression,filtering,interlace=struct.unpack('>IIBBBBB',raw);assert depth==8 and color in[2,6] and (compression,filtering,interlace)==(0,0,0)
  elif kind==b'IDAT':packed.extend(raw)
  at+=n+12
 channels=3 if color==2 else 4;data=zlib.decompress(packed);stride=w*channels;previous=bytearray(stride);rows=[];at=0
 for _ in range(h):
  method=data[at];at+=1;row=bytearray(data[at:at+stride]);at+=stride;assert method<=4
  for i in range(stride):
   left=row[i-channels]if i>=channels else 0;above=previous[i];upper_left=previous[i-channels]if i>=channels else 0
   if method==0:v=0
   elif method==1:v=left
   elif method==2:v=above
   elif method==3:v=(left+above)//2
   else:
    q=left+above-upper_left;dist=[abs(q-left),abs(q-above),abs(q-upper_left)];v=[left,above,upper_left][dist.index(min(dist))]
   row[i]=(row[i]+v)&255
  rows.append(bytes(row));previous=row
 assert at==len(data);raw=b''.join(rows)
 if wanted==3 and channels==4:
  assert all(a==255 for a in raw[3::4]);raw=bytes(v for i,v in enumerate(raw)if i%4!=3)
 elif wanted==4 and channels==3:raw=bytes(v for i in range(w*h)for v in (*raw[i*3:i*3+3],255))
 return w,h,raw
blob=(P/'layers.bin').read_bytes();meta=json.loads((P/'manifest.json').read_text());assert len(blob)==meta['bytes'] and hashlib.sha256(blob).hexdigest()==meta['sha256'];assert struct.unpack_from('<8sIIIIII',blob)==(b'WNRESBG1',1,466,3,len(blob),32,0)
projection=json.loads((S/'projection.json').read_text());layout=json.loads((R/'assets/round-layout.json').read_text());assert all(projection['cabinet_projection'][k]==layout[k]for k in projection['cabinet_projection'])
goldens=[line.split('\t')for line in Path(__file__).with_name('pixels.tsv').read_text().splitlines()[1:]];assert len(goldens)==24
pixels=0
for index,name in enumerate(['train','duel','dead']):
 bg_at,index_at,palette_at,count,x,y,w,h,rawlen,reserved=struct.unpack_from('<IIIIHHHHII',blob,32+index*32);assert reserved==0 and rawlen==w*h*4
 bw,bh,bg=png(S/(name+'-background.png'),3);cw,ch,cab=png(S/(name+'-cabinet.png'),4);assert (bw,bh,cw,ch)==(466,466,w,h);assert blob[bg_at:bg_at+len(bg)]==bg
 actual=bytearray()
 for i in range(w*h):
  v=struct.unpack_from('<H',blob,index_at+i*2)[0];assert v<count;actual.extend(blob[palette_at+4*v:palette_at+4*v+4])
 assert bytes(actual)==cab
 for e,raw in [(next(e for e in projection['entries']if e['mode']==name and e['layer']=='background'),bg),(next(e for e in projection['entries']if e['mode']==name and e['layer']=='cabinet'),cab)]:assert hashlib.sha256(raw).hexdigest()==e['raw_sha256']
 for n,opacity,expected in goldens:
  if n!=name:continue
  out=bytearray();opacity=int(opacity)
  for yy in range(466):
   for xx in range(466):
    at=(yy*466+xx)*3;r,g,b=bg[at:at+3]
    if x<=xx<x+w and y<=yy<y+h:
     i=((yy-y)*w+xx-x)*4;sr,sg,sb,a=cab[i:i+4];a=(a*opacity+127)//255
     r,g,b=[(fg*a+back*(255-a)+127)//255 for fg,back in zip([sr,sg,sb],[r,g,b])]
    out.extend(struct.pack('<H',((r>>3)<<11)|((g>>2)<<5)|(b>>3)))
  assert zlib.crc32(out)==int(expected,16),(name,opacity);pixels+=466*466
print(json.dumps({'lossless_source_layers':6,'independent_full_frames':24,'pixel_comparisons':pixels,'pack_bytes':len(blob)}))
# Preserve logo protection during play, with an independent new result-header
# expectation once the original cabinet alpha has reached zero.
header=Path(__file__).with_name('header-scenery-only.rgb565').read_bytes();info=json.loads(Path(__file__).with_name('header-scenery-only.json').read_text());assert len(header)==info['bytes'] and hashlib.sha256(header).hexdigest()==info['sha256'];expected=bytearray()
for name in ['train','duel','dead']:
 _,_,raw=png(S/(name+'-background.png'),3)
 for y in range(20,103):
  for x in range(150,316):
   at=(y*466+x)*3;r,g,b=raw[at:at+3];v=((r>>3)<<11)|((g>>2)<<5)|(b>>3);v=(((v>>11)*65//100)<<11)|((((v>>5)&63)*65//100)<<5)|((v&31)*65//100);expected.extend(struct.pack('<H',v))
assert bytes(expected)==header
print('Source-PNG result header validated; no historical logo goldens rewritten')

#!/usr/bin/env python3
"""Compare four genuine static variants against existing projected PNG bytes."""
from pathlib import Path
import argparse,hashlib,json,struct,zlib
ROOT=Path(__file__).resolve().parents[1]
def png(path):
    raw=path.read_bytes();assert raw[:8]==b'\x89PNG\r\n\x1a\n';at=8;packed=bytearray()
    while at<len(raw):
        n=struct.unpack_from('>I',raw,at)[0];tag=raw[at+4:at+8];data=raw[at+8:at+8+n]
        assert zlib.crc32(tag+data)==struct.unpack_from('>I',raw,at+8+n)[0]
        if tag==b'IHDR':w,h,depth,kind,compression,filtering,interlace=struct.unpack('>IIBBBBB',data);assert (depth,kind,compression,filtering,interlace)==(8,6,0,0,0)
        elif tag==b'IDAT':packed.extend(data)
        at+=n+12
    data=zlib.decompress(packed);rows=[];at=0;previous=bytearray(w*4)
    for _ in range(h):
        mode=data[at];at+=1;row=bytearray(data[at:at+w*4]);at+=w*4
        for i in range(len(row)):
            a=row[i-4]if i>=4 else 0;b=previous[i];c=previous[i-4]if i>=4 else 0
            if mode==1:prediction=a
            elif mode==2:prediction=b
            elif mode==3:prediction=(a+b)//2
            elif mode==4:
                p=a+b-c;pa,pb,pc=abs(p-a),abs(p-b),abs(p-c);prediction=a if pa<=pb and pa<=pc else b if pb<=pc else c
            else:assert mode==0;prediction=0
            row[i]=(row[i]+prediction)&255
        rows.append(bytes(row));previous=row
    assert at==len(data);return w,h,b''.join(rows),hashlib.sha256(raw).hexdigest()
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--write',action='store_true');args=ap.parse_args()
 meta=json.loads((ROOT/'assets/static-extra.json').read_text());assert meta['layout']==json.loads((ROOT/'assets/round-layout.json').read_text());out=bytearray()
 for i,row in enumerate(meta['images']):
  assert row['tile']==65553+i and row['offset']==len(out)
  w,h,rgba,digest=png(ROOT/'assets/static-sprites'/(row['name']+'.png'));assert (w,h)==(64,64) and digest==row['projected_png_sha256']
  raw=bytearray()
  for r,g,b,a in zip(rgba[0::4],rgba[1::4],rgba[2::4],rgba[3::4]):
   value=((r>>3)<<11)|((g>>2)<<5)|(b>>3);value=0xf81f if a<90 else (0xf01f if value==0xf81f else value);raw.extend(struct.pack('<H',value))
  assert len(raw)==row['bytes'] and hashlib.sha256(raw).hexdigest()==row['rgb565_sha256'];out.extend(raw)
 assert len(out)==meta['bytes'] and hashlib.sha256(out).hexdigest()==meta['sha256'];p=ROOT/'assets/static-extra.bin'
 assert not p.is_symlink() and p.parent.resolve().is_relative_to(ROOT)
 if args.write:p.write_bytes(out)
 else:assert p.read_bytes()==out,'Static extra pack drift'
 print(json.dumps({'static_variants':4,'bytes':len(out),'sha256':meta['sha256']}))
if __name__=='__main__':main()

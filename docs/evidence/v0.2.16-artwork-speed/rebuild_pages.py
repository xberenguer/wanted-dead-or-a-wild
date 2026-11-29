"""Rebuild the declared resident pages from an authentic original RGBA8 atlas."""
import argparse,hashlib,struct
from pathlib import Path
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--atlas',type=Path,required=True)
parser.add_argument('--texels',type=Path,required=True)
parser.add_argument('--work-root',type=Path,required=True)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args()
root=args.work_root.resolve();assert root.is_dir()
p=args.output;assert p.is_absolute()and not p.exists()and p.parent.is_dir()and p.parent.resolve().is_relative_to(root)
for parent in [p.parent,*p.parent.parents]:assert not parent.is_symlink()
atlas=args.atlas.read_bytes();assert len(atlas)==2048*2048*4 and hashlib.sha256(atlas).hexdigest()=='c4cd138999a52ea6b1ca2b4f23cb16183a5d2d7f75d7d59359f0a79d19ad26a9'
sparse=args.texels.read_bytes();assert hashlib.sha256(sparse).hexdigest()=='072100b5984aa03a9959e3a3caca783cd29d474c0a7a2f4567dd78bd9362635a'
n=struct.unpack_from('<I',sparse,8)[0];keys=[struct.unpack_from('<I',sparse,20+i*8)[0]for i in range(n)]
pages=sorted({(k//2048//16)*128+(k%2048//16)for k in keys});assert len(pages)==1770
directory=[65535]*(128*128);payload=bytearray()
for page in pages:
 directory[page]=len(payload)//1024;x0=page%128*16;y0=page//128*16
 for y in range(y0,y0+16):payload.extend(atlas[(y*2048+x0)*4:(y*2048+x0+16)*4])
data=b'WTPAGE01'+struct.pack('<IIII',2048,2048,16,len(pages))+struct.pack('<'+str(len(directory))+'H',*directory)+payload
assert hashlib.sha256(data).hexdigest()=='93912e6cd6b1ea421b285a44e8d98b934acb5cd0fcc8c80c02db85eda7e9934a'
with p.open('xb')as f:f.write(data)
print('Rebuilt exact resident source pages:',len(data),'bytes')

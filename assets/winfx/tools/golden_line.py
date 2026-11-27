"""Independent genuine-PNG/source-equation raster fixture, no Rust/pack decoder.
float32 is the explicit target raster policy; source AST itself is exact algebra.
"""
from pathlib import Path
from PIL import Image
import numpy as n,json,struct,zlib,argparse
parser=argparse.ArgumentParser()
parser.add_argument('--source-art',type=Path,required=True)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args();R=args.output;R.mkdir(parents=True,exist_ok=True)
F=n.float32
im=n.array(Image.open(args.source_art/'misc/winline.png').convert('RGBA'),dtype=n.uint32)
c=((im[:,:,0]>>3)<<11)|((im[:,:,1]>>2)<<5)|(im[:,:,2]>>3)
texture=n.stack(((c>>11)*255//31,((c>>5)&63)*255//63,(c&31)*255//31,im[:,:,3]),axis=2)
yy,xx=n.indices((466,466),dtype=n.uint32)
bases=[((((xx*7+yy*3)&31)<<11)|(((xx*5+yy*11)&63)<<5)|((xx*13+yy*17)&31)).astype(n.uint16),(((xx*131+yy*73+0x4e19)^((xx+yy)*917))&65535).astype(n.uint16)]
def quad(p0,p1):
 p0=n.array(p0,dtype=F);p1=n.array(p1,dtype=F);delta=p1-p0
 sx=F(61)/F(.55);sy=F(55)/F(.5);a=F(709)*F(.7)/F(512);b=F(34)*F(.7)/F(512)
 ua=delta*a;va=n.array([b*(-delta[1]*sx/sy),b*(delta[0]*sy/sx)],dtype=F)
 origin=(p0+p1)*F(.5)-(ua+va)*F(.5)
 return origin,ua,va

def sample(u,v):
 tx=u*F(709)-F(.5);ty=v*F(34)-F(.5);x=n.floor(tx).astype(n.int32);y=n.floor(ty).astype(n.int32)
 fx=n.clip((tx-x.astype(F))*F(256),0,256).astype(n.uint32);fy=n.clip((ty-y.astype(F))*F(256),0,256).astype(n.uint32)
 cc=[texture[n.clip(y+dy,0,33),n.clip(x+dx,0,708)] for dx,dy in [(0,0),(1,0),(0,1),(1,1)]]
 weights=[(256-fx)*(256-fy),fx*(256-fy),(256-fx)*fy,fx*fy]
 return (sum(cc[i]*weights[i][:,None] for i in range(4))+32768)>>16

def render(p0,p1,direction,progress,base):
 origin,ua,va=quad(p0,p1);det=ua[0]*va[1]-va[0]*ua[1];inv=F(1)/det
 corners=n.stack([origin,origin+ua,origin+va,origin+ua+va]);left=max(int(n.floor(corners[:,0].min())),80);right=min(int(n.ceil(corners[:,0].max())),385);top=max(int(n.floor(corners[:,1].min())),103);bottom=min(int(n.ceil(corners[:,1].max())),378)
 if left>=right or top>=bottom:return zlib.crc32(base.astype('<u2').tobytes())
 ys,xs=n.indices((bottom-top,right-left),dtype=n.int32);xs=(xs+left).ravel();ys=(ys+top).ravel();dx=xs.astype(F)+F(.5)-origin[0];dy=ys.astype(F)+F(.5)-origin[1]
 u=(va[1]*dx-va[0]*dy)*inv;v=(-ua[1]*dx+ua[0]*dy)*inv;inside=(u>=0)&(u<1)&(v>=0)&(v<1);xs=xs[inside];ys=ys[inside];u=u[inside];v=v[inside];rgba=sample(u,v)
 s=F(1)/F(256);edge=F(1)-F(progress);xu=(F(1)-u) if direction>0 else u
 def smooth(a,b,x):
  t=n.clip((x-a)/(b-a),F(0),F(1));return t*t*(F(3)-F(2)*t)
 alpha=smooth(edge-s,edge+s,xu)*smooth(-s,s,v)
 a=n.clip(rgba[:,3].astype(F)*alpha+F(.5),0,255).astype(n.uint32)
 old=base[ys,xs].astype(n.uint32);rgb=n.stack(((old>>11)*255//31,((old>>5)&63)*255//63,(old&31)*255//31),axis=1)
 result=(rgba[:,:3]*a[:,None]+rgb*(255-a[:,None])+127)//255
 rgb565=((result[:,0]>>3)<<11)|((result[:,1]>>2)<<5)|(result[:,2]>>3)
 out=base.copy();nonzero=a>0;out[ys[nonzero],xs[nonzero]]=rgb565[nonzero].astype(n.uint16)
 return zlib.crc32(out.astype('<u2').tobytes())

values=[];cases=[]
for dy in [0,55,-55,110,-110,220,-220]:
 p0=[111,130 if dy>=0 else 350];p1=[172,p0[1]+dy]
 for direction in [1,-1]:
  for progress in [0,.25,.5,.75,1]:
   for pattern,base in enumerate(bases):values.append(render(p0,p1,direction,progress,base));cases.append(dict(p0=p0,p1=p1,direction=direction,progress=progress,pattern=pattern))
(R/'fixtures/line-render-crc.u32le').write_bytes(struct.pack('<'+'I'*len(values),*values))
(R/'line-goldens.json').write_text(json.dumps({'cases':cases,'count':len(values),'scope':'direct originalPNG bilinearRGB565A8 +decodedHXSL equation +world-space segment geometry, explicit float32/fixed8 target policies; no GPU identity claim'},indent=2)+'\n')
print('Wrote',len(values),'independent line raster CRCs')

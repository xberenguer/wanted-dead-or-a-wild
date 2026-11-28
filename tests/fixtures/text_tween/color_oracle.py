from pathlib import Path
import json,zlib,struct,math
import numpy as np
from PIL import Image
import sys
O=Path(__file__).resolve().parents[3]/'assets/countup'
if len(sys.argv)!=2:raise SystemExit('Usage: color_oracle.py NEW_OUTPUT_WORK_DIRECTORY')
out=Path(sys.argv[1]).resolve()
for root in [Path(__file__).resolve().parents[1],O.resolve()]:
 if out.is_relative_to(root):raise ValueError('exports must stay outside reference fixtures/assets')
target=out/'colored-pixels.json'
if target.exists() or target.is_symlink():raise ValueError('use a new work directory')
if not target.resolve().is_relative_to(out):raise ValueError('export escaped intended work directory')
out.mkdir(parents=True,exist_ok=True)
m=json.loads((O/'metadata.json').read_text());f=np.float32
cases=[]
for font in range(2):
 for text in ['1.25','100.00']:
  for color in [[1.,1.,1.,1.],[2.125,2.125,2.125,1.],[2.5,2.5,2.5,.5],[.4,1.3,.7,.75],[1.,1.,1.,0.]]:
   cases.append((font,text,64.25,63.75,111.,1.,1.,211,0x39e7,color))
goldens=[]
for font,text,cx,cy,ppw,sx,sy,opacity,bg,color in cases:
 width=height=128;out=np.full((height,width),bg,dtype=np.uint16);gs={g['char']:g for g in m['glyphs']if g['font']==font};spacing=[-.08,-.02][font];total=sum(gs[c]['canvas'][0]/512*.7+spacing for c in text)-spacing;advance=-.5*total
 for ch in text:
  g=gs[ch];sw,sh=g['canvas'];im=np.array(Image.open(O/(['digits','digits_winline'][font]+'-'+g['name']+'.png')),dtype=np.uint8);gw=sw/512*.7;gh=sh/512*.7
  midx=f(f(cx)+f(f(advance+gw*.5)*f(ppw))*f(sx));midy=f(cy);ax=f(f(f(gw)*f(ppw))*f(sx)/f(sw));ay=f(f(f(gh)*f(ppw))*f(sy)/f(sh));hw=f(abs(f(ax*f(sw)))*f(.5));hh=f(abs(f(ay*f(sh)))*f(.5))
  for y in range(max(0,math.floor(float(f(midy-hh)))),min(height,math.ceil(float(f(midy+hh))))):
   v=f(f(f(f(f(y)+f(.5))-midy)/ay)+f(sh)*f(.5)-f(.5));iy=math.floor(float(v));fy=f(v-f(iy))
   for x in range(max(0,math.floor(float(f(midx-hw)))),min(width,math.ceil(float(f(midx+hw))))):
    u=f(f(f(f(f(x)+f(.5))-midx)/ax)+f(sw)*f(.5)-f(.5));ix=math.floor(float(u));fx=f(u-f(ix));rgba=[]
    def pix(a,b,c):return f(im[b,a,c])if 0<=a<sw and 0<=b<sh else f(0)
    for c in range(4):
     top=f(f(pix(ix,iy,c)*f(f(1)-fx))+f(pix(ix+1,iy,c)*fx));bottom=f(f(pix(ix,iy+1,c)*f(f(1)-fx))+f(pix(ix+1,iy+1,c)*fx));rgba.append(f(f(top*f(f(1)-fy))+f(bottom*fy)))
    alpha=f(f(f(rgba[3]*f(opacity))/f(255*255))*f(color[3]))
    if alpha<=0:continue
    rgba[:3]=[f(rgba[c]*f(color[c])) for c in range(3)]
    dst=int(out[y,x]);old=[((dst>>11)&31)*255//31,((dst>>5)&63)*255//63,(dst&31)*255//31];inv=f(f(1)-alpha);rgb=[int(np.clip(f(f(rgba[c]*alpha)+f(f(old[c])*inv)),0,255))for c in range(3)];out[y,x]=(rgb[0]>>3)<<11|(rgb[1]>>2)<<5|(rgb[2]>>3)
  advance+=gw+spacing
 crc=zlib.crc32(out.astype('<u2').tobytes());goldens.append(dict(font=font,text=text,cx=cx,cy=cy,ppw=ppw,sx=sx,sy=sy,opacity=opacity,bg=bg,crc=crc,color=color))
target.write_text(json.dumps(goldens,indent=2)+'\n');print('independent PNG/f32 draw cases',len(goldens))

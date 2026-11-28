"""Independent PNG/f32 CPU reference. Reads JS poses and original PNGs only.
No Rust output, packed font bytes or third-party Python packages are used.
"""
from pathlib import Path
import hashlib,json,math,struct,sys,zlib
sys.dont_write_bytecode=True
from exports import export_path
here=Path(__file__).resolve().parent;repo=here.parents[2]
traces=export_path(sys.argv[1],fresh=False);out=export_path(sys.argv[2],fresh=True)
out.mkdir(parents=True)
f=lambda x:struct.unpack('<f',struct.pack('<f',x))[0]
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
meta=json.loads((repo/'assets/countup/metadata.json').read_text());glyphs={}
for g in meta['glyphs']:
    w,h,rgba,digest=png(repo/'assets/countup'/(['digits','digits_winline'][g['font']]+'-'+g['name']+'.png'))
    assert [w,h]==g['canvas']and zlib.crc32(rgba)==g['rgba_crc32']
    glyphs[g['font'],g['char']]=(w,h,rgba,digest)
def render(j,frame):
    canvas=[0x39e7]*(466*466);font=0 if j['variant']<=4 else 1;r=frame['resources'];draws=[]
    if not frame['removed']and frame['rgba'][3]!=0:
        for i,key in enumerate(['amountGlyph','multiplierGlyph']):
            visible=frame['amountVisible']if i==0 else(frame.get('multiplierPose')or{}).get('visible',False)
            t=r['numberTransforms'][i];g=r[key]
            if not visible or not g or not t or t['s'][0]==0 or t['s'][1]==0:continue
            draws.append((10-t['p'][2],i,g,t))
    for depth,i,g,t in sorted(draws,key=lambda d:-d[0]):
        cx=f(233+110*t['p'][0]);cy=f(240.5-111*t['p'][1]);sx=f(110*t['s'][0]);sy=f(111*t['s'][1]);color=list(map(f,frame['rgba']));advance=g['left']
        for ch in g['text']:
            sw,sh,image,_=glyphs[font,ch];gw=sw/512*.7;gh=sh/512*.7
            midx=f(cx+f(f(f(advance+gw*.5)*f(1))*sx));midy=cy
            ax=f(f(f(f(gw)*f(1))*sx)/f(sw));ay=f(f(f(f(gh)*f(1))*sy)/f(sh));hw=f(abs(f(ax*f(sw)))*f(.5));hh=f(abs(f(ay*f(sh)))*f(.5))
            for y in range(max(0,math.floor(f(midy-hh))),min(466,math.ceil(f(midy+hh)))):
                v=f(f(f(f(f(y)+f(.5))-midy)/ay)+f(sh)*f(.5));v=f(v-f(.5));iy=math.floor(v);fy=f(v-f(iy))
                for x in range(max(0,math.floor(f(midx-hw))),min(466,math.ceil(f(midx+hw)))):
                    u=f(f(f(f(f(x)+f(.5))-midx)/ax)+f(sw)*f(.5));u=f(u-f(.5));ix=math.floor(u);fx=f(u-f(ix))
                    def tex(a,b,c):return f(image[(b*sw+a)*4+c])if 0<=a<sw and 0<=b<sh else f(0)
                    rgba=[]
                    for c in range(4):
                        a=f(f(tex(ix,iy,c)*f(f(1)-fx))+f(tex(ix+1,iy,c)*fx));b=f(f(tex(ix,iy+1,c)*f(f(1)-fx))+f(tex(ix+1,iy+1,c)*fx));rgba.append(f(f(a*f(f(1)-fy))+f(b*fy)))
                    alpha=f(f(f(rgba[3]*f(255))/f(255*255))*color[3])
                    if alpha<=0:continue
                    if color[:3]!=[1,1,1]:rgba[:3]=[f(rgba[c]*color[c])for c in range(3)]
                    old=canvas[y*466+x];rgb=[((old>>11)&31)*255//31,((old>>5)&63)*255//63,(old&31)*255//31];inv=f(f(1)-alpha)
                    rgb=[int(max(0,min(255,f(f(rgba[c]*alpha)+f(f(rgb[c])*inv)))))for c in range(3)]
                    canvas[y*466+x]=(rgb[0]>>3)<<11|(rgb[1]>>2)<<5|(rgb[2]>>3)
            advance+=gw+[-.08,-.02][font]
    return struct.pack('<'+'H'*len(canvas),*canvas)
selections=[(0,'v0-plain-0',[4,9,12,25,45]),(1,'v5-chain-0',[4,25,35,45,55,70]),(2,'v6-chain-0',[4,20,30,40,50,59])]
records=[];binary=bytearray(b'WRPX')+struct.pack('<H',sum(len(f)for _,_,f in selections));frames_binary=bytearray(b'WTPX')+struct.pack('<H',sum(len(f)for _,_,f in selections))
for env,name,frames in selections:
    source=traces/str(env)/('engine-trace-'+name+'.json');j=json.loads(source.read_text());assert j['deltas']==[.016];offset=j['creationFrame']-1
    for frame in frames:
        item=next(e for e in j['trace']if e['event']=='frame-end'and e['frame']==frame+offset)
        pixels=render(j,item);crc=zlib.crc32(pixels);filename=f'e{env}-{name}-f{frame}.rgb565';(out/filename).write_bytes(pixels)
        words=struct.unpack('<'+'H'*(len(pixels)//2),pixels);encoded=bytearray();at=0
        while at<len(words):
            n=1
            while at+n<len(words)and n<65535 and words[at+n]==words[at]:n+=1
            encoded.extend(struct.pack('<HH',n,words[at]));at+=n
        frames_binary.extend(struct.pack('<I',len(encoded)));frames_binary.extend(encoded)
        binary.extend(struct.pack('<BBBH',j['variant'],j['hasMultipliers'],env,frame));binary.extend(struct.pack('<I',crc))
        for n in [*j['model']['p'],*j['model']['s'],*j['model']['bounds']]:binary.extend(struct.pack('<d',n))
        records.append({'case':name,'environment':env,'frame':frame,'deltas':j['deltas'],'source_trace_sha256':hashlib.sha256(source.read_bytes()).hexdigest(),'pixels_sha256':hashlib.sha256(pixels).hexdigest(),'crc32':crc,'filename':filename})
(out/'pixels-source.bin').write_bytes(binary)
(out/'pixel-frames.bin').write_bytes(frames_binary)
(out/'pixels-source.json').write_text(json.dumps({'scope':'Original-PNG CPU f32 compositor reference driven by literal original JS resources/poses, not original GPU identity','png_sha256':{str(font)+':'+ch:g[3]for(font,ch),g in glyphs.items()},'frames':records},indent=2)+'\n')
print('Independent original-PNG CPU composites:',len(records),'frames,',466*466,'pixels each')

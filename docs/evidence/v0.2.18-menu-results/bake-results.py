from pathlib import Path
import json,math,struct,hashlib,xml.etree.ElementTree as ET
from PIL import Image,ImageFilter
import numpy as np
B=Path(__file__).resolve().parents[2];R=B/'outputs/wanted-round';O=R/'assets/feature-result';O.mkdir(exist_ok=True)
# Read only the original-font renderer's definitions; never execute its exports.
s=(B/'work/duel-intro/render_static.py').read_text();s=s[s.index('def rgb('):s.index('\nfonts=')];scope={'Path':Path,'ET':ET,'Image':Image,'ImageFilter':ImageFilter,'np':np,'math':math,'P':B/'work/duel-intro','SS':4};exec(s,scope)
f=scope['Font']('sancreek');proj=json.loads((B/'work/menu-fix/result-projection.json').read_text());ts=proj['text_pixels_per_source_pixel'];ns=proj['number_pixels_per_source_pixel'];data=bytearray();records=[];meta=[]
def emit(font,ch,im,advance,bx=0,by=0):
 offset=len(data);data.extend(im.tobytes());records.append((font,ch,offset,im.width,im.height,advance,bx,by));meta.append({'font':font,'character':chr(ch)if ch<128 else ch,'offset':offset,'width':im.width,'height':im.height,'advance':advance,'bearing':[bx,by]})
for ch in '0123456789.,':
 n='10'if ch==','else'11'if ch=='.'else ch;im=Image.open(R/'assets/countup'/('digits-'+n+'.png')).convert('RGBA');ow,oh=im.size;im=im.resize((max(1,round(ow*ns)),max(1,round(oh*ns))),Image.Resampling.LANCZOS);emit(0,ord(ch),im,ow*ns-.07*512*ns)
style={'source_size':60,'size':60*ts,'source_outline':7.01,'color':'#EBEFE7','outline':'#272726'}
for ch in sorted(set('0123456789 free spins played')):
 if ch==' ':emit(1,ord(ch),Image.new('RGBA',(1,1)),f.width(ch,style['size']));continue
 im,rec=f.line(ch,style);pad=math.ceil(style['source_outline']*ts+4);bb=rec['supersample_bbox'];emit(1,ord(ch),im,rec['advance_pixels'],bb[0]/4-pad,bb[1]/4-pad)
for ch,text,sz,color,outline,stroke in [(128,'TOTAL WIN',150,'#DE9600','#100E06',10),(129,'CLICK TO CONTINUE',60,'#EBEFE7','#272726',7.01)]:
 im,rec=f.line(text,{'source_size':sz,'size':sz*ts,'source_outline':stroke,'color':color,'outline':outline});emit(2,ch,im,im.width)
(O/'glyphs.bin').write_bytes(data)
rs='// Generated from original1.75.1 atlas/font assets; CPU raster conversion.\n'
rs+='const GLYPHS: &[Glyph] = &[\n'
for font,ch,off,w,h,adv,bx,by in records:rs+=f'    Glyph {{ font:{font}, ch:{ch}, offset:{off}, width:{w}, height:{h}, advance:{adv:.9f}, bx:{bx:.9f}, by:{by:.9f} }},\n'
rs+='];\n';rs+=f'pub const TITLE_Y: f64 = {proj["title"][1]:.9f};\npub const AMOUNT_Y: f64 = {proj["amount"][1]:.9f};\npub const ROUNDS_Y: f64 = {proj["rounds"][1]:.9f};\npub const CONTINUE_Y: f64 = {proj["continue"][1]:.9f};\npub const NUMBER_TRACKING: f64 = {-0.07*512*ns:.9f};\n'
(R/'src/feature_result_glyphs.rs').write_text(rs)
# Pair kerning is retained for the footer's original font.
kern=[(a,b,v*60*ts/f.size)for(a,b),v in f.kernings.items()if chr(a)in '0123456789 free spins played'and chr(b)in '0123456789 free spins played'];(R/'src/feature_result_glyphs.rs').write_text(rs+'pub const KERNING: &[(u8,u8,f64)] = &['+','.join(f'({a},{b},{v:.9f})'for a,b,v in kern)+'];\n')
source=(B/'work/animation-reference/main.js').read_text();a=source.index('function Wc(');(O/'source-result.txt').write_text(source[a:source.index('function Lc()',a)])
source_facts={'client_sha256':hashlib.sha256((B/'work/animation-reference/main.js').read_bytes()).hexdigest(),'roles':{'title':{'text':'TOTAL WIN','size':150,'color':'#DE9600','outline':'#100E06','width':10,'anchor':[0,.6,2.3]},'footer':{'text':':featureRoundsPlayed free spins played','size':60,'color':'#EBEFE7','outline':'#272726','width':7.01,'anchor':[0,-.8,2.3]},'continue':{'text':'CLICK TO CONTINUE','size':60,'anchor':[0,-1.2,2.3]},'amount':{'atlas':'digits','spacing':-.07,'duration_seconds':2,'anchor':[0,0,2.5]}},'projection':proj,'glyphs':meta,'payload_sha256':hashlib.sha256(data).hexdigest(),'payload_bytes':len(data),'limits':['CPU MSDF outline and RGBA8/RGB565 conversion are approximate; not original linked-GPU pixels.','Original random opacity flicker and scene transition fades remain unfinished.','Full-screen result temporarily replaces the round-screen HUD to avoid its source continue text overlapping that adapted row.']};(O/'source.json').write_text(json.dumps(source_facts,indent=2)+'\n')
print('Original result glyph payload',len(data),'bytes')

from PIL import Image,ImageOps,ImageFont,ImageDraw
from pathlib import Path
import json,struct,subprocess,xml.etree.ElementTree as ET,shutil,hashlib
ROOT=Path(__file__).resolve().parents[1]
REF=Path('/var/folders/dc/_yxg4g414936gj6p0_kr28xr0000gn/T/browser-use/assets/f3460661-1dc3-4e58-acbe-6b6b60ba8d62')
WORK=ROOT.parents[1]/'work/reference'
layout=json.loads((ROOT/'assets/round-layout.json').read_text())
manifest=json.loads((REF/'manifest.json').read_text())
print(type(manifest))
items=manifest['assets']
sources={x['name']:Path(x['path']) for x in items}
blob=bytearray(b'WANTED01'+bytes(56))
entries=[]
def image(name,im):
 im=im.convert('RGBA');off=len(blob)
 for r,g,b,a in im.getdata():
  v=((r>>3)<<11)|((g>>2)<<5)|(b>>3)
  if a<90:v=0xf81f
  elif v==0xf81f:v=0xf01f
  blob.extend(struct.pack('<H',v))
 entries.append((name,off,im.width,im.height))
 return len(entries)-1
for name,bg in [('bg_main','bg_main.jpg'),('bg_train','bg_train.jpg'),('bg_duel','bg_duel.jpg'),('bg_dead','bg_dead.jpg')]:
 im=ImageOps.fit(Image.open(sources[bg]).convert('RGBA'),(466,466),centering=(.5,.5))
 # Original cabinet, including its logo and reel backdrop. Client source uses
 # 1.6/512 world units per texture pixel; the source grid is .55 x .5 per cell.
 cabinet_name='reel_bg.png' if name=='bg_main' else 'reel_'+name+'.png'
 cabinet=Image.open(sources[cabinet_name]).convert('RGBA')
 sx,sy=layout['cell_pitch'][0]/176,layout['cell_pitch'][1]/160
 cx,cy=layout['cabinet_center']
 cabinet=cabinet.transform((466,466),Image.Transform.AFFINE,
  (1/sx,0,cabinet.width/2-cx/sx,0,1/sy,cabinet.height/2-cy/sy),Image.Resampling.BICUBIC)
 im.alpha_composite(cabinet)
 image(name,im)
image('logo',ImageOps.contain(Image.open(WORK/'logo.png').crop(Image.open(WORK/'logo.png').getbbox()),(270,66)))
for name in ['wild']+[f'low_{i}' for i in range(1,6)]+[f'high_{i}' for i in range(1,6)]+['duel','fs_train','fs_duel','fs_dead','wild_multiplier','deads']:
 aligned={'wild_multiplier':'multiplier','deads':'dead_1'}.get(name,name)
 original=ROOT/'assets/static-sprites'/(aligned+'.png')
 if original.exists():base=Image.open(original).convert('RGBA')
 else:
  im=Image.open(sources[name+'.png']).convert('RGBA');im=im.crop(im.getbbox());im=ImageOps.contain(im,(63,63));base=Image.new('RGBA',(64,64));base.alpha_composite(im,((64-im.width)//2,(64-im.height)//2))
 image(name,base)
fonts=[]
for name,size in [('sancreek',21)]:
 xml=ET.parse(WORK/'sancreek.fnt').getroot();sheet=Image.open(sources['sancreek_regular.png']).convert('RGBA');scale=size/int(xml.find('info').get('size'));glyphs=[]
 for ch in xml.find('chars'):
  q={k:int(ch.get(k)) for k in ['id','x','y','width','height','xoffset','yoffset','xadvance']};c=q['id']
  if c<32 or c>126:continue
  x,y,w,h=[q[k] for k in ['x','y','width','height']];im=sheet.crop((x,y,x+w,y+h));im=im.resize((max(1,round(w*scale)),max(1,round(h*scale))),Image.Resampling.LANCZOS)
  im.putdata([(255,255,255,255 if sorted(p[:3])[1]>127 else 0) for p in im.get_flattened_data()]);idx=image(f'{name}_{c}',im);glyphs.append((c,idx,round(q['xoffset']*scale),round(q['yoffset']*scale),round(q['xadvance']*scale)))
 fonts.append((name,glyphs))
# The in-game HTML HUD uses HacksawUI, not the limited Baloo bonus atlas.
# Keep real glyph bearings/advances; values use the original bold face.
for name,size,weight in [('ui',15,'regular'),('hud',9,'regular'),('hud_value',16,'bold'),('setting_value',32,'bold')]:
 font=ImageFont.truetype(str(ROOT/'assets'/f'hacksawui_{weight}.ttf'),size)
 glyphs=[]
 for c in (map(ord,'0123456789%') if name=='setting_value' else range(32,127)):
  ch=chr(c);x0,y0,x1,y1=font.getbbox(ch)
  im=Image.new('RGBA',(max(1,x1-x0),max(1,y1-y0)))
  ImageDraw.Draw(im).text((-x0,-y0),ch,font=font,fill=(255,255,255,255))
  idx=image(f'{name}_{c}',im)
  glyphs.append((c,idx,x0,y0,round(font.getlength(ch))))
 fonts.append((name,glyphs))
icon_font=ImageFont.truetype(str(ROOT/'assets/icomoon.ttf'),16)
x0,y0,x1,y1=icon_font.getbbox(chr(0xe907))
menu_icon=Image.new('RGBA',(max(1,x1-x0),max(1,y1-y0)))
ImageDraw.Draw(menu_icon).text((-x0,-y0),chr(0xe907),font=icon_font,fill=(255,255,255,255))
menu_icon_id=image('hud_menu_icon',menu_icon)
# Genuine Dead Man's Hand counter glyphs. The source uses a 0.7-scaled
# TileCharacters group, positioned independently of the cabinet's mesh scale.
counter_root=ROOT/'assets/dead-counter'
counter_meta=json.loads((counter_root/'glyphs.json').read_text())
counter_projection=json.loads((counter_root/'projection.json').read_text())
assert counter_projection['canonical_layout']==layout,'Reproject counter art for the current layout'
counter_glyphs=[]
counter_sx=layout['cell_pitch'][0]/(512*.55)*.7
counter_sy=layout['cell_pitch'][1]/(512*.5)*.7
for glyph in counter_meta['glyphs']:
 im=Image.open(counter_root/glyph['canvas_png']).convert('RGBA')
 im=im.resize((round(im.width*counter_sx),round(im.height*counter_sy)),Image.Resampling.LANCZOS)
 idx=image('dead_counter_'+glyph['name'],im)
 counter_glyphs.append((ord(glyph['char']),idx,0,0,im.width))
fonts.append(('counter_value',counter_glyphs))
dead_wilds_label=image('dead_wilds_label',Image.open(counter_root/'wilds-label.png'))
dead_multiplier_label=image('dead_multiplier_label',Image.open(counter_root/'multiplier-label.png'))
# G.711 mu-law at 22050Hz; decode in Rust. Original audio, mono for the mono amp.
audios=[]
for name in ['music_base_0','music_train_0','music_duel_0','music_dead_0','spin','reel_stop_1','vs_landed','gun_cocking','revolver_shot','win_count','win_end_bet_low','fs_train_triggered','fs_duel_triggered','fs_dead_triggered','dead_wild_landed','dead_multiplier_landed','showdown_alt1','betlevel']:
 raw=subprocess.check_output(['ffmpeg','-v','error','-i',str(sources[name+'.mp4']),'-ac','1','-ar','22050','-f','mulaw','pipe:1'])
 off=len(blob);blob.extend(raw);audios.append((name,off,len(raw)))
while len(blob)%4:blob.append(0)
assert len(blob)<0x560000,len(blob)
struct.pack_into('<I',blob,8,len(blob))
(ROOT/'assets/wanted-assets.bin').write_bytes(blob)
rs='// Generated by tools/pack_assets.py from the official reference assets.\n'
rs+='#[derive(Clone,Copy)]\npub struct Image {pub offset:usize,pub w:usize,pub h:usize}\n'
rs+='pub const IMAGES:&[Image]=&[\n'+''.join(f'Image{{offset:{off},w:{w},h:{h}}}, // {i} {name}\n' for i,(name,off,w,h) in enumerate(entries))+'];\n'
rs+='pub const ASSET_BYTES:usize='+str(len(blob))+';\n'
rs+='pub const HUD_MENU_ICON:usize='+str(menu_icon_id)+';\n'
rs+=f'pub const DEAD_WILDS_LABEL:usize={dead_wilds_label};\n'
rs+=f'pub const DEAD_MULTIPLIER_LABEL:usize={dead_multiplier_label};\n'
for key,label in [('DEAD_WILDS_LABEL_AT','WILDS'),('DEAD_MULTIPLIER_LABEL_AT','MULTIPLIER')]:
 x,y=next(item['runtime_top_left'] for item in counter_projection['labels'] if item['text']==label)
 rs+=f'pub const {key}:(i32,i32)=({x},{y});\n'
for key,field in [('DEAD_WILDS_CENTER','wilds_center_pixels'),('DEAD_MULTIPLIER_CENTER','multiplier_center_pixels')]:
 x,y=map(round,counter_projection['values'][field]);rs+=f'pub const {key}:(i32,i32)=({x},{y});\n'
rs+='#[derive(Clone,Copy)]\npub struct Glyph {pub c:u8,pub image:usize,pub x:i32,pub y:i32,pub advance:i32}\n'
for name,glyphs in fonts:rs+=f'pub const {name.upper()}:&[Glyph]=&[\n'+''.join(f'Glyph{{c:{c},image:{idx},x:{x},y:{y},advance:{adv}}},\n' for c,idx,x,y,adv in glyphs)+'];\n'
rs+='pub const AUDIO:&[(usize,usize)]=&['+','.join(f'({off},{n})' for name,off,n in audios)+'];\n'
(ROOT/'src/assets.rs').write_text(rs)
font_sources=[{'family':'HacksawUI','weight':weight,
 'source':f'https://static-live.hacksawgaming.com/1067/1.75.1/casino/fonts/localized/en-us/hacksawui_{weight}.ttf',
 'sha256':hashlib.sha256((ROOT/'assets'/f'hacksawui_{weight}.ttf').read_bytes()).hexdigest()}
 for weight in ['regular','bold']]
font_sources.append({'family':'icomoon','glyph':'U+E907 menu',
 'source':'https://static-live.hacksawgaming.com/1067/1.75.1/ui/fonts/icons/icomoon.ttf?dbrolm',
 'sha256':hashlib.sha256((ROOT/'assets/icomoon.ttf').read_bytes()).hexdigest()})
(ROOT/'assets/manifest.json').write_text(json.dumps({'reference':'https://www.hacksawgaming.com/games/wanted-dead-or-a-wild','version':'1.75.1','images':entries,'audio':audios,'bytes':len(blob),'font_sources':font_sources,'round_layout':layout,'symbol_projection':'symbol-projection.json'},indent=2))
print('asset bytes',len(blob),'images',len(entries),'audio',len(audios))

# Preserve the separately converted reference FX tail on every base rebuild.
from append_extra_audio import main as append_extra_audio
append_extra_audio()

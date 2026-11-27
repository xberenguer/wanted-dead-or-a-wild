"""Work-only genuine artwork pack; no production output paths.
RGB565A8 retains true alpha; projection follows current canonical win canvas.
"""
from pathlib import Path
from PIL import Image
import json,struct,hashlib,zlib,lz4.block,array,argparse
parser=argparse.ArgumentParser()
parser.add_argument('--source-art',type=Path,required=True,help='Directory containing original wild_sticky/*.png and misc/winline.png')
parser.add_argument('--client-bundle',type=Path,required=True,help='Unmodified official1.75.1 main.js')
parser.add_argument('--layout',type=Path,required=True)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args();R=args.output;R.mkdir(parents=True,exist_ok=True)
BASE=args.source_art
LAYOUT_PATH=args.layout
L=json.loads(LAYOUT_PATH.read_text()); SX=L['cell_pitch'][0]/(512*.55);SY=L['cell_pitch'][1]/(512*.5);SIDE=L['win_side']

def project(im):
 scale=4
 return im.transform((SIDE*scale,SIDE*scale),Image.Transform.AFFINE,(1/(SX*scale),0,175-SIDE/(2*SX),0,1/(SY*scale),175-SIDE/(2*SY)),Image.Resampling.BICUBIC).resize((SIDE,SIDE),Image.Resampling.LANCZOS)
def quantize(im):
 out=bytearray()
 for r,g,b,a in im.get_flattened_data():out.extend(struct.pack('<HB',((r>>3)<<11)|((g>>2)<<5)|(b>>3),a))
 return bytes(out)
def rle(data,w,h):
 result=bytearray()
 for y in range(h):
  x=0
  while x<w:
   start=x;transparent=data[(y*w+x)*3+2]==0
   while x<w and (data[(y*w+x)*3+2]==0)==transparent and x-start<128:x+=1
   result.append((128 if transparent else 0)|(x-start-1))
   if not transparent:result.extend(data[(y*w+start)*3:(y*w+x)*3])
 return bytes(result)
def encode(name,images,kind,fps,dictionary):
 raws=[rle(quantize(im),im.width,im.height) if kind==1 else quantize(im) for im in images]
 d=raws[0][-32768:] if dictionary else b''
 blob=bytearray(64+len(raws)*12);doff=len(blob);blob.extend(d)
 frames=[]
 for raw in raws:
  packed=lz4.block.compress(raw,mode='high_compression',compression=12,store_size=False,dict=d)
  assert lz4.block.decompress(packed,uncompressed_size=len(raw),dict=d)==raw
  off=len(blob);blob.extend(packed);frames.append([off,len(packed),len(raw)])
 blob[:8]=b'WAUTHFX1'
 struct.pack_into('<IHHHHHHIIIIIHHffII',blob,8,len(blob),1,kind,images[0].width,images[0].height,fps,len(images),64,doff,len(d),max(f[1] for f in frames),max(f[2] for f in frames),350 if kind==1 else 709,350 if kind==1 else 34,SX if kind==1 else 1.,SY if kind==1 else 1.,12,0)
 for i,f in enumerate(frames):struct.pack_into('<III',blob,64+i*12,*f)
 path=R/'assets'/f'{name}.bin';path.write_bytes(blob)
 return {'file':str(path.relative_to(R)),'bytes':len(blob),'frames':len(frames),'width':images[0].width,'height':images[0].height,'fps':fps,'dictionary_bytes':len(d),'max_compressed':max(f[1] for f in frames),'max_decoded_bytes':max(f[2] for f in frames),'raw_rgb565a8_bytes':images[0].width*images[0].height*3*len(images),'sha256':hashlib.sha256(blob).hexdigest(),'frame_table':frames}

sticky=[]
for i in range(25):
 im=Image.open(BASE/'wild_sticky'/f'{i:03d}.png').convert('RGBA');assert im.size==(350,350)
 im=project(im);im.save(R/'projected'/f'sticky-{i:03d}.png');sticky.append(im)
winline=Image.open(BASE/'misc/winline.png').convert('RGBA');assert winline.size==(709,34)
meta={'schema':'WAUTHFX1','scope':'work-only prototype; exact decoded artwork, documented target projection/RGB565A8 conversion; not a GPU-identical claim','canonical_layout':L,'layout_sha256':hashlib.sha256(LAYOUT_PATH.read_bytes()).hexdigest(),'source_main_sha256':hashlib.sha256(args.client_bundle.read_bytes()).hexdigest(),'projection':{'source_pixel_to_target':[SX,SY],'source_canvas':[350,350],'output_canvas':[SIDE,SIDE],'origin_delta':L['win_origin_delta'],'cell_center':[SIDE/2+L['win_origin_delta'][0],SIDE/2+L['win_origin_delta'][1]],'anchor_policy':'canonical target integer center(31,27), a rounding/translation conversion from ideal pitch center(30.5,27.5); fractional projected350px extents preserved','sampling':'same canonical4x bicubic +Lanczos reduction as tools/project_symbols.py; full alpha8 retained instead of thresholding'},'packs':[encode('sticky',sticky,1,30,True),encode('winline',[winline.crop((0,y,709,y+1)) for y in range(34)],2,0,False)]}
(R/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
# Independent full raster CRCs from projected PNG pixels, not from packed RLE.
def underlay(pattern):
 out=array.array('H')
 for y in range(466):
  for x in range(466):
   v=(((x*7+y*3)&31)<<11)|(((x*5+y*11)&63)<<5)|((x*13+y*17)&31) if pattern==0 else ((x*131+y*73+0x4e19)^((x+y)*917))&65535
   out.append(v)
 return out
bases=[underlay(0),underlay(1)]
def blend(dst,src,a):
 old=[(dst>>11)*255//31,((dst>>5)&63)*255//63,(dst&31)*255//31]
 new=[(src>>11)*255//31,((src>>5)&63)*255//63,(src&31)*255//31]
 rgb=[(new[k]*a+old[k]*(255-a)+127)//255 for k in range(3)]
 return ((rgb[0]>>3)<<11)|((rgb[1]>>2)<<5)|(rgb[2]>>3)
def draw(im,base,col,row,opacity=255):
 pixels=array.array('H',base);x=L['grid_origin'][0]+col*L['cell_pitch'][0]+L['win_origin_delta'][0];y=L['grid_origin'][1]+row*L['cell_pitch'][1]+L['win_origin_delta'][1]
 raw=quantize(im)
 for dy in range(im.height):
  yy=y+dy
  if not L['grid_origin'][1]<=yy<L['grid_origin'][1]+L['grid_size'][1]:continue
  for dx in range(im.width):
   xx=x+dx
   if not L['grid_origin'][0]<=xx<L['grid_origin'][0]+L['grid_size'][0]:continue
   at=(dy*im.width+dx)*3;a=(raw[at+2]*opacity+127)//255
   if a:
    src=raw[at]|raw[at+1]<<8;j=yy*466+xx;pixels[j]=blend(pixels[j],src,a)
 if struct.pack('H',1)!=b'\x01\x00':pixels.byteswap()
 return zlib.crc32(pixels.tobytes())
crcs=[]
for i,im in enumerate(sticky):
 for row in range(5):
  for col in range(5):
   for base in bases:crcs.append(draw(im,base,col,row))
for i in [0,12,24]:
 for opacity in [0,1,33,100,199,255]:
  for base in bases:crcs.append(draw(sticky[i],base,2,2,opacity))
(R/'fixtures/sticky-render-crc.u32le').write_bytes(struct.pack('<'+'I'*len(crcs),*crcs))
raw_crcs=[zlib.crc32(quantize(im)) for im in sticky]
raw_crcs.append(zlib.crc32(quantize(winline)))
(R/'fixtures/decoded-crc.u32le').write_bytes(struct.pack('<'+'I'*len(raw_crcs),*raw_crcs))
meta['goldens']={'raster_cases':len(crcs),'order':'frame0..24,row0..4,col0..4,pattern0/1; then frames0/12/24,opacity0/1/33/100/199/255,pattern0/1','generator':'direct PNG projection and Python pixel blend; never calls Rust or pack RLE decoder'}
meta['goldens']['line_raster_cases']=140
meta['goldens']['line_generator']='golden_line.py: genuinePNG/source-equation float32/fixed8 target conversion, no Rust/pack decoder'
smeta,lmeta=meta['packs'];shared=max(p['max_compressed'] for p in meta['packs']);rowbytes=lmeta['width']*3;stickybytes=smeta['dictionary_bytes']+smeta['max_decoded_bytes']+shared
meta['memory_budget']={'streamed_flash_bytes':sum(p['bytes'] for p in meta['packs']),'sticky_dictionary':smeta['dictionary_bytes'],'sticky_decoded_rle':smeta['max_decoded_bytes'],'shared_compressed':shared,'native_line_row_bytes':rowbytes,'caller_row_slots':[2,8],'two_row_data_arenas':stickybytes+rowbytes*2,'eight_row_data_arenas':stickybytes+rowbytes*8,'parent_reported_free_psram':61330,'excludes':'small Player/cache metadata and allocator/alignment overhead; no mandatory whole-pack residency','scope':'fixed caller arenas; not device peak or speed measurement'}
(R/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps({'packs':[{k:v for k,v in p.items() if k!='frame_table'} for p in meta['packs']],'raster_cases':len(crcs)},indent=2))

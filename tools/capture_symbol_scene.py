from pathlib import Path
import json,hashlib,argparse
ROOT=Path(__file__).resolve().parents[1]
ap=argparse.ArgumentParser(description='Compare or capture literal original tile-scene constructor fixtures. No downloads or device access.')
ap.add_argument('--client',type=Path,required=True);ap.add_argument('--atlas',type=Path,required=True);ap.add_argument('--write',action='store_true');args=ap.parse_args()
src=args.client;s=src.read_text();assert hashlib.sha256(src.read_bytes()).hexdigest()=='2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d'
old=json.loads((ROOT/'tests/fixtures/scene_order/draw/source.json').read_text())
def extract(needle,start=0):
 at=s.index(needle,start);a=s.index('function',at);b=s.index('{',a);depth=0;quote=None;escape=False
 for j in range(b,len(s)):
  c=s[j]
  if quote:
   if escape:escape=False
   elif c=='\\':escape=True
   elif c==quote:quote=None
  elif c in "\"'`":quote=c
  elif c=='{':depth+=1
  elif c=='}':
   depth-=1
   if depth==0:
    text=s[a:j+1];return {'source':text,'sha256':hashlib.sha256(text.encode()).hexdigest(),'offset':a}
 raise ValueError(needle)
functions={}
for name in ['wanted_symbol_configs','symbol_config_constructor','from_tile','tile_config_constructor','tile_constructor','tile_material_create']:
 text=old['functions'][name]['source'];assert text in s;functions[name]={'source':text,'sha256':hashlib.sha256(text.encode()).hexdigest(),'offset':s.index(text)}
needles={'object_constructor':'function(e){this.prevAbsPosFrame=-1','qa_constructor':'function qa(e)','symbol_base_constructor':'function er(e,t,n,i)','symbol_tile_constructor':'function rr(e,t,n,i,s,a)','symbol_animator_constructor':'function Ja(e)','symbol_animator_config':'function $a(e,t,n,i)','size_constructor':'function tn(e,t)','mesh_constructor':'function(e,t,n){this.curScreenRatio=1,this.forcedLod=-1','create_mesh':'createMeshDefault:function(e){var t=new wu','tile_get_size':'getSize:function(e){var t;return null!=this._config.fixedWidth','tile_position':'position:function(){var e,t,n=this.getSize();','get_mesh':'get_mesh:function(){return this.mesh}','set_mesh':'set_mesh:function(e){return this.get_mesh(),this.mesh=e}'}
for k,n in needles.items():functions[k]=extract(n)
for k,n in {
 'atlas_item_to_contents':'itemToContents:function(e,t){var n=e.xy[0]',
 'atlas_scale9':'createScale9Tile:function(e,t){var n,i,s,a,r,l,o,h,u;',
 'material_set_diffuse':'setDiffuse:function(e,t){null==t&&(t=0);var n=this.textureShader',
 'material_get_diffuse':'getDiffuse:function(e){return null==this._diffuseTileProps.h',
 'material_set_width':'setFixedWidth:function(e,t){return null==this._diffuseTileProps.h',
 'material_set_height':'setFixedHeight:function(e,t){return null==this._diffuseTileProps.h',
 'material_get_width':'getFixedWidth:function(e){return null==this._diffuseTileProps.h',
 'material_get_height':'getFixedHeight:function(e){return null==this._diffuseTileProps.h',
 'material_properties':'function(e,t,n,i,s,a,r,l){this.fixedHeight=null,this.fixedWidth=null,this.uvRepeat='
}.items():functions[k]=extract(n)
obj=s.index('(i["h3d.scene.Object"]=jl)')
for name,needle in [('add_child','addChild:function'),('add_child_at','addChildAt:function'),('remove_child','removeChild:function'),('on_add','onAdd:function'),('on_remove','onRemove:function'),('on_parent_changed','onParentChanged:function')]:functions[name]=extract(needle,obj)
atlas=args.atlas;a=atlas.read_text();items={};name=None
for line in a.splitlines()[5:]:
 if line and not line.startswith(' '):name=line;items[name]={}
 elif name and ':' in line:
  k,v=line.strip().split(':',1);items[name][k]=v.strip()
names=['WILD',*[f'LOW_{i}' for i in range(1,6)],*[f'HIGH_{i}' for i in range(1,6)],'DUEL','FS_TRAIN','FS_DUEL','FS_DEAD','MULTIPLIER',*[f'DEAD_{i}' for i in range(1,6)]]
metadata={name:{'width':int(items[name.lower()]['orig'].split(',')[0]),'height':int(items[name.lower()]['orig'].split(',')[1]),'atlas_region':items[name.lower()]} for name in names}
assert len(metadata)==21 and all(v['width']==v['height']==350 for v in metadata.values())
assert 'ar.REFERENCE_SIZE=512' in s
record={'client_sha256':hashlib.sha256(src.read_bytes()).hexdigest(),'client_url':old['source_url'],'atlas_sha256':hashlib.sha256(atlas.read_bytes()).hexdigest(),'scope':'Literal Wanted getSymbolConfigs -> fromTile -> TileElement/Object/Mesh/Symbol constructors and direct-child lifecycle; GPU material allocation, primitive storage, zero rotation and tween wrappers are controlled leaves. Original symbol IDs/flags/payouts are supplied, not recovered server math.','reference_size':512,'reference_size_literal':'ar.REFERENCE_SIZE=512','functions':functions,'static_symbols':metadata}
destination=ROOT/'tests/fixtures/symbol_scene/source.json';content=json.dumps(record,indent=2)+'\n'
assert not destination.is_symlink() and destination.parent.resolve().is_relative_to(ROOT)
if args.write: destination.write_text(content)
else: assert destination.read_text()==content,'Literal scene capture drift'
print(len(functions),'literal functions',len(metadata),'original static regions')

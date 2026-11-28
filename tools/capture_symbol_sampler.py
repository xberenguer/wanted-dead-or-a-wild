from pathlib import Path
import json,hashlib,argparse
ROOT=Path(__file__).resolve().parents[1]
ap=argparse.ArgumentParser(description='Compare or explicitly capture original tile world/camera/visibility functions.')
ap.add_argument('--client',type=Path,required=True);ap.add_argument('--write',action='store_true');args=ap.parse_args()
s=args.client.read_text();assert hashlib.sha256(s.encode()).hexdigest()=='2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d'
def extract(needle):
 at=s.index(needle);a=s.index('function',at);b=s.index('{',a);depth=0;quote=None;escape=False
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
needles={'quat':'toMatrix:function(e){null==e&&(e=new Gl);var t=this.x*this.x','plane':'function(e,t,n){null==n&&(n=!1),null==t&&(t=1),null==e&&(e=1),this.uvT=1','plane_uvs':'addUVs:function(){this.uvs=[];for(var e=new Co(0,this.uvT)','world':'calcAbsPos:function(){var e,t,n,i,s,a,r,l,o,h,u,c,_,d,p,m,f,g,x,A,w,y,b,v;','point':'localToGlobal:function(e){this.syncPos(),null==e&&(e=new Ol(0,0,0))','project':'project:function(e,t,n,i,s,a,r){null==a&&(a=!0);','depth_sort':'depthSort:function(e,t)','multiply_affine':'multiply3x4:function(e,t){var n=e._11','emit_rec':'emitRec:function(e){if(0!=(2&this.flags)' }
f={k:extract(n)for k,n in needles.items()};old=json.loads((ROOT/'tests/fixtures/scene_order/draw/source.json').read_text())
for key in ['matrix_zero','matrix_identity','matrix_multiply']:f[key]=old['functions'][key]
d={'client_sha256':hashlib.sha256(s.encode()).hexdigest(),'scope':'Literal ordinary/absolute/follow/default Object.calcAbsPos, quaternion, centered unit plane/UVs, Camera.project, emitRec visibility and alpha depth sort. Controlled actual-state matrices/poses and leaf storage; velocity history, GPU shader/raster and material UV sampling outside this capture.','functions':f}
destination=ROOT/'tests/fixtures/symbol_sampler/source.json';content=json.dumps(d,indent=2)+'\n'
assert not destination.is_symlink() and destination.parent.resolve().is_relative_to(ROOT)
if args.write:destination.write_text(content)
else:assert destination.read_text()==content,'Sampler source capture drift'
print('captured',len(f),'functions','world_bytes',len(f['world']['source']))

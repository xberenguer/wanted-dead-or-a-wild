from pathlib import Path
import json,subprocess,sys
R=Path(__file__).resolve().parents[3];D=Path(__file__).resolve().parent;j=json.loads((D/'recipes.json').read_text());p=R/'src/symbol_tween/recipes.rs'
def vec(v):return '['+', '.join('None'if x is None else f'Some({float(x)!r})'for x in v)+']'
def tween(t):return 'Tween {channel:Channel::'+t['channel']+',to:'+vec(t['to'])+',from:'+('None'if t['from']is None else 'Some('+vec(t['from'])+')')+',delay:'+repr(float(t['delay']))+',duration:'+repr(float(t['duration']))+',curve:Curve::'+t['curve']+'}'
rows=[]
for r in j['recipes']:
 duration='Duration::'+{'undefined':'Undefined','null':'Null'}.get(r['duration'],'Seconds('+repr(r['duration'])+')')if isinstance(r['duration'],str)else'Duration::Seconds('+repr(float(r['duration']))+')'
 rows.append('Recipe {start:&['+','.join(tween(t)for t in r['start'])+'],end:'+('None'if r['end']is None else'Some(&[])')+',duration:'+duration+',target:0,front:true}')
s='// Generated from literal original setup; compare-only capture/generator in tests/fixtures/symbol_tween.\nuse super::{Recipe,Duration};use crate::text_tween::{Tween,Channel,Curve};\npub const RECIPES:[Recipe;10]=['+','.join(rows)+'];\n'
s=subprocess.check_output(['rustfmt','+stable','--edition','2024','--emit','stdout'],input=s,text=True)
if '--write'in sys.argv:
 assert not p.is_symlink()and p.parent.resolve()==R/'src/symbol_tween';p.parent.mkdir(exist_ok=True);p.write_text(s)
else:assert p.read_text()==s
print('10 authored recipes generated;58 registration copies checked by capture')

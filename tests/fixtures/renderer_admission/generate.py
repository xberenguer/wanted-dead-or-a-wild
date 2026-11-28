from pathlib import Path
import json,re
import subprocess,sys
root=Path(__file__).resolve().parents[3]
source=subprocess.run(['node','-e',"const {capture}=require('./tests/fixtures/renderer_admission/setup.cjs');const c=capture();process.stdout.write(JSON.stringify({symbols:c.symbols,specs:c.specs}))"],cwd=root,check=True,text=True,capture_output=True)
doc=json.loads(source.stdout);names=[s['name'] for s in doc['symbols']]
assert names==['WILD',*[f'LOW_{i}'for i in range(1,6)],*[f'HIGH_{i}'for i in range(1,6)],'DUEL','FS_TRAIN','FS_DUEL','FS_DEAD','MULTIPLIER','BLANK']
def mask(patterns):
 if patterns is None:return 0
 return sum(1<<i for i,n in enumerate(names) if any(re.search(p,n,re.I)for p in patterns))
def option(v):return 'None' if v is None else f'Some({float(v)!r})'
texts=['BaseManual','SuperLow','BaseAutoplayNormal','BaseAutoplayTurbo','TrainTurbo','TrainNormal','MultiplierNormal','MultiplierTurbo','IdleNormal','IdleTurbo','IdleSuper'];lines=['Normal','SuperTurbo','TurboResult','TurboTrain','NormalMultiplier','TurboMultiplier','ManualIdle'];rules=[];specs=[]
for r in doc['specs']:
 i=r['captureIndex'];kind=r['captureKind'];start=len(rules)
 for f in r['filters']:
  assert f['_hx_index']==1 and f.get('inclusivity') is None
  f=f['filter'];t=f['_hx_index']
  if t==9:
   inc=mask(f.get('include'));exc=mask(f.get('exclude'));rules.append(f'Rule::Symbols{{include:{inc},exclude:{exc},has_include:{str(inc!=0).lower()}}}')
  elif t==10:rules.append(f'Rule::Sticky({str(f["include"]).lower()})')
  elif t==11:
   def states(values):
    bits=0
    for value in values or []:
     name=value['__name__'].split('.')[-1];assert name in ['IdleState','FreespinTrainResultState'];bits|=1 if name=='IdleState' else 2
    return bits
   inc=states(f.get('include'));exc=states(f.get('exclude'));rules.append(f'Rule::State{{include:{inc},exclude:{exc},has_include:{str(f.get("include") is not None).lower()}}}')
  elif t==14:
   assert f.get('featureSpin') is None and f.get('featureBuyName') is None
   bits=value=0
   for k,b in [('turbo',1),('autoplay',2),('superTurbo',4)]:
    if f.get(k) is not None:bits|=b;value|=b if f[k] else 0
   rules.append(f'Rule::Settings{{mask:{bits},value:{value}}}')
  elif t==17:
   def modes(values):
    d={'multiplier_presentation':1,'full_duel':2,'bonusfeaturewon':4};assert all(x in d for x in values or []);return sum(d[x] for x in values or [])
   rules.append(f'Rule::Reveal{{include:{modes(f.get("include"))},exclude:{modes(f.get("exclude"))},has_include:{str(f.get("include") is not None).lower()}}}')
  elif t==4:rules.append(f'Rule::Large({str(f["showing"]).lower()})')
  elif t==3:rules.append(f'Rule::TotalFactor{{min:{float(f["range"]["start"])!r},max:{float(f["range"]["end"])!r}}}')
  else:raise ValueError(t)
 if i<119:
  symbol=i//7;profile=i%7;assert kind==('Animation'if profile<4 else 'Tween');k=f'Kind::{kind}{{symbol:{symbol},profile:{profile}}}'
 elif 119<=i<=125:k=f'Kind::GlobalTween({i-119})'
 elif kind=='Text':k='Kind::Text(TextVariant::'+texts[i-126 if i<134 else i-136]+')'
 elif kind=='Winline':k='Kind::Line(LineVariant::'+lines[i-134 if i<140 else 6]+')'
 else:
  assert kind=='Action' and i in [140,141,142];k=f'Kind::Action({i-140})'
 config=r.get('config',{});col=config.get('colDelay',0)if i<119 else 0
 specs.append(f'Spec{{kind:{k},rules:({start},{len(rules)}),action_first:{str(r["type"]["_hx_index"]==1).lower()},completion_override:{option(r.get("duration"))},column_delay:{float(col)!r}}}')
assert len(specs)==147
out='// Generated from literal Wanted addReel capture. Do not hand-edit; source schema\n// and independent replay live in tests/fixtures/renderer_admission/.\nuse super::{Rule,Spec,Kind,TextVariant,LineVariant};\npub(super) const RULES:&[Rule]=&[\n'+',\n'.join(rules)+'\n];\npub(super) const SPECS:[Spec;147]=[\n'+',\n'.join(specs)+'\n];\n'
out=subprocess.run(['rustfmt','+stable','--edition','2024','--emit','stdout'],input=out,text=True,capture_output=True,check=True).stdout
p=root/'src/renderer_admission/generated.rs'
if '--write' in sys.argv:
 assert not p.is_symlink() and p.parent.resolve()==root/'src/renderer_admission'
 p.write_text(out)
else:
 assert p.read_text()==out,'Generated spec drift; review literal source before --write'

print(len(specs),'source specs and',len(rules),'rules generated')

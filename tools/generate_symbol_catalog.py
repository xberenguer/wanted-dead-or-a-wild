#!/usr/bin/env python3
"""Generate retained tile catalog from frozen literal-client constructor capture."""
from pathlib import Path
import argparse,json,subprocess
ROOT=Path(__file__).resolve().parents[1]
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--write',action='store_true');a=ap.parse_args();d=json.loads((ROOT/'tests/fixtures/symbol_catalog/goldens.json').read_text());tiles=d['tiles'];assert len(tiles)==22
 order=[f'low_{i}'for i in range(1,6)]+[f'high_{i}'for i in range(1,6)]+['wild','fs_train','fs_duel','fs_dead','wild_sticky'];counts={t['atlas']:t['frames']for t in tiles};assert set(order)==set(counts)
 text='// Generated from original getAnimations capture. See tests/fixtures/symbol_catalog.\nuse super::*;\n';start=1;ranges=[]
 for atlas in order:
  n=counts[atlas];ids=','.join(f'Some(Tile({i}))'for i in range(start,start+n));text+=f'const F_{atlas.upper()}: [Option<Tile>;{n}] = [{ids}];\n';ranges.append((atlas,start,n));start+=n
 text+='pub(super) const RANGES: &[(&str,u32,u16,Option<u8>)] = &[\n'
 codes={f'low_{i}':i for i in range(1,6)}|{f'high_{i}':5+i for i in range(1,6)}|{'wild':0,'fs_train':12,'fs_duel':13,'fs_dead':14}
 for atlas,base,n in ranges:text+=f'("{atlas}",{base},{n},{"Some("+str(codes[atlas])+")"if atlas in codes else "None"}),\n'
 text+='];\n'
 names=[t['key']for t in tiles];assert names[:16]==['WILD',*[f'LOW_{i}'for i in range(1,6)],*[f'HIGH_{i}'for i in range(1,6)],'DUEL','FS_TRAIN','FS_DUEL','FS_DEAD','MULTIPLIER'];assert names[-1]=='WILD_STICKY'
 labels=names+['wild_sticky'];text+='pub(super) const LABELS: [&str;23]=['+','.join(json.dumps(n)for n in labels)+'];\n'
 for t in tiles:
  assert t['width']==t['height']==350 and t['start']==0 and t['end']is None and t['reset']is None and t['target']==0
  assert t['offset']is None and t['rotation']=={'x':0,'y':0,'z':0,'w':None} and not t['keep_stencil']
 text+='pub(super) const BINDINGS: [Binding;22]=[\n'+''.join(f'Binding{{symbol:None,name:Name({i}),definition:{i}}},\n'for i in range(22))+'];\n'
 text+='pub(super) const DEFINITIONS:[Definition;22]=[\n'+''.join(f'Definition{{name:Name({labels.index(t["definition_name"])}),tile:None,clip:{i}}},\n'for i,t in enumerate(tiles))+'];\n'
 text+='pub(super) const CLIPS:[Animation<\'static>;22]=[\n'
 for t in tiles:text+=f'Animation{{frames:&F_{t["atlas"].upper()},width:350.,height:350.,fps:{float(t["fps"])!r},looping:{str(t["loop"]).lower()},start:0,end:None,reset:None,target:0}},\n'
 text+='];\n';text+='pub(super) const STYLES:[Style;22]=[\n'
 for t in tiles:text+='Style{'+f'overlay:{str(t["overlay"]).lower()},scale:{float(t["scale"])!r},offset:None,replace:{str(t["replace"]).lower()},remain_after_replace:{str(t["remain_after_replace"]).lower()},keep_overlay_visible:{str(t["keep_overlay_visible"]).lower()},reset_scale:{str(t["reset_scale"]).lower()}'+'},\n'
 text+='];\n';text+='pub(super) const SPINES:[&str;10]=['+','.join(json.dumps(t['key'])for t in d['spines'])+'];\n'
 text=subprocess.run(['rustfmt','+stable','--edition','2024','--emit','stdout'],input=text,text=True,capture_output=True,check=True).stdout
 p=ROOT/'src/symbol_catalog/generated.rs';assert not p.is_symlink() and p.parent.resolve().is_relative_to(ROOT)
 if a.write:p.parent.mkdir(exist_ok=True);p.write_text(text)
 else:assert p.read_text()==text,'Retained catalog generation drift'
 print(json.dumps({'tile_definitions':22,'tile_identities':start-1,'spine_names':10}))
if __name__=='__main__':main()

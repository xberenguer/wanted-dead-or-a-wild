#!/usr/bin/env python3
"""Compare/generate original atlas geometry; optionally verify downloaded inputs."""
from pathlib import Path
import argparse,hashlib,json,subprocess
ROOT=Path(__file__).resolve().parents[1]
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--write',action='store_true');ap.add_argument('--client',type=Path);ap.add_argument('--atlas-dir',action='append',type=Path,default=[]);args=ap.parse_args()
 source=json.loads((ROOT/'tests/fixtures/symbol_uv/source.json').read_text())
 for f in source['functions'].values():assert hashlib.sha256(f['source'].encode()).hexdigest()==f['sha256']
 if args.client:
  client=args.client.read_text();assert hashlib.sha256(client.encode()).hexdigest()==source['client_sha256']
  for f in source['functions'].values():assert client[f['offset']:f['offset']+len(f['source'])]==f['source']
 d=json.loads((ROOT/'tests/fixtures/symbol_uv/atlas.json').read_text());rows=d['regions'];assert len(rows)==629
 for name,a in d['atlases'].items():
  raw=bytes.fromhex(a['bytes']);assert hashlib.sha256(raw).hexdigest()==a['sha256']
  if args.atlas_dir:
   files=[p/(name+'.atlas')for p in args.atlas_dir if (p/(name+'.atlas')).is_file()];assert files,name;assert all(f.read_bytes()==raw for f in files),name
  # Independently reparse preserved source text, rejecting new atlas formats.
  regions=[];entry=None;sizes=[]
  for line in raw.decode().splitlines():
   if not line.strip():continue
   if line[0].isspace():
    k,v=line.strip().split(':',1);entry[k]=v.strip()
   elif line.startswith('size:'):sizes.append([int(v)for v in line.split(':')[1].split(',')])
   elif ':'not in line and not line.endswith('.png'):entry={'name':line};regions.append(entry)
  assert sizes==[a['size']]
  for r in (r for r in rows if r['atlas']==name):
   e=next(e for e in regions if e['name']==r['name'] and int(e['index'])==r['index']);assert e['rotate']=='false'
   for old,new in [('xy','xy'),('size','size'),('orig','original'),('offset','offset')]:assert [int(v)for v in e[old].split(',')]==r[new]
 assert [r['key']for r in rows[:21]]==list(range(65536,65557));assert [r['key']for r in rows[21:]]==list(range(1,609))
 code='// Generated from frozen original atlas bytes. See tests/fixtures/symbol_uv.\nuse super::Region;\n'
 for name,rs in [('STATIC',rows[:21]),('FRAMES',rows[21:])]:
  code+=f'pub(super) const {name}:[Region;{len(rs)}]=[\n'
  for r in rs:
   w,h=r['size'];ow,oh=r['original'];ox,oy=r['offset'];assert all(0<=v<65536 for v in [*r['xy'],w,h,ow,oh,*d['atlases'][r['atlas']]['size']]);assert -32768<=ox<32768 and -32768<=oh-h-oy<32768
   code+='Region{'+f'atlas:{d["atlases"][r["atlas"]]["size"]},xy:{r["xy"]},size:{r["size"]},offset:[{ox},{oh-h-oy}],original:{r["original"]}'+'},\n'
  code+='];\n'
 code=subprocess.run(['rustfmt','+stable','--edition','2024','--emit','stdout'],input=code,text=True,capture_output=True,check=True).stdout
 p=ROOT/'src/symbol_scene/uv/generated.rs';assert not p.is_symlink() and p.parent.resolve().is_relative_to(ROOT)
 if args.write:p.parent.mkdir(exist_ok=True);p.write_text(code)
 else:assert p.read_text()==code,'UV atlas generation drift'
 print(json.dumps({'atlases':len(d['atlases']),'regions':len(rows),'metadata_bytes':len(rows)*20}))
if __name__=='__main__':main()

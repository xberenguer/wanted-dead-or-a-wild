#!/usr/bin/env python3
"""Prepare the exact private QA baseline overlay in a fresh work directory.
Does not build firmware, access a serial device or write shared source/assets.
"""
from pathlib import Path
import argparse,hashlib,json,shutil,subprocess
here=Path(__file__).resolve().parent;repo=here.parents[2];work=repo.parents[1]/'work'
a=argparse.ArgumentParser(description=__doc__);a.add_argument('--output',type=Path,required=True);args=a.parse_args();out=args.output.expanduser().resolve()
assert out.is_relative_to(work.resolve()) and out!=work.resolve(),'output must be inside workspace work/'
assert not out.exists(),'fresh output required'
checks=json.loads((here/'source-checks.json').read_text());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for name,h in checks['source_sha256'].items():assert sha(repo/name)==h,'source differs from captured revision: '+name
assert sha(here/'qa-adapter.patch')==checks['qa_adapter_sha256'],'QA overlay differs'
# Resolving before mkdir rejects destinations escaping work through symlinks.
out.mkdir(parents=True);assert out.resolve().is_relative_to(work.resolve());trial=out/'trial';trial.mkdir()
for name in ['src','native','third_party']:shutil.copytree(repo/name,trial/name)
for name in ['Cargo.toml','Cargo.lock','build.rs']:shutil.copy2(repo/name,trial/name)
p=trial/'Cargo.toml';p.write_text(p.read_text()+'\n[workspace]\n')
(trial/'assets').symlink_to(repo/'assets',target_is_directory=True)
assert sha(here/'proposed-mapping.rs')==checks['proposed_mapping_sha256'],'proposal differs'
shutil.copy2(here/'proposed-mapping.rs',trial/'src/symbol_scene/raster/mapping.rs')
subprocess.run(['patch','--batch','-p1','-i',str(here/'qa-adapter.patch')],cwd=trial,check=True)
bench=trial/'firmware/src/region_bench';bench.mkdir(parents=True);shutil.copy2(here/'kernel.rs',bench/'mod.rs')
prior=here.parent/'v0.2.14-native-regions'
for name in ['cases.rs','golden.bin']:shutil.copy2(prior/name,bench/name)
shutil.copy2(prior/'sprites.bin',out/'sprites.bin')
host=out/'host';host.mkdir();shutil.copy2(here/'host-main.rs',host/'main.rs');shutil.copy2(here/'host-Cargo.toml',host/'Cargo.toml');shutil.copy2(here/'host-Cargo.lock',host/'Cargo.lock')
print('Prepared host-only reproduction at',host/'Cargo.toml')

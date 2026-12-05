#!/usr/bin/env python3
"""Stream five genuine v0.2.30 host clips; no USB or raw-frame bank."""
from pathlib import Path
import argparse,copy,hashlib,json,os,shutil,subprocess
import record

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--release-record',type=Path,default=record.ROOT/'release/current.json');p.add_argument('--target-dir',type=Path,required=True);a=p.parse_args();a.size=352;a.dither='none';a.seed='0x20261127'
 reserve=2*1024**3
 assert shutil.disk_usage(record.ROOT).free>=reserve,'Need2GiBstreamingreserve'
 env=dict(os.environ,CARGO_TARGET_DIR=str(a.target_dir.resolve()),CARGO_INCREMENTAL='0')
 subprocess.run(['cargo','+stable','build','--offline','--locked','--release','--manifest-path',str(record.HERE/'Cargo.toml')],env=env,check=True)
 binary=a.target_dir.resolve()/'release/wanted-gameplay-recorder';record.SCENARIOS['dead']['start']=810;results=[]
 def run(name):
  assert shutil.disk_usage(record.ROOT).free>=reserve,'Stopbeforeencoding:2GiBreserve'
  r=record.run_one(name,a,binary);assert r['bytes']<=10*1024**2
  r.update(recorder_snapshot_commit=r['source_commit'],capture_driver='docs/media/recorder/checkpoint_v030.py',capture_driver_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),native_installation_status='not_installed; compiled reference only')
  results.append(r);print(r['file'],r['bytes'],r['gif_duration_ms'],r['phase_frame_counts'],flush=True)
 for name in ['normal','duel','train','dead']:run(name)
 # Archive the exact first Duel trace before the second continuous window uses
 # the same simulator scenario. Only its archive filename changes, not bytes.
 duel=results[1]
 for field,suffix in [('trace_file','duel-excerpt.ndjson'),('encoder_log_file','duel-excerpt-encoder.log')]:
  src=record.MEDIA/duel[field];dst=src.with_name(suffix);shutil.copy2(src,dst);duel[field]=str(dst.relative_to(record.MEDIA))
 rows=[json.loads(x)for x in(record.MEDIA/duel['trace_file']).read_text().splitlines()]
 summary=next(x['frame']for x in rows if x.get('type')=='frame'and x['mode']=='Duel'and x['phase']=='Summary')
 record.SCENARIOS['duel']=dict(start=max(0,summary-3),frames=126,simulate=max(1800,summary+150),file='host-bonus-return.gif',caption='Continuous purchased Duel result, scene fade, Base restore and automatic paid-spin continuation')
 run('duel');assert results[-1]['phase_frame_counts'].get('Duel/Summary',0)>0 and results[-1]['phase_frame_counts'].get('Base/Spin',0)>0
 assert sum(x['source_duration_ms']for x in results)==77_200
 (record.MEDIA/'animations.json').write_text(json.dumps({'schema':1,'scope':'Continuous deterministic HOST gameplay; no physical footage, audio or hardwareFPS claim. All input, timing and source/build bindings retained.','animations':results},indent=2)+'\n')
if __name__=='__main__':main()

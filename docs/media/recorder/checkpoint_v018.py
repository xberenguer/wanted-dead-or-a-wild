#!/usr/bin/env python3
"""Record the v0.2.18 correction with a bounded streaming disk reserve."""
from pathlib import Path
import argparse,hashlib,json,os,shutil,subprocess
import record

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--release-record',type=Path,default=record.ROOT/'release/current.json');p.add_argument('--target-dir',type=Path,required=True);a=p.parse_args();a.size=352;a.dither='none';a.seed='0x20261127'
 # The original two-second result countup lengthens the Dead summary. Keep a
 # continuous21second excerpt through its automatic paid-Base continuation.
 record.SCENARIOS['dead']['start']=810
 minimum=2*1024**3
 assert shutil.disk_usage(record.ROOT).free>=minimum,'Need2GiBstreamingreserve'
 env=dict(os.environ,CARGO_TARGET_DIR=str(a.target_dir.resolve()),CARGO_INCREMENTAL='0')
 subprocess.run(['cargo','+stable','build','--offline','--locked','--release','--manifest-path',str(record.HERE/'Cargo.toml')],env=env,check=True)
 binary=a.target_dir.resolve()/'release/wanted-gameplay-recorder';results=[]
 for name in ['normal','duel','train','dead']:
  assert shutil.disk_usage(record.ROOT).free>=minimum,'Stopbeforeencodinganotherclip:2GiBreserve'
  r=record.run_one(name,a,binary);assert r['bytes']<=10*1024**2;r['recorder_snapshot_commit']=r['source_commit'];r['capture_driver']='docs/media/recorder/checkpoint_v018.py';r['capture_driver_sha256']=hashlib.sha256(Path(__file__).read_bytes()).hexdigest();results.append(r);print(name,r['bytes'],r['gif_duration_ms'],r['phase_frame_counts'],flush=True)
 (record.MEDIA/'animations.json').write_text(json.dumps({'schema':1,'scope':'Actual continuous deterministic host gameplay, separate from physical/native footage or FPS. Versioned source/actions/timings retained.','animations':results},indent=2)+'\n')
if __name__=='__main__':main()

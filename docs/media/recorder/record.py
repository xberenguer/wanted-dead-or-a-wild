#!/usr/bin/env python3
"""Pipe the unchanged Rust port's timed host frames to FFmpeg. No frame bank.
Python standard library only. FFmpeg/ffprobe and stable Rust are prerequisites.
"""
from pathlib import Path
import argparse,collections,hashlib,json,os,shutil,struct,subprocess,sys
HERE=Path(__file__).resolve().parent;ROOT=HERE.parents[2];MEDIA=HERE.parent
SCENARIOS={'normal':{'start':72,'frames':360,'simulate':432,'file':'host-paid-spins.gif','caption':'Normal paid spins, real deterministic port outcomes'},'duel':{'start':72,'frames':660,'simulate':1800,'file':'host-duel-at-dawn.gif','caption':'Purchased Duel at Dawn excerpt: intro, free spins and genuine VS'},'train':{'start':675,'frames':600,'simulate':1800,'file':'host-train-sticky-wilds.gif','caption':'Purchased Train excerpt with naturally generated sticky Wilds'},'dead':{'start':750,'frames':630,'simulate':3600,'file':'host-dead-mans-hand.gif','caption':"Dead Man's Hand collection finale and complete Showdown"}}
def sha(b):return hashlib.sha256(b).hexdigest()
def check_production(record):
 files=record['source_files']
 if not files:raise ValueError('Empty production fingerprint set')
 for name,digest in files.items():
  path=(ROOT/name).resolve()
  if not path.is_relative_to(ROOT) or sha(path.read_bytes())!=digest:raise ValueError('Production source differs: '+name)
def gif_info(path):
 b=path.read_bytes();assert b[:6]in[b'GIF87a',b'GIF89a'];width,height=struct.unpack_from('<HH',b,6);at=13;packed=b[10]
 if packed&128:at+=3*(1<<((packed&7)+1))
 frames=0;delays=[];delay=0
 def blocks(n):
  while True:
   length=b[n];n+=1
   if not length:return n
   n+=length
 while at<len(b):
  marker=b[at];at+=1
  if marker==0x3b:break
  if marker==0x21:
   label=b[at];at+=1
   if label==0xf9:
    assert b[at]==4;delay=struct.unpack_from('<H',b,at+2)[0]*10
   at=blocks(at)
  elif marker==0x2c:
   descriptor=b[at:at+9];at+=9
   if descriptor[8]&128:at+=3*(1<<((descriptor[8]&7)+1))
   at+=1;at=blocks(at);frames+=1;delays.append(delay);delay=0
  else:raise ValueError(f'UnexpectedGIFmarker{marker}at{at-1}')
 return {'width':width,'height':height,'frames':frames,'duration_ms':sum(delays),'delays_ms':delays}
def run_one(name,args,binary):
 spec=SCENARIOS[name];trace=HERE/'traces'/f'{name}.ndjson';log=HERE/'traces'/f'{name}-encoder.log';dest=MEDIA/spec['file'];trace.parent.mkdir(exist_ok=True)
 current=json.loads(args.release_record.read_text());native=current['firmware']['sha256'];source_record=ROOT/current['source']['fingerprints'];production_sha=sha(source_record.read_bytes());seed=int(args.seed,0)
 production=json.loads(source_record.read_text());check_production(production)
 command=[str(binary),'--scenario',name,'--seed',str(seed),'--start-frame',str(spec['start']),'--frames',str(spec['frames']),'--simulate-frames',str(spec['simulate']),'--trace',str(trace),'--native-reference',native]
 filt=f'[0:v]scale={args.size}:{args.size}:flags=lanczos,split[a][b];[a]palettegen=max_colors=255:stats_mode=diff[p];[b][p]paletteuse=dither={args.dither}:bayer_scale=3:diff_mode=rectangle'
 encoder=['ffmpeg','-hide_banner','-loglevel','warning','-nostdin','-y','-f','rawvideo','-pixel_format','rgb24','-video_size','466x466','-framerate','30','-i','pipe:0','-filter_complex',filt,'-fps_mode','passthrough','-loop','0',str(dest)]
 with log.open('wb')as logs:
  ff=subprocess.Popen(encoder,stdin=subprocess.PIPE,stderr=logs,cwd=ROOT);rec=subprocess.Popen(command,stdout=ff.stdin,stderr=logs,cwd=ROOT);ff.stdin.close();rec_code=rec.wait();ff_code=ff.wait()
 assert rec_code==0 and ff_code==0,(name,rec_code,ff_code,log)
 check_production(production)
 records=[json.loads(line)for line in trace.read_text().splitlines()];head=records[0];end=records[-1];captured=[r for r in records if r.get('type')=='frame'and r['captured']];assert len(captured)==spec['frames']==end['input_frames'];assert end['vs_errors']==0 and end['cue_overflows']==0
 info=gif_info(dest);expected=spec['frames']*1000//30
 # GIF has10ms timinggranularity. Inputwindowsarewhole100msmultiples; demand
 # exacttotal ratherthanadvertising30FPSwhenencodedplaybackwasretimed.
 assert info['duration_ms']==expected,('GIFdurationmismatch',info['duration_ms'],expected)
 assert info['width']==info['height']==args.size
 actions=[r for r in records if r['type']=='action'];stake=actions[-1]['stake_minor'];buy=[r for r in actions if r['action']=='GameBuyAtDisplayedStake'];cost=buy[0]['credits_before']-buy[0]['credits_after_action']if buy else 0
 phase_counts=dict(collections.Counter(r['mode']+'/'+r['phase']for r in captured));assert not any(r['cue_overflows']for r in records if r['type']=='frame')
 source_files={str(p.relative_to(ROOT)):sha(p.read_bytes())for p in sorted((ROOT/'src').glob('*.rs'))};source_files.update({str(p.relative_to(ROOT)):sha(p.read_bytes())for p in sorted((ROOT/'firmware/src').glob('*.rs'))});recorder_files={str(p.relative_to(ROOT)):sha(p.read_bytes())for p in sorted(HERE.rglob('*'))if p.is_file()and'target'not in p.parts and'traces'not in p.parts and'__pycache__'not in p.parts}
 return {'file':spec['file'],'sha256':sha(dest.read_bytes()),'bytes':dest.stat().st_size,'caption':spec['caption'],'recording_environment':'same-core offline HOST render, not physical device capture','scenario':name,'seed':seed,'source_fps':30,'input_frames':spec['frames'],'source_start_ms':spec['start']*1000//30,'source_duration_ms':expected,'gif_duration_ms':info['duration_ms'],'encoded_frames':info['frames'],'encoded_delay_ms_counts':dict(collections.Counter(info['delays_ms'])),'warmup_rendered_every_frame':True,'dimensions':[args.size,args.size],'source_dimensions':[466,466],'pixel_conversion':f'RGB565LEchannels expanded byexactbitreplication, then explicitLanczosdownscale andGIF255colorpalette,dither={args.dither}; GIFisnotlosslessRGB565','gif_delay_note':'GIF10msgranularity produces30/40msdelays; unchangedframesmaymerge. Sumisexactsourcewindowduration; nospeedup.','trace_file':str(trace.relative_to(MEDIA)),'trace_sha256':sha(trace.read_bytes()),'encoder_log_file':str(log.relative_to(MEDIA)),'encoder_log_sha256':sha(log.read_bytes()),'encoder_args':encoder[1:],'ffmpeg_version':subprocess.check_output(['ffmpeg','-version'],text=True).splitlines()[0],'source_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'production_fingerprints_file':str(source_record.relative_to(ROOT)),'production_fingerprints_sha256':production_sha,'native_build_sha256':native,'native_build_sha256_reference_only':True,'production_source_commit':current['source']['commit'],'source_files_sha256':source_files,'recorder_files_sha256':recorder_files,'audio':'SilentGIF. Gameeventqueueisdrainedandlogged; audioMixerisnotrecorded.','stake_minor':stake,'funding_minor':500000,'buy_cost_minor':cost,'actions':actions,'phase_frame_counts':phase_counts,'max_sticky_cells':max(r['sticky_mask'].bit_count()for r in captured),'max_started_duels':max(r['duel_count']for r in captured),'all_simulated_feature_returned_to_base':end['feature_returned_to_base'],'simulation_frames':spec['simulate'],'limits':['Continuousdocumentedexcerptofactualportplay, notallfeaturestagesareinsideeachGIF','Fixed30FPSsourceclockdoesnotmeasurephysicaldeviceFPSorhostrealtimerenderperformance','Deterministicseedcuratedforexplanation; nohand-setgrid/results/multipliers orforcedQAcommands','Portusesprovisionallocalmath, notverifiedoriginalHacksawodds','Installednativeimageunchanged; compiledhostrendererusesactualnativeVS/stickywrappersandcommittedassets']}
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('scenarios',nargs='*',choices=list(SCENARIOS),default=list(SCENARIOS));p.add_argument('--size',type=int,default=352);p.add_argument('--seed',default='0x20261127');p.add_argument('--dither',choices=['none','bayer'],default='none');p.add_argument('--target-dir',type=Path,default=ROOT/'target/gameplay-recorder');p.add_argument('--release-record',type=Path,default=ROOT/'release/current.json',help='Explicit production build context for a pending checkpoint; does not publish it');a=p.parse_args();assert a.size in[233,352,466];assert shutil.disk_usage(ROOT).free>=10*1024**3,'Need10GiBfreebeforebuild/encode';env=dict(os.environ,CARGO_TARGET_DIR=str(a.target_dir.resolve()));subprocess.run(['cargo','+stable','build','--locked','--release','--manifest-path',str(HERE/'Cargo.toml')],env=env,check=True);binary=a.target_dir.resolve()/'release/wanted-gameplay-recorder';manifest_path=MEDIA/'animations.json';old=json.loads(manifest_path.read_text())if manifest_path.exists()else{'schema':1,'scope':'Actualtimedhostgameplayrecordings. SeparatefromnativePNGs/physicalFPS. No syntheticoutcomesequences.','animations':[]}
 for name in a.scenarios:
  result=run_one(name,a,binary);old['animations']=[x for x in old['animations']if x['scenario']!=name]+[result];manifest_path.write_text(json.dumps(old,indent=2)+'\n');print(name,result['bytes'],result['gif_duration_ms'],result['phase_frame_counts'],flush=True)
if __name__=='__main__':main()

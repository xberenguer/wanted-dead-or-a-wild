"""Prepare an isolated finite diagnostic, leaving shared source assets read-only."""
from pathlib import Path
import gzip, hashlib, json, shutil
W=Path(__file__).resolve().parent; B=W.parents[1]; OLD=B/'work/artwork-float-pipeline'; SOURCE=B/'outputs/wanted-round'; R=W/'trial'
VERSION='0.2.16-art-speed.1'
assert not R.exists() and W.resolve().is_relative_to(B/'work')
def own(p):
    assert p.resolve().is_relative_to(W)
    return p
shutil.copytree(OLD/'trial',own(R),symlinks=True,ignore=shutil.ignore_patterns('__pycache__','release'))
shutil.rmtree(own(R/'src'));shutil.copytree(SOURCE/'src',own(R/'src'))
for rel in ['Cargo.toml','Cargo.lock','firmware/Cargo.toml','firmware/Cargo.lock']:
    p=own(R/rel);old=p.read_text();assert '0.2.16-artwork.1' in old;p.write_text(old.replace('0.2.16-artwork.1',VERSION))
P=own(R/'firmware/src/raster_probe');shutil.rmtree(P);P.mkdir()
for name in ['kernel.rs','paged.rs','blend.rs','pages.bin']:
    shutil.copyfile(W/name,own(P/('mod.rs' if name=='kernel.rs' else name)))
shutil.copyfile(SOURCE/'tests/fixtures/gpu_profile/cases.bin',own(P/'cases.bin'))
shutil.copyfile(SOURCE/'tests/fixtures/gpu_artwork/texels.bin',own(P/'texels.bin'))
golden=gzip.decompress((OLD/'byte-control/frame.rgba.gz').read_bytes());assert hashlib.sha256(golden).hexdigest()=='3699edb849d5333dd38968f7d752c32c226f8bcf93c6b9806d4646628d86795c';own(P/'golden.rgba').write_bytes(golden)
p=own(R/'firmware/src/main.rs');s=p.read_text();start=s.index('                            esp_println::println!("WANTED ART begin');end=s.index('                            dirty=true;',start)
replacement='''                            let normalization_errors=raster_probe::normalization_differences();
                            let (timer_min,timer_max,timer_sum)=raster_probe::timer_pairs();
                            esp_println::println!("WANTED SPEED begin cases=25 frame_bytes={} fcr={} fsr={} normalization_errors={} timer_pairs=8192 timer_min={} timer_max={} timer_sum={} scope=genuine_rgba8_cpu_core0",PIXELS*4,fcr,fsr,normalization_errors,timer_min,timer_max,timer_sum);
                            let mut all_equal=true;
                            for pass in 0..10 {
                                let mode=[0,1,2,3,3,2,1,0,0,3][pass];let profile=pass>=8;
                                macro_rules! measure{($m:literal,$p:literal)=>{raster_probe::measure::<$m,$p>(raster_frame,||Instant::now().duration_since_epoch().as_micros(),||sound.pump())};}
                                let r=match(mode,profile){(0,false)=>measure!(0,false),(1,false)=>measure!(1,false),(2,false)=>measure!(2,false),(3,false)=>measure!(3,false),(0,true)=>measure!(0,true),(3,true)=>measure!(3,true),_=>unreachable!()};
                                let equal=r.errors==0&&r.hash==raster_probe::expected_hash()&&r.compared==PIXELS as u32&&r.mismatches==0;all_equal &=equal;
                                let hash=raster_probe::hex_hash(r.hash);let c=&r.counts;let s=&c.stages;
                                esp_println::println!("WANTED SPEED pass={} mode={} profile={} render_us={} render_cycles={} digest_us={} fragments={} shaded={} triangles={} polls={} fetches={} compared={} mismatches={} coverage_mismatches={} max_channel_delta={} nonzero={} errors={} equal={} sha256={}",pass,mode,profile,r.render_us,r.render_cycles,r.digest_us,c.fragments,c.shaded,c.triangles,c.polls,c.fetches,r.compared,r.mismatches,r.coverage_mismatches,r.max_channel_delta,r.nonzero,r.errors,equal,core::str::from_utf8(&hash).unwrap());
                                esp_println::println!("WANTED SPEED stages pass={} clear={} setup={} draw={} callback={} map={} sample={} fetch={} blend={} poll={} callback_poll={}",pass,s.clear,s.setup,s.draw,s.callback,s.map,s.sample,s.fetch,s.blend,s.poll,s.callback_poll);
                            }
                            let fcr_after=raster_probe::read_fcr();raster_probe::restore_fsr(fsr);let restored=raster_probe::read_fsr();power.amplifier(true);
                            esp_println::println!("WANTED SPEED result=true all_equal={} fcr_before={} fcr_after={} fsr_before={} fsr_restored={} fps_claim=false",all_equal,fcr,fcr_after,fsr,restored);
'''
p.write_text(s[:start]+replacement+s[end:])
s=(OLD/'control.py').read_text().replace("BASE/'work/gpu-coordinate-precision/control.py'","BASE/'work/artwork-float-pipeline/control.py'").replace('artwork_previous_control','speed_previous_control').replace("VERSION='0.2.16-artwork.1'",f"VERSION='{VERSION}'").replace("INSTALL_RUN='artwork-profile-20261128'","INSTALL_RUN='art-speed-profile-20261128'")
s=s.replace("a=u.GUARD/'runs/interpolation-profile-20261128';b=u.GUARD/'runs/restore-v016-interpolation-20261128'","a=u.GUARD/'runs/artwork-profile-20261128';b=u.GUARD/'runs/restore-v016-artwork-20261128'").replace('1288fe0e0eb0de1971c19566cae0c72eed07708fd6086fdf28a312d5865b6369','c090e30f5f0663313016a483d49e32d1c9dc0d978e1df771fabcb4159209b48e').replace('b0d1aa15829f300aba7431973fef4f57b2f5218f09faed3ccf854a0c4882f303','22c57fa6c657a48acde866499c7e0d4946daea1e6d01f664ece75390ba5b8ae3').replace('previous interpolation','previous artwork')
own(W/'control.py').write_text(s)
for name in ['run.py','verify_restored.py','test_control.py']:
    s=(OLD/name).read_text().replace('artwork-profile-20261128','art-speed-profile-20261128').replace('restore-v016-artwork-20261128','restore-v016-art-speed-20261128');own(W/name).write_text(s)
print('Prepared isolated four-mode exact-artwork speed diagnostic.')

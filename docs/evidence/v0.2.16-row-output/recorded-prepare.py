from pathlib import Path
import shutil
W=Path(__file__).resolve().parent;B=W.parents[1];OLD=B/'work/artwork-gather';R=W/'trial';V='0.2.16-output.1'
assert not R.exists()
def own(p):assert p.resolve().is_relative_to(W);return p
s=(W/'render.rs').read_text().replace('../artwork-gather/trial/firmware/src/raster_probe/','')
s=s.replace('fn scene()->','fn scene(poll:&mut impl FnMut())->').replace('scene[case]=Some(Tile{program,triangles});','scene[case]=Some(Tile{program,triangles});poll();')
s=s.replace('let scene=scene()?;','let scene=scene(&mut poll)?;')
s=s.replace('pub fn full(frame:&mut[u32;PIXELS])','pub fn full(frame:&mut[u32;PIXELS],mut poll:impl FnMut())')
s=s.replace('frame.fill(0);let mut counts=Counts::default();','for chunk in frame.chunks_mut(2048){chunk.fill(0);poll();}let mut counts=Counts::default();')
s=s.replace('counts.fragments+=tri.draw(|x,y,domain|{','let rendered=tri.draw(|x,y,domain|{counts.fragments+=1;if counts.fragments%256==0{poll();}')
s=s.replace('counts.fragments+=tri.draw_row(y,|x,py,domain|{','let rendered=tri.draw_row(y,|x,py,domain|{counts.fragments+=1;if counts.fragments%256==0{poll();}')
s=s.replace('}).map_err(|_|())?;}}','}).map_err(|_|())?;let _=rendered;}}')
s+='''
/// Forward in-place conversion: every source pair is read before its earlier destination.
pub fn pack(frame:&mut[u32;PIXELS],mut poll:impl FnMut()){
 for y in 0..466{for pair in 0..233{let i=y*466+pair*2;let value=u32::from(rgb565(frame[i]))|(u32::from(rgb565(frame[i+1]))<<16);frame[y*233+pair]=value;}poll();}
}
'''
own(W/'native-render.rs').write_text(s)
shutil.copytree(OLD/'trial',own(R),symlinks=True,ignore=shutil.ignore_patterns('__pycache__','release'))
for rel in ['Cargo.toml','Cargo.lock','firmware/Cargo.toml','firmware/Cargo.lock']:
 p=own(R/rel);s=p.read_text();assert '0.2.16-gather.1'in s;p.write_text(s.replace('0.2.16-gather.1',V))
shutil.copyfile(W/'profile/src/symbol_scene/gpu_profile.rs',own(R/'src/symbol_scene/gpu_profile.rs'))
shutil.rmtree(own(R/'src/symbol_scene/gpu_profile'));shutil.copytree(W/'profile/src/symbol_scene/gpu_profile',own(R/'src/symbol_scene/gpu_profile'))
P=own(R/'firmware/src/raster_probe');shutil.rmtree(P);P.mkdir()
for src,dest in [(W/'kernel.rs','mod.rs'),(W/'native-render.rs','render.rs'),(OLD/'oracle.rs','oracle.rs')]:shutil.copyfile(src,own(P/dest))
for n in ['cases.bin','pages.bin','paid.rle']:shutil.copyfile(OLD/'trial/firmware/src/raster_probe'/n,own(P/n))
p=own(R/'firmware/src/main.rs');s=p.read_text();a=s.index('                            esp_println::println!("WANTED GATHER begin');z=s.index('                            dirty=true;',a)
s=s[:a]+'''                            esp_println::println!("WANTED OUTPUT begin cases=25 frame_bytes={} fcr={} fsr={} scope=genuine_rgb565_cpu_core0",PIXELS*4,fcr,fsr);
                            let mut all_equal=true;
                            for pass in 0..4{
                                let mode=[0,1,1,0][pass];
                                let r=if mode==0{raster_probe::measure::<false>(raster_frame,||Instant::now().duration_since_epoch().as_micros(),||sound.pump())}else{raster_probe::measure::<true>(raster_frame,||Instant::now().duration_since_epoch().as_micros(),||sound.pump())};
                                let equal=r.errors==0&&r.compared==PIXELS as u32&&r.mismatches==0;all_equal &=equal;let hash=raster_probe::hex_hash(r.hash);let c=&r.counts;
                                esp_println::println!("WANTED OUTPUT pass={} mode={} render_us={} render_cycles={} digest_us={} fragments={} shaded={} rows={} polls={} logical_taps={} compared={} mismatches={} errors={} equal={} sha256={}",pass,mode,r.render_us,r.render_cycles,r.digest_us,c.fragments,c.shaded,c.rows,r.polls,c.taps,r.compared,r.mismatches,r.errors,equal,core::str::from_utf8(&hash).unwrap());
                            }
                            let validation=raster_probe::validate(raster_frame,||sound.pump());
                            esp_println::println!("WANTED OUTPUT validate rgba8_pixels={} mismatches={} errors={} scope=untimed_correctness",validation.compared,validation.mismatches,validation.errors);
                            let fcr_after=raster_probe::read_fcr();raster_probe::restore_fsr(fsr);let restored=raster_probe::read_fsr();power.amplifier(true);
                            esp_println::println!("WANTED OUTPUT result=true all_equal={} rgba8_equal={} fcr_before={} fcr_after={} fsr_before={} fsr_restored={} fps_claim=false",all_equal,validation.errors==0&&validation.compared==PIXELS as u32*2&&validation.mismatches==0,fcr,fcr_after,fsr,restored);
''' +s[z:];p.write_text(s)
s=(OLD/'control.py').read_text().replace("BASE/'work/artwork-composition/control.py'","BASE/'work/artwork-gather/control.py'").replace('gather_previous_control','output_previous_control').replace("VERSION='0.2.16-gather.1'",f"VERSION='{V}'").replace("INSTALL_RUN='gather-profile-20261128'","INSTALL_RUN='output-profile-20261128'")
s=s.replace("a=u.GUARD/'runs/composition-profile-20261128';b=u.GUARD/'runs/restore-v016-composition-20261128'","a=u.GUARD/'runs/gather-profile-20261128';b=u.GUARD/'runs/restore-v016-gather-20261128'").replace('a63ba8f2948a36034f63b02b2b995d517f898e9761c7b6f7f70ef3c32949192c','376313c6ceeb7ac1336d09a71a75b5b455109bb241f542480fec4325fc29f4ec').replace('previous composition','previous gather')
own(W/'control.py').write_text(s)
for n in ['run.py','verify_restored.py','test_control.py']:
 s=(OLD/n).read_text().replace('gather-profile-20261128','output-profile-20261128').replace('restore-v016-gather-20261128','restore-v016-output-20261128');own(W/n).write_text(s)
print('Prepared isolated output comparison; no device calls.')

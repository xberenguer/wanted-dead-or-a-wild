from pathlib import Path
import shutil
W=Path(__file__).resolve().parent;B=W.parents[1];OLD=B/'work/row-output';R=W/'trial';SOURCE=B/'outputs/wanted-round';V='0.2.16-certified.1'
assert not R.exists()
def own(p):assert p.resolve().is_relative_to(W);return p
s=(OLD/'native-render.rs').read_text();a=s.index('#[inline(never)]pub fn full');z=s.index('/// The row callback',a);s=s[:a]+s[z:];s=s[:s.index('/// Forward in-place conversion')]
s=s.replace('pub fn rows(','pub fn rows<const MODE:u8>(').replace('pub taps:usize}','pub taps:usize,pub routes:[u32;3]}')
old='let color=sampling::linear_rgba8([2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?;row[x]=u32::from_le_bytes(sampling::source_over_rgba8(row[x].to_le_bytes(),color).map_err(|_|())?);'
new='''let destination=row[x].to_le_bytes();let(out,route)=if MODE==0{let color=sampling::linear_rgba8([2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?;(sampling::source_over_rgba8(destination,color).map_err(|_|())?,super::certified::Route::Float)}else if MODE==1{super::certified::linear_over::<false,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?}else{super::certified::linear_over::<true,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?};counts.routes[route as usize]+=1;row[x]=u32::from_le_bytes(out);'''
assert old in s;s=s.replace(old,new);own(W/'render.rs').write_text(s)
s=(OLD/'kernel.rs').read_text().replace('pub mod render;','pub mod render;\npub mod certified;\npub mod selftest;').replace('const ROW:bool','const MODE:u8')
a=s.index(' let drawn=');z=s.index(' let render_cycles=',a);s=s[:a]+''' let drawn={let mut pump=||{poll();polls+=1;};render::rows::<MODE>(frame,|_,_|Ok(()),&mut pump)};
''' +s[z:]
s=s.replace('Ok(mut c)=>{if !ROW{c.rows=466;}Report','Ok(c)=>{Report')
a=s.index(' let mut r=Validation::default();',s.index('pub fn validate'))
s=s[:a]+''' let mut r=Validation::default();
 for mode in 0..3{
  let mut expected=match oracle::Oracle::<1>::new(PAID,0){Ok(v)=>v,Err(())=>{r.errors+=1;return r;}};
  let mut inspect=|_:usize,row:&[u32;466]|{for &p in row{let v=expected.next()?;r.compared+=1;r.mismatches+=u32::from(p!=v[0]);}Ok(())};
  let result=match mode{0=>render::rows::<0>(frame,&mut inspect,&mut poll),1=>render::rows::<1>(frame,&mut inspect,&mut poll),2=>render::rows::<2>(frame,&mut inspect,&mut poll),_=>unreachable!()};
  if result.is_err()||!expected.finished(){r.errors+=1;return r;}
 }r
}
''';own(W/'kernel.rs').write_text(s)
shutil.copytree(OLD/'trial',own(R),symlinks=True,ignore=shutil.ignore_patterns('__pycache__','release'))
shutil.rmtree(own(R/'src'));shutil.copytree(SOURCE/'src',own(R/'src'))
for rel in ['Cargo.toml','Cargo.lock','firmware/Cargo.toml','firmware/Cargo.lock']:
 p=own(R/rel);s=p.read_text();assert '0.2.16-output.1'in s;p.write_text(s.replace('0.2.16-output.1',V))
P=own(R/'firmware/src/raster_probe');shutil.rmtree(P);P.mkdir()
for src,dest in [(W/'kernel.rs','mod.rs'),(W/'render.rs','render.rs'),(W/'certified.rs','certified.rs'),(W/'selftest.rs','selftest.rs'),(OLD/'oracle.rs','oracle.rs')]:shutil.copyfile(src,own(P/dest))
for n in ['cases.bin','pages.bin','paid.rle']:shutil.copyfile(OLD/'trial/firmware/src/raster_probe'/n,own(P/n))
p=own(R/'firmware/src/main.rs');s=p.read_text();a=s.index('                            esp_println::println!("WANTED OUTPUT begin');z=s.index('                            dirty=true;',a)
s=s[:a]+'''                            esp_println::println!("WANTED CERTIFIED begin cases=25 frame_bytes={} fcr={} fsr={} scope=genuine_rgb565_cpu_core0",PIXELS*4,fcr,fsr);
                            let mut all_equal=true;
                            for pass in 0..6{
                                let mode=[0,1,2,2,1,0][pass];
                                macro_rules! measure{($m:literal)=>{raster_probe::measure::<$m>(raster_frame,||Instant::now().duration_since_epoch().as_micros(),||sound.pump())};}
                                let r=match mode{0=>measure!(0),1=>measure!(1),2=>measure!(2),_=>unreachable!()};
                                let equal=r.errors==0&&r.compared==PIXELS as u32&&r.mismatches==0;all_equal &=equal;let hash=raster_probe::hex_hash(r.hash);let c=&r.counts;
                                esp_println::println!("WANTED CERTIFIED pass={} mode={} render_us={} render_cycles={} digest_us={} fragments={} shaded={} rows={} polls={} logical_taps={} route_float={} route_transparent={} route_opaque={} compared={} mismatches={} errors={} equal={} sha256={}",pass,mode,r.render_us,r.render_cycles,r.digest_us,c.fragments,c.shaded,c.rows,r.polls,c.taps,c.routes[0],c.routes[1],c.routes[2],r.compared,r.mismatches,r.errors,equal,core::str::from_utf8(&hash).unwrap());
                            }
                            let validation=raster_probe::validate(raster_frame,||sound.pump());
                            esp_println::println!("WANTED CERTIFIED validate rgba8_pixels={} mismatches={} errors={} scope=untimed_correctness",validation.compared,validation.mismatches,validation.errors);
                            let check=raster_probe::selftest::run(||sound.pump());
                            esp_println::println!("WANTED CERTIFIED selftest checked={} mismatches={} route_float={} route_transparent={} route_opaque={} environment_checks={} environment_errors={} scope=untimed_correctness",check.checked,check.mismatches,check.routes[0],check.routes[1],check.routes[2],check.environment_checks,check.environment_errors);
                            let fcr_after=raster_probe::read_fcr();raster_probe::restore_fsr(fsr);let restored=raster_probe::read_fsr();power.amplifier(true);
                            esp_println::println!("WANTED CERTIFIED result=true all_equal={} rgba8_equal={} selftest_equal={} fcr_before={} fcr_after={} fsr_before={} fsr_restored={} fps_claim=false",all_equal,validation.errors==0&&validation.compared==PIXELS as u32*3&&validation.mismatches==0,check.checked>20000&&check.mismatches==0&&check.environment_errors==0,fcr,fcr_after,fsr,restored);
''' +s[z:];p.write_text(s)
s=(OLD/'control.py').read_text().replace("BASE/'work/artwork-gather/control.py'","BASE/'work/row-output/control.py'").replace('output_previous_control','certified_previous_control').replace("VERSION='0.2.16-output.1'",f"VERSION='{V}'").replace("INSTALL_RUN='output-profile-20261128'","INSTALL_RUN='certified-profile-20261128'")
s=s.replace("a=u.GUARD/'runs/gather-profile-20261128';b=u.GUARD/'runs/restore-v016-gather-20261128'","a=u.GUARD/'runs/output-profile-20261128';b=u.GUARD/'runs/restore-v016-output-20261128'").replace('376313c6ceeb7ac1336d09a71a75b5b455109bb241f542480fec4325fc29f4ec','4e02cb61d574c82caf8256a5892313baa8d3704748b5944930bece0477954165').replace('f43bf88ffe1baf0b5f61639cf780f9db9a54ee65e133f2b21f4a75fe5c6c901f','01ac65c65e76d85b2ee0913257d8ee4ceea73caea46fec604b5be0f0d9636319').replace('previous gather','previous output')
own(W/'control.py').write_text(s)
for n in ['run.py','verify_restored.py','test_control.py']:
 s=(OLD/n).read_text().replace('output-profile-20261128','certified-profile-20261128').replace('restore-v016-output-20261128','restore-v016-certified-20261128');own(W/n).write_text(s)
print('Prepared isolated three-mode certified-filter trial; zero device calls.')

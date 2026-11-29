from pathlib import Path
import shutil
OLD=Path(__file__).resolve().parent;B=OLD.parents[1];W=B/'work/certified-filter32';assert not W.exists();W.mkdir();R=W/'trial'
def own(p):assert p.resolve().is_relative_to(W);return p
shutil.copytree(OLD/'trial',own(R),symlinks=True,ignore=shutil.ignore_patterns('__pycache__','release'))
for rel in ['Cargo.toml','Cargo.lock','firmware/Cargo.toml','firmware/Cargo.lock']:
 p=own(R/rel);s=p.read_text();assert '0.2.16-certified.1'in s;p.write_text(s.replace('0.2.16-certified.1','0.2.16-certified.2'))
s=(OLD/'certified.rs').read_text().replace('linear_over<const CERT:bool,E>','linear_over<const CERT:bool,const NARROW:bool,E>').replace('resolve::<CERT>','resolve::<CERT,NARROW>').replace('resolve<const CERT:bool>','resolve<const CERT:bool,const NARROW:bool>').replace('pub fn certify_channel(','pub fn certify_channel<const NARROW:bool>(').replace('certify_channel(taps.map','certify_channel::<NARROW>(taps.map')
a=s.index(' let q=1u64<<24;');z=s.index('let high=',a)
s=s[:a]+''' let ideal=if NARROW{
  let q=1u32<<24;
  // Each term and the sum fit u32: a,b <=255Q. Fractions are certified <=Q.
  let a=u32::from(t[0])*(q-x)+u32::from(t[1])*x;
  let b=u32::from(t[2])*(q-x)+u32::from(t[3])*x;
  u64::from(a)*u64::from(q-y)+u64::from(b)*u64::from(y)
 }else{
  let q=1u64<<24;let x=x as u64;let y=y as u64;
  let a=u64::from(t[0])*(q-x)+u64::from(t[1])*x;
  let b=u64::from(t[2])*(q-x)+u64::from(t[3])*x;
  a*(q-y)+b*y
 };''' +s[z:];own(W/'certified.rs').write_text(s);shutil.copyfile(W/'certified.rs',own(R/'firmware/src/raster_probe/certified.rs'))
s=(OLD/'selftest.rs').read_text().replace('resolve::<true>','resolve::<true,true>').replace('linear_over::<CERT,u8>','linear_over::<CERT,true,u8>');own(W/'selftest.rs').write_text(s);shutil.copyfile(W/'selftest.rs',own(R/'firmware/src/raster_probe/selftest.rs'))
s=(OLD/'render.rs').read_text().replace('linear_over::<false,_>','linear_over::<false,false,_>');s=s.replace('}else{super::certified::linear_over::<true,_>', '}else if MODE==2{super::certified::linear_over::<true,false,_>');needle='super::certified::linear_over::<true,false,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?}';assert needle in s;s=s.replace(needle,needle+'else{super::certified::linear_over::<true,true,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?}');own(W/'render.rs').write_text(s);shutil.copyfile(W/'render.rs',own(R/'firmware/src/raster_probe/render.rs'))
s=(OLD/'kernel.rs').read_text().replace('for mode in 0..3','for mode in 0..4').replace('2=>render::rows::<2>(frame,&mut inspect,&mut poll),','2=>render::rows::<2>(frame,&mut inspect,&mut poll),3=>render::rows::<3>(frame,&mut inspect,&mut poll),');own(W/'kernel.rs').write_text(s);shutil.copyfile(W/'kernel.rs',own(R/'firmware/src/raster_probe/mod.rs'))
p=own(R/'firmware/src/main.rs');s=p.read_text().replace('for pass in 0..6','for pass in 0..8').replace('let mode=[0,1,2,2,1,0][pass]','let mode=[0,1,2,3,3,2,1,0][pass]').replace('2=>measure!(2),_=>','2=>measure!(2),3=>measure!(3),_=>').replace('validation.compared==PIXELS as u32*3','validation.compared==PIXELS as u32*4');p.write_text(s)
for n in ['proof.py','proof-readme.md']:shutil.copyfile(OLD/n,own(W/n))
own(W/'host').mkdir();s=(OLD/'host/Cargo.toml').read_text().replace('wanted-certified-filter-check','wanted-certified32-filter-check');own(W/'host/Cargo.toml').write_text(s)
s=(OLD/'host/properties.rs').read_text().replace('resolve::<true>','resolve::<true,true>').replace('linear_over::<true,_>','linear_over::<true,true,_>').replace('candidate::certify_channel(','candidate::certify_channel::<true>(').replace('routes[route as usize]+=1;','assert_eq!(candidate::resolve::<true,false>(dest,taps,f),(actual,route));routes[route as usize]+=1;');own(W/'host/properties.rs').write_text(s)
s=(OLD/'host/scene.rs').read_text().replace('for mode in 0..3','for mode in 0..4').replace('2=>measure!(2),_=>','2=>measure!(2),3=>measure!(3),_=>').replace('(0,651468,0)','(0,868624,0)');own(W/'host/scene.rs').write_text(s)
s=(OLD/'control.py').read_text().replace("BASE/'work/row-output/control.py'","BASE/'work/certified-filter/control.py'").replace('certified_previous_control','certified32_previous_control').replace("VERSION='0.2.16-certified.1'","VERSION='0.2.16-certified.2'").replace("INSTALL_RUN='certified-profile-20261128'","INSTALL_RUN='certified32-profile-20261128'")
s=s.replace("a=u.GUARD/'runs/output-profile-20261128';b=u.GUARD/'runs/restore-v016-output-20261128'","a=u.GUARD/'runs/certified-profile-20261128';b=u.GUARD/'runs/restore-v016-certified-20261128'").replace('4e02cb61d574c82caf8256a5892313baa8d3704748b5944930bece0477954165','8ebb17f52c4bf134ecbecc21d455afacd7dcf69cd023e206744dc4aa6cba0651').replace('previous output','previous certified');own(W/'control.py').write_text(s)
for n in ['run.py','verify_restored.py','test_control.py']:
 s=(OLD/n).read_text().replace('certified-profile-20261128','certified32-profile-20261128').replace('restore-v016-certified-20261128','restore-v016-certified32-20261128');own(W/n).write_text(s)
s=(OLD/'collect.py').read_text().replace('len(HOST)==5','len(HOST)==6').replace("HOST[:3])and HOST[3]['rgba8_check']and HOST[4]['selftest']","HOST[:4])and HOST[4]['rgba8_check']and HOST[5]['selftest']").replace('for r in HOST[:3]','for r in HOST[:4]').replace('=={0,1,2}','=={0,1,2,3}').replace('MODES=[0,1,2,2,1,0]','MODES=[0,1,2,3,3,2,1,0]').replace('range(6)','range(8)').replace('complete six-pass','complete eight-pass').replace("v['rgba8_pixels']=='651468'","v['rgba8_pixels']=='868624'").replace("HOST[4]['routes']","HOST[5]['routes']").replace('unprofiled_passes=6','unprofiled_passes=8').replace('Six unprofiled passes','Eight unprofiled passes').replace('or bounded opaque integer certificate with original Float32 fallback','or bounded opaque integer certificate with wide/narrow exact weights and original Float32 fallback');own(W/'collect.py').write_text(s)
print('Prepared four-mode narrow-weight comparison; no device calls.')

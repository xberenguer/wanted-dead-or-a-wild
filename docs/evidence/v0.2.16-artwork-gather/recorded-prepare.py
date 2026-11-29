from pathlib import Path
import shutil
W=Path(__file__).resolve().parent;B=W.parents[1];OLD=B/'work/artwork-composition';R=W/'trial';SOURCE=B/'outputs/wanted-round';VERSION='0.2.16-gather.1'
assert not R.exists()and W.resolve().is_relative_to(B/'work')
def own(p):assert p.resolve().is_relative_to(W);return p
s=(OLD/'kernel.rs').read_text().replace('use wanted_round::symbol_scene::gpu_profile::sampling::paged;\nmod compose;','mod paged;\nmod oracle;\npub mod float_check;')
s=s.replace('const EXPECTED:&[u8;PIXELS*4]=include_bytes!("golden.rgba");','const EXPECTED:&[u8]=include_bytes!("paid.rle");').replace('fetches','logical_taps')
s=s.replace('let mut c=Counts::default();','let mut grouped=pages.sampler::<false>();let mut cached=pages.sampler::<true>();let mut c=Counts::default();',1)
a=s.index('    let out=if MODE==2');z=s.index('frame[at]=u32::from_le_bytes(out);',a)
s=s[:a]+'''    let color=if MODE==0{sampling::linear_rgba8([2048,2048],uv,|x,y|pages.fetch(x,y)).map_err(|_|())?}else if MODE==1{grouped.sample(uv).map_err(|_|())?}else{cached.sample(uv).map_err(|_|())?};c.logical_taps+=4;
    let out=sampling::source_over_rgba8(dest,color).map_err(|_|())?;''' +s[z:]
s=s.replace('let start=clock();let mut digest=Sha256::new();','let start=clock();let mut expected=match oracle::Oracle::<1>::new(EXPECTED,0){Ok(v)=>v,Err(())=>{r.errors+=1;return r;}};let mut digest=Sha256::new();')
s=s.replace('let at=(block*2048+i)*4;let expected=u32::from_le_bytes(EXPECTED[at..at+4].try_into().unwrap());','let expected=match expected.next(){Ok(v)=>v[0],Err(())=>{r.errors+=1;return r;}};')
s=s.replace('r.hash=digest.finalize().into();','if !expected.finished(){r.errors+=1;}r.hash=digest.finalize().into();')
s=s[:s.index('pub fn timer_pairs()')]
own(W/'kernel.rs').write_text(s)
shutil.copytree(OLD/'trial',own(R),symlinks=True,ignore=shutil.ignore_patterns('__pycache__','release'));shutil.rmtree(own(R/'src'));shutil.copytree(SOURCE/'src',own(R/'src'))
for rel in ['Cargo.toml','Cargo.lock','firmware/Cargo.toml','firmware/Cargo.lock']:
 p=own(R/rel);s=p.read_text();assert '0.2.16-compose.2'in s;p.write_text(s.replace('0.2.16-compose.2',VERSION))
P=own(R/'firmware/src/raster_probe');shutil.rmtree(P);P.mkdir()
for name in ['kernel.rs','paged.rs','oracle.rs','float_check.rs']:shutil.copyfile(W/name,own(P/('mod.rs'if name=='kernel.rs'else name)))
for n in ['cases.bin','pages.bin']:shutil.copyfile(OLD/'trial/firmware/src/raster_probe'/n,own(P/n))
for n in ['preblend.rle','paid.rle']:shutil.copyfile(SOURCE/'tests/fixtures/gpu_artwork'/n,own(P/n))
p=own(R/'firmware/src/main.rs');s=p.read_text();a=s.index('                            let (quantizer_checked,quantizer_errors)');z=s.index('                            dirty=true;',a)
replacement='''                            esp_println::println!("WANTED GATHER begin cases=25 frame_bytes={} fcr={} fsr={} scope=genuine_rgba8_cpu_core0",PIXELS*4,fcr,fsr);
                            let mut all_equal=true;
                            for pass in 0..6 {
                                let mode=[0,1,2,2,1,0][pass];
                                macro_rules! measure{($m:literal)=>{raster_probe::measure::<$m,false>(raster_frame,||Instant::now().duration_since_epoch().as_micros(),||sound.pump())};}
                                let r=match mode{0=>measure!(0),1=>measure!(1),2=>measure!(2),_=>unreachable!()};
                                let equal=r.errors==0&&r.hash==raster_probe::expected_hash()&&r.compared==PIXELS as u32&&r.mismatches==0;all_equal &=equal;
                                let hash=raster_probe::hex_hash(r.hash);let c=&r.counts;
                                esp_println::println!("WANTED GATHER pass={} mode={} render_us={} render_cycles={} digest_us={} fragments={} shaded={} triangles={} polls={} logical_taps={} compared={} mismatches={} coverage_mismatches={} max_channel_delta={} nonzero={} errors={} equal={} sha256={}",pass,mode,r.render_us,r.render_cycles,r.digest_us,c.fragments,c.shaded,c.triangles,c.polls,c.logical_taps,r.compared,r.mismatches,r.coverage_mismatches,r.max_channel_delta,r.nonzero,r.errors,equal,core::str::from_utf8(&hash).unwrap());
                            }
                            let float_start=Instant::now().duration_since_epoch().as_micros();let r=raster_probe::float_check::run(||sound.pump());let float_us=Instant::now().duration_since_epoch().as_micros().saturating_sub(float_start);
                            let float_equal=r.errors==0&&r.words==21715600&&r.mismatches==0&&r.grouped_mismatches==0&&r.shaded==50733;
                            esp_println::println!("WANTED GATHER floats words={} mismatches={} grouped_mismatches={} shaded={} errors={} elapsed_us={} equal={} row_bytes=7456 scope=untimed_correctness",r.words,r.mismatches,r.grouped_mismatches,r.shaded,r.errors,float_us,float_equal);
                            let fcr_after=raster_probe::read_fcr();raster_probe::restore_fsr(fsr);let restored=raster_probe::read_fsr();power.amplifier(true);
                            esp_println::println!("WANTED GATHER result=true all_equal={} float_equal={} fcr_before={} fcr_after={} fsr_before={} fsr_restored={} fps_claim=false",all_equal,float_equal,fcr,fcr_after,fsr,restored);
'''
p.write_text(s[:a]+replacement+s[z:])
s=(OLD/'control.py').read_text().replace("BASE/'work/artwork-speed/control.py'","BASE/'work/artwork-composition/control.py'").replace('composition_previous_control','gather_previous_control').replace("VERSION='0.2.16-compose.2'",f"VERSION='{VERSION}'").replace("INSTALL_RUN='composition-profile-20261128'","INSTALL_RUN='gather-profile-20261128'")
s=s.replace("a=u.GUARD/'runs/art-speed-profile-20261128a';b=u.GUARD/'runs/restore-v016-art-speed-20261128a'","a=u.GUARD/'runs/composition-profile-20261128';b=u.GUARD/'runs/restore-v016-composition-20261128'").replace('683f227eb42e8a8df8acb1d85afcba374eab5eadc3e149ae758f9ae9d13db855','a63ba8f2948a36034f63b02b2b995d517f898e9761c7b6f7f70ef3c32949192c').replace('426e765108ab54373aab9ef7246f4d5c85f2eff2379f0987789ff92a5921512b','f43bf88ffe1baf0b5f61639cf780f9db9a54ee65e133f2b21f4a75fe5c6c901f').replace('previous speed','previous composition');own(W/'control.py').write_text(s)
for n in ['run.py','verify_restored.py','test_control.py']:
 s=(OLD/n).read_text().replace('composition-profile-20261128','gather-profile-20261128').replace('restore-v016-composition-20261128','restore-v016-gather-20261128');own(W/n).write_text(s)
print('Prepared grouped-read experiment plus separate row-based original-float check.')

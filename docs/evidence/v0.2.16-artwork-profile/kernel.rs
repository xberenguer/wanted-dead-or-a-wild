//! Finite original-RGBA8 artwork probe. No Game, outcomes or panel submission.
#[allow(dead_code)]mod reference;
use wanted_round::symbol_scene::gpu_profile as corrected;
use corrected::sampling;
pub const PIXELS:usize=466*466;
const INPUT:&[u8]=include_bytes!("cases.bin");
const TEXELS:&[u8]=include_bytes!("texels.bin");
const EXPECTED:&[u8;PIXELS*4]=include_bytes!("golden.rgba");
const HASHES:&[u8;64]=include_bytes!("hashes.bin");
fn word(data:&[u8],at:usize)->u32{u32::from_le_bytes(data[at*4..at*4+4].try_into().unwrap())}
pub fn read_fcr()->u32{
 #[cfg(target_arch="xtensa")] {let r;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r}
 #[cfg(not(target_arch="xtensa"))] {0}
}
pub fn read_fsr()->u32{
 #[cfg(target_arch="xtensa")] {let r;unsafe{core::arch::asm!("rur.fsr {r}",r=out(reg)r,options(nostack,nomem));}r}
 #[cfg(not(target_arch="xtensa"))] {0}
}
pub fn restore_fsr(value:u32){
 #[cfg(target_arch="xtensa")] unsafe{core::arch::asm!("wur.fsr {r}","rsync",r=in(reg)value,options(nostack,nomem));}
 #[cfg(not(target_arch="xtensa"))] let _=value;
}
pub fn expected_hash(baseline:bool)->[u8;32]{let at=if baseline{0}else{32};HASHES[at..at+32].try_into().unwrap()}
pub fn hex_hash(bytes:[u8;32])->[u8;64]{let mut out=[0;64];let digits=b"0123456789abcdef";for(i,b)in bytes.into_iter().enumerate(){out[i*2]=digits[(b>>4)as usize];out[i*2+1]=digits[(b&15)as usize];}out}
fn fetch(x:usize,y:usize)->Result<[u8;4],()>{
 if x>=2048||y>=2048{return Err(());}let key=(y*2048+x)as u32;let(mut lo,mut hi)=(0,word(TEXELS,2)as usize);
 while lo<hi{let mid=(lo+hi)/2;let index=word(TEXELS,5+mid*2);if index==key{return Ok(word(TEXELS,6+mid*2).to_le_bytes());}else if index<key{lo=mid+1;}else{hi=mid;}}Err(())
}
fn old_sample(uv:[f32;2])->Result<[f32;4],()>{
 let p=uv.map(|v|v*2048.-0.5);let base=p.map(libm::floorf);let f=[p[0]-base[0],p[1]-base[1]];let mut taps=[[0.;4];4];
 for y in 0..2{for x in 0..2{let px=(base[0]as i32+x).clamp(0,2047)as usize;let py=(base[1]as i32+y).clamp(0,2047)as usize;taps[(y*2+x)as usize]=fetch(px,py)?.map(f32::from);}}
 Ok(core::array::from_fn(|i|{let a=reference::legacy_fma(f[0],taps[1][i]-taps[0][i],taps[0][i]);let b=reference::legacy_fma(f[0],taps[3][i]-taps[2][i],taps[2][i]);reference::legacy_fma(f[1],b-a,a)*f32::from_bits(0x3b808081)}))
}
fn old_blend(destination:[u8;4],source:[f32;4])->[u8;4]{core::array::from_fn(|i|{let input=if i==3{source[i]}else{source[i]*source[3]};let output=input+(f32::from(destination[i])/255.)*(1.-source[3]);libm::rintf(output.clamp(0.,1.)*255.)as u8})}
#[derive(Default,Debug)]pub struct Counts{pub fragments:u32,pub shaded:u32,pub triangles:u32,pub polls:u32}
macro_rules! scene{
 ($module:ident,$baseline:expr,$frame:ident,$poll:ident)=>{{
  use $module::{Program,clipping::Primitive};let mut c=Counts::default();for chunk in $frame.chunks_mut(2048){chunk.fill(0);$poll();c.polls+=1;}
  for case in 0..25{
   let at=4+case*128;let p=Program::from_uploads(core::array::from_fn(|i|f32::from_bits(word(INPUT,at+4+i))),core::array::from_fn(|i|f32::from_bits(word(INPUT,at+24+i))),core::array::from_fn(|i|f32::from_bits(word(INPUT,at+56+i)))).map_err(|_|())?;
   if p.pixel_color()!=[1.;4]{return Err(());}let points=[[-0.5,-0.5,0.],[0.5,-0.5,0.],[-0.5,0.5,0.],[0.5,0.5,0.]];let uv=[[0.,1.],[1.,1.],[0.,0.],[1.,0.]];let v=[0,1,2,2,1,3].map(|i|p.vertex(points[i],uv[i])).map(|r|r.map_err(|_|()));let v=[v[0]?,v[1]?,v[2]?,v[3]?,v[4]?,v[5]?];let sc=if word(INPUT,at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};
   for tri in v.chunks_exact(3){let t=Primitive::new(tri.try_into().unwrap(),[466,466],sc).map_err(|_|())?;c.triangles+=1;let mut callbacks=0;let count=t.draw(|x,y,domain|{
    callbacks+=1;if let Some(uv)=p.texture_uv(domain).map_err(|_|())?{let color=if $baseline{old_sample(uv)?}else{sampling::linear_rgba8([2048,2048],uv,fetch).map_err(|_|())?};let at=y*466+x;let dest=$frame[at].to_le_bytes();let out=if $baseline{old_blend(dest,color)}else{sampling::source_over_rgba8(dest,color).map_err(|_|())?};$frame[at]=u32::from_le_bytes(out);c.shaded+=1;}
    if(c.fragments+callbacks)%256==0{$poll();c.polls+=1;}Ok::<_,()>(())
   }).map_err(|_|())?;if count!=callbacks as usize{return Err(());}c.fragments+=count as u32;}$poll();c.polls+=1;
  }Ok(c)
 }};
}
pub fn draw<const BASELINE:bool>(frame:&mut[u32;PIXELS],mut poll:impl FnMut())->Result<Counts,()>{if BASELINE{scene!(reference,true,frame,poll)}else{scene!(corrected,false,frame,poll)}}
#[derive(Default)]pub struct Report{pub render_us:u64,pub digest_us:u64,pub fragments:u32,pub shaded:u32,pub triangles:u32,pub polls:u32,pub compared:u32,pub mismatches:u32,pub coverage_mismatches:u32,pub max_channel_delta:u32,pub nonzero:u32,pub errors:u32,pub hash:[u8;32]}
#[cfg(target_arch="xtensa")]
pub fn measure<const BASELINE:bool>(frame:&mut[u32;PIXELS],mut clock:impl FnMut()->u64,mut poll:impl FnMut())->Report{
 use sha2::{Digest,Sha256};poll();let start=clock();let drawn=draw::<BASELINE>(frame,&mut poll);let render_us=clock().saturating_sub(start);let mut r=match drawn{Ok(c)=>Report{render_us,fragments:c.fragments,shaded:c.shaded,triangles:c.triangles,polls:c.polls,..Report::default()},Err(())=>Report{render_us,errors:1,..Report::default()}};
 let start=clock();let mut digest=Sha256::new();for(block,chunk)in frame.chunks(2048).enumerate(){for(i,&actual)in chunk.iter().enumerate(){let at=(block*2048+i)*4;let expected=u32::from_le_bytes(EXPECTED[at..at+4].try_into().unwrap());r.compared+=1;r.nonzero+=u32::from(actual>>24!=0);if actual!=expected{r.mismatches+=1;r.coverage_mismatches+=u32::from((actual>>24!=0)!=(expected>>24!=0));for(a,b)in actual.to_le_bytes().into_iter().zip(expected.to_le_bytes()){r.max_channel_delta=r.max_channel_delta.max(a.abs_diff(b)as u32);}}}let bytes=unsafe{core::slice::from_raw_parts(chunk.as_ptr().cast::<u8>(),chunk.len()*4)};digest.update(bytes);poll();}r.hash=digest.finalize().into();r.digest_us=clock().saturating_sub(start);r
}

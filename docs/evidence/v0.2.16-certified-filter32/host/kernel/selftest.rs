//! Untimed target/host checks of integer overflow, tie fallback and FP admission.
use super::certified;
use wanted_round::symbol_scene::gpu_profile::sampling;
#[derive(Default)]pub struct Report{pub checked:u32,pub mismatches:u32,pub routes:[u32;3],pub environment_checks:u32,pub environment_errors:u32}
fn next(s:&mut u64)->u32{*s^=*s<<13;*s^=*s>>7;*s^=*s<<17;(*s>>16)as u32}
fn reference(dest:[u8;4],t:[[u8;4];4],f:[f32;2])->[u8;4]{
 let color=core::array::from_fn(|i|{let a=f32::from(t[0][i])+f[0]*(f32::from(t[1][i])-f32::from(t[0][i]));let b=f32::from(t[2][i])+f[0]*(f32::from(t[3][i])-f32::from(t[2][i]));(a+f[1]*(b-a))*f32::from_bits(0x3b808081)});
 sampling::source_over_rgba8(dest,color).unwrap()
}
pub fn run(mut poll:impl FnMut())->Report{
 let mut r=Report::default();let mut seed=0xedb401e29981a33fu64;
 let mut check=|dest,taps,f|{let expected=reference(dest,taps,f);let(actual,route)=certified::resolve::<true,true>(dest,taps,f);r.checked+=1;r.mismatches+=u32::from(actual!=expected);r.routes[route as usize]+=1;if r.checked%64==0{poll();}};
 for i in 0..20000{
  let mut taps=core::array::from_fn(|_|next(&mut seed).to_le_bytes());match i%4{0=>for t in &mut taps{t[3]=0;},1|2=>for t in &mut taps{t[3]=255;},_=>{}}
  let f=if i%8==1{[f32::from_bits(next(&mut seed)%0x3f800001),f32::from_bits(next(&mut seed)%0x3f800001)]}else{[(next(&mut seed)&0xffffff)as f32/16777216.,(next(&mut seed)&0xffffff)as f32/16777216.]};check(next(&mut seed).to_le_bytes(),taps,f);
 }
 for i in 0..255{let center=(i as f32+0.5)/255.;for delta in -20..=20{let f=f32::from_bits(center.to_bits().wrapping_add_signed(delta));check([83,129,255,19],[[0,255,0,255],[255,0,255,255],[0,255,0,255],[255,0,255,255]],[f,0.5]);}}
 #[cfg(target_arch="xtensa")]{
  fn get()->u32{let v;unsafe{core::arch::asm!("rur.fcr {v}",v=out(reg)v,options(nostack,nomem));}v}
  fn set(v:u32){unsafe{core::arch::asm!("wur.fcr {v}","rsync",v=in(reg)v,options(nostack,nomem));}}
  fn environment<const CERT:bool>()->bool{
   let saved=get();let mut calls=0;set(saved|1);
   let entry=certified::linear_over::<CERT,true,u8>([0;4],[1,1],[0.,0.],|_,_|{calls+=1;Ok([255;4])});set(saved);
   let entry_ok=calls==0&&matches!(entry,Err(sampling::SampleError::Profile(sampling::Error::FloatingEnvironment)));
   let mut calls=0;let callback=certified::linear_over::<CERT,true,u8>([0;4],[1,1],[0.,0.],|_,_|{calls+=1;set(saved|1);Ok([255;4])});set(saved);
   entry_ok&&calls==4&&matches!(callback,Err(sampling::SampleError::Profile(sampling::Error::FloatingEnvironment)))&&get()==saved
  }
  r.environment_checks=4;r.environment_errors+=u32::from(!environment::<false>());r.environment_errors+=u32::from(!environment::<true>());
 }
 r
}

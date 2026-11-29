//! Private exact composition candidate. No tint, sRGB, mipmaps or pass changes.
use wanted_round::symbol_scene::gpu_profile::sampling::{Error, SampleError};

const NORMALIZE:[f32;256]={let mut out=[0.;256];let mut i=0;while i<256{out[i]=i as f32/255.;i+=1;}out};
#[inline(always)]fn ready()->bool{
 #[cfg(target_arch="xtensa")] {let r:u32;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r==0}
 #[cfg(not(target_arch="xtensa"))] {true}
}
/// Finite input only. With RNE, adding 2^23 to a nonnegative [0,255]
/// Float32 rounds to an integer with ties to even; its low mantissa is that
/// integer. This avoids a second float->integer conversion/rounding path.
#[inline(always)]pub fn quantize(v:f32)->u8 {
 ((v.clamp(0.,1.)*255.+8388608.).to_bits().wrapping_sub(0x4b000000))as u8
}
#[inline(always)]fn channel<const I:usize>(t:&[[u8;4];4],fraction:[f32;2])->f32{
 let a=f32::from(t[0][I])+fraction[0]*(f32::from(t[1][I])-f32::from(t[0][I]));
 let b=f32::from(t[2][I])+fraction[0]*(f32::from(t[3][I])-f32::from(t[2][I]));
 (a+fraction[1]*(b-a))*f32::from_bits(0x3b808081)
}
/// Same four source callbacks in the same order, including transparent pixels.
/// Only the blended RGBA8 result is returned, not preblend float colours.
pub fn linear_over<const CERT:bool,const NARROW:bool,E>(destination:[u8;4],extent:[usize;2],uv:[f32;2],mut fetch:impl FnMut(usize,usize)->Result<[u8;4],E>)->Result<([u8;4],Route),SampleError<E>>{
 if !ready(){return Err(SampleError::Profile(Error::FloatingEnvironment));}
 if extent.into_iter().any(|v|v==0||v>16384){return Err(SampleError::Profile(Error::Extent));}
 if !uv.into_iter().all(f32::is_finite){return Err(SampleError::Profile(Error::NonFinite));}
 if uv.into_iter().any(|v|!(0.0..=1.0).contains(&v)){return Err(SampleError::Profile(Error::Coordinates));}
 let p=[uv[0]*extent[0]as f32-0.5,uv[1]*extent[1]as f32-0.5];let base=p.map(libm::floorf);let fraction=[p[0]-base[0],p[1]-base[1]];
 let mut taps=[[0;4];4];for y in 0..2{for x in 0..2{let px=(base[0]as i32+x).clamp(0,extent[0]as i32-1)as usize;let py=(base[1]as i32+y).clamp(0,extent[1]as i32-1)as usize;taps[(y*2+x)as usize]=fetch(px,py).map_err(SampleError::Texel)?;}}
 // The separate source-over stage checks the control state after callbacks.
 // Retain that rejection even when filtering and blending share one function.
 if !ready(){return Err(SampleError::Profile(Error::FloatingEnvironment));}
 Ok(resolve::<CERT,NARROW>(destination,taps,fraction))
}
/// Actual separately-rounded Float32 fallback from the preceding candidate.
fn fallback(destination:[u8;4],taps:[[u8;4];4],fraction:[f32;2])->[u8;4]{
 let alpha=channel::<3>(&taps,fraction).clamp(0.,1.);
 if alpha==0.{return destination;}
 let rgb=[channel::<0>(&taps,fraction),channel::<1>(&taps,fraction),channel::<2>(&taps,fraction)].map(|v|v.clamp(0.,1.));
 if alpha==1.{return [quantize(rgb[0]),quantize(rgb[1]),quantize(rgb[2]),255];}
 let inverse=1.-alpha;
 [quantize(rgb[0]*alpha+NORMALIZE[destination[0]as usize]*inverse),quantize(rgb[1]*alpha+NORMALIZE[destination[1]as usize]*inverse),quantize(rgb[2]*alpha+NORMALIZE[destination[2]as usize]*inverse),quantize(alpha+NORMALIZE[destination[3]as usize]*inverse)]
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]pub enum Route{Float=0,Transparent=1,Opaque=2}
/// Exact Q24 only. Never quantizes an unrepresentable fraction.
#[inline(always)]pub fn q24(value:f32)->Option<u32>{
 let bits=value.to_bits();if bits==0||bits==0x80000000{return Some(0);}if bits==0x3f800000{return Some(1<<24);}
 if bits>>31!=0{return None;}let e=(bits>>23)&255;if !(103..=126).contains(&e){return None;}
 let m=(bits&0x7fffff)|0x800000;let shift=126-e;if m&((1u32<<shift)-1)!=0{return None;}Some(m>>shift)
}
/// Q48 exact ideal, admitted only farther than 2^-12 from any half integer.
#[inline(always)]pub fn certify_channel<const NARROW:bool>(t:[u8;4],x:u32,y:u32)->Option<u8>{
 let ideal=if NARROW{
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
 };let high=(ideal>>32)as u16;
 if (0x7ff0..=0x8010).contains(&high){return None;}
 Some(((ideal+(1u64<<47))>>48)as u8)
}
/// Preconditions are established by linear_over: finite fractions in [0,1],
/// u8 taps, unity tint and the admitted FCR. This helper is private diagnostic.
pub fn resolve<const CERT:bool,const NARROW:bool>(destination:[u8;4],taps:[[u8;4];4],fraction:[f32;2])->([u8;4],Route){
 if CERT&&taps.iter().all(|v|v[3]==0){return(destination,Route::Transparent);}
 if CERT&&taps.iter().all(|v|v[3]==255){if let(Some(x),Some(y))=(q24(fraction[0]),q24(fraction[1])){
  if let(Some(r),Some(g),Some(b))=(certify_channel::<NARROW>(taps.map(|v|v[0]),x,y),certify_channel::<NARROW>(taps.map(|v|v[1]),x,y),certify_channel::<NARROW>(taps.map(|v|v[2]),x,y)){return([r,g,b,255],Route::Opaque);}
 }}
 (fallback(destination,taps,fraction),Route::Float)
}

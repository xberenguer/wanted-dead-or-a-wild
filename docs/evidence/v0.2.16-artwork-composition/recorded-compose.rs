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
pub fn source_over(destination:[u8;4],source:[f32;4])->Result<[u8;4],Error>{
 if !ready(){return Err(Error::FloatingEnvironment);}if !source.into_iter().all(f32::is_finite){return Err(Error::NonFinite);}let source=source.map(|v|v.clamp(0.,1.));
 if source[3]==0.{return Ok(destination);}if source[3]==1.{return Ok([quantize(source[0]),quantize(source[1]),quantize(source[2]),255]);}
 let inverse=1.-source[3];Ok(core::array::from_fn(|i|{let input=if i==3{source[i]}else{source[i]*source[3]};quantize(input+NORMALIZE[destination[i]as usize]*inverse)}))
}
#[inline(always)]fn channel<const I:usize>(t:&[[u8;4];4],fraction:[f32;2])->f32{
 let a=f32::from(t[0][I])+fraction[0]*(f32::from(t[1][I])-f32::from(t[0][I]));
 let b=f32::from(t[2][I])+fraction[0]*(f32::from(t[3][I])-f32::from(t[2][I]));
 (a+fraction[1]*(b-a))*f32::from_bits(0x3b808081)
}
/// Same four source callbacks in the same order, including transparent pixels.
/// Only the blended RGBA8 result is returned, not preblend float colours.
pub fn linear_over<E>(destination:[u8;4],extent:[usize;2],uv:[f32;2],mut fetch:impl FnMut(usize,usize)->Result<[u8;4],E>)->Result<[u8;4],SampleError<E>>{
 if !ready(){return Err(SampleError::Profile(Error::FloatingEnvironment));}
 if extent.into_iter().any(|v|v==0||v>16384){return Err(SampleError::Profile(Error::Extent));}
 if !uv.into_iter().all(f32::is_finite){return Err(SampleError::Profile(Error::NonFinite));}
 if uv.into_iter().any(|v|!(0.0..=1.0).contains(&v)){return Err(SampleError::Profile(Error::Coordinates));}
 let p=[uv[0]*extent[0]as f32-0.5,uv[1]*extent[1]as f32-0.5];let base=p.map(libm::floorf);let fraction=[p[0]-base[0],p[1]-base[1]];
 let mut taps=[[0;4];4];for y in 0..2{for x in 0..2{let px=(base[0]as i32+x).clamp(0,extent[0]as i32-1)as usize;let py=(base[1]as i32+y).clamp(0,extent[1]as i32-1)as usize;taps[(y*2+x)as usize]=fetch(px,py).map_err(SampleError::Texel)?;}}
 // The separate source-over stage checks the control state after callbacks.
 // Retain that rejection even when filtering and blending share one function.
 if !ready(){return Err(SampleError::Profile(Error::FloatingEnvironment));}
 let alpha=channel::<3>(&taps,fraction).clamp(0.,1.);
 if alpha==0.{return Ok(destination);}
 let rgb=[channel::<0>(&taps,fraction),channel::<1>(&taps,fraction),channel::<2>(&taps,fraction)].map(|v|v.clamp(0.,1.));
 if alpha==1.{return Ok([quantize(rgb[0]),quantize(rgb[1]),quantize(rgb[2]),255]);}
 let inverse=1.-alpha;
 Ok([quantize(rgb[0]*alpha+NORMALIZE[destination[0]as usize]*inverse),quantize(rgb[1]*alpha+NORMALIZE[destination[1]as usize]*inverse),quantize(rgb[2]*alpha+NORMALIZE[destination[2]as usize]*inverse),quantize(alpha+NORMALIZE[destination[3]as usize]*inverse)])
}
pub fn quantizer_checks()->(u32,u32){
 let(mut checked,mut errors)=(0,0);let mut check=|v:f32|{let v=core::hint::black_box(v);let expected=libm::rintf(v.clamp(0.,1.)*255.)as u8;checked+=1;errors+=u32::from(quantize(v)!=expected);};
 for i in 0..=255{let center=(i as f32+0.5)/255.;for delta in -128..=128{let bits=center.to_bits().wrapping_add_signed(delta);check(f32::from_bits(bits));}}
 for v in [0.,-0.,-1.,1.,2.,f32::MAX,f32::MIN,f32::from_bits(1)]{check(v);}
 (checked,errors)
}

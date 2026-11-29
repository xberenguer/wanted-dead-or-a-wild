#[path="kernel/certified.rs"]mod candidate;
use wanted_round::symbol_scene::gpu_profile::sampling::{self,SampleError};
fn next(s:&mut u64)->u32{*s^=*s<<13;*s^=*s>>7;*s^=*s<<17;(*s>>16)as u32}
fn reference(dest:[u8;4],t:[[u8;4];4],f:[f32;2])->[u8;4]{
 let color=core::array::from_fn(|i|{let a=f32::from(t[0][i])+f[0]*(f32::from(t[1][i])-f32::from(t[0][i]));let b=f32::from(t[2][i])+f[0]*(f32::from(t[3][i])-f32::from(t[2][i]));(a+f[1]*(b-a))*f32::from_bits(0x3b808081)});
 sampling::source_over_rgba8(dest,color).unwrap()
}
fn main(){
 let mut qchecks=0;for q in 0..=1u32<<24{let f=q as f32/16777216.;assert_eq!(candidate::q24(f),Some(q));qchecks+=1;}
 for bits in[0,0x80000000,1,0x007fffff,0x00800000,0x337fffff,0x33800000,0x3f800000,0x3f800001,0xbf000000,0x7fc00001,0x7f800000]{let f=f32::from_bits(bits);let exact=f64::from(f)*16777216.;let expected=if f.is_finite()&&(0.0..=1.).contains(&f)&&exact.fract()==0.{Some(exact as u32)}else{None};assert_eq!(candidate::q24(f),expected);qchecks+=1;}
 let mut seed=0x693a0edb5c11a04fu64;let mut compared=0;let mut routes=[0u64;3];
 let mut check=|dest,taps,f|{let expected=reference(dest,taps,f);let(actual,route)=candidate::resolve::<true,true>(dest,taps,f);assert_eq!(actual,expected,"taps={taps:?} fraction={f:?} route={route:?}");assert_eq!(candidate::resolve::<true,false>(dest,taps,f),(actual,route));routes[route as usize]+=1;compared+=1;};
 for i in 0..4_000_000{
  let mut taps=core::array::from_fn(|_|next(&mut seed).to_le_bytes());match i%8{0=>for t in &mut taps{t[3]=0;},1..=6=>for t in &mut taps{t[3]=255;},_=>{}}
  let fraction=if i%4==0{[f32::from_bits(next(&mut seed)%0x3f800001),f32::from_bits(next(&mut seed)%0x3f800001)]}else{[(next(&mut seed)&0xffffff)as f32/16777216.,(next(&mut seed)&0xffffff)as f32/16777216.]};
  check(next(&mut seed).to_le_bytes(),taps,fraction);
 }
 // Genuine near-tie Float32 neighborhoods; no nearest-integer shortcut is
 // permitted when the exact Q48 ideal lies inside the conservative guard.
 for value in 0..255{let center=(value as f32+0.5)/255.;for delta in -512..=512{let f=f32::from_bits(center.to_bits().wrapping_add_signed(delta));check([83,129,255,19],[[0,255,0,255],[255,0,255,255],[0,255,0,255],[255,0,255,255]],[f,0.5]);}}
 for delta in -5000..=5000{let x=((1u32<<23)as i32+delta)as u32;let got=candidate::certify_channel::<true>([0,1,0,1],x,0);if delta.abs()<=4096{assert_eq!(got,None);}if let Some(v)=got{assert_eq!(v,u8::from(delta>0));}}
 // Compare the actual public sampler+blend, coordinates/callback ordering and
 // errors, rather than only the separately supplied-fraction reference above.
 let mut entry_checks=0;
 for extent in [[1,1],[17,19],[2048,2048],[16384,1]]{
  for i in 0..50_000{let uv=[(next(&mut seed)>>8)as f32/16777215.,(next(&mut seed)>>8)as f32/16777215.];let dest=next(&mut seed).to_le_bytes();let mut a=Vec::new();let mut b=Vec::new();let color=|x:usize,y:usize|{let mut v=((x as u32).wrapping_mul(0x9e3779b9)^(y as u32).wrapping_mul(0x7f4a7c15)).to_le_bytes();if i%3==0{v[3]=255;}else if i%3==1{v[3]=0;}v};
   let expected=sampling::linear_rgba8(extent,uv,|x,y|{a.push((x,y));Ok::<_,u8>(color(x,y))}).and_then(|c|sampling::source_over_rgba8(dest,c).map_err(SampleError::Profile));
   let actual=candidate::linear_over::<true,true,_>(dest,extent,uv,|x,y|{b.push((x,y));Ok::<_,u8>(color(x,y))}).map(|v|v.0);assert_eq!(actual,expected);assert_eq!(a,b);entry_checks+=1;
  }
 }
 for (extent,uv)in[([0,1],[0.,0.]),([16385,1],[0.,0.]),([1,1],[f32::NAN,0.]),([1,1],[0.,f32::INFINITY]),([1,1],[-0.01,0.]),([1,1],[0.,1.01])]{let mut callbacks=0;let actual=candidate::linear_over::<true,true,_>([0;4],extent,uv,|_,_|{callbacks+=1;Ok::<_,u8>([0;4])});assert!(actual.is_err());assert_eq!(callbacks,0);entry_checks+=1;}
 for fail in 1..=4{let(mut a,mut b)=(0,0);let expected=sampling::linear_rgba8([1,1],[0.,1.],|_,_|{a+=1;if a==fail{Err(7)}else{Ok([255;4])}}).and_then(|c|sampling::source_over_rgba8([0;4],c).map_err(SampleError::Profile));let actual=candidate::linear_over::<true,true,_>([0;4],[1,1],[0.,1.],|_,_|{b+=1;if b==fail{Err(7)}else{Ok([255;4])}}).map(|v|v.0);assert_eq!(actual,expected);assert_eq!(a,b);entry_checks+=1;}
 assert!(routes[0]>100_000&&routes[1]>100_000&&routes[2]>1_000_000);
 println!("{{\"passed\":true,\"q24_checks\":{qchecks},\"pixel_comparisons\":{compared},\"entry_checks\":{entry_checks},\"routes_float_transparent_opaque\":{routes:?}}}");
}

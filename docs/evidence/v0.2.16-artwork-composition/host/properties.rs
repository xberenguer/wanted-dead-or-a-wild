#[path="kernel/compose.rs"]mod compose;
use wanted_round::symbol_scene::gpu_profile::sampling::{self,Error,SampleError};
fn next(s:&mut u64)->u32{*s^=*s<<13;*s^=*s>>7;*s^=*s<<17;(*s>>16)as u32}
fn main(){
 let(q,errors)=compose::quantizer_checks();assert_eq!(errors,0);let mut state=0x8b7e21c049dafe31u64;let mut blends=0;
 for d in 0..=255u8{for a in 0..=512{for v in [-1.,-0.,0.,f32::from_bits(1),0.001,0.25,0.5,0.999,1.,2.]{let dest=[d,d.wrapping_mul(17),255-d,d.wrapping_add(91)];let source=[v,0.5,1.-v,a as f32/512.];assert_eq!(compose::source_over(dest,source),sampling::source_over_rgba8(dest,source));blends+=1;}}}
 let mut random_quantizers=0;for _ in 0..1_000_000{let bits=next(&mut state);let v=f32::from_bits(bits);if v.is_finite(){assert_eq!(compose::quantize(v),libm::rintf(v.clamp(0.,1.)*255.)as u8);random_quantizers+=1;}}
 for invalid in [f32::NAN,f32::INFINITY,f32::NEG_INFINITY]{for channel in 0..4{let mut v=[0.;4];v[channel]=invalid;assert_eq!(compose::source_over([7;4],v),Err(Error::NonFinite));}}
 let mut composed=0;
 for i in 0..250_000{
  let dest=next(&mut state).to_le_bytes();let mut taps=core::array::from_fn::<_,4,_>(|_|next(&mut state).to_le_bytes());if i%3==0{for t in &mut taps{t[3]=if i%2==0{0}else{255};}}
  let extent=[1+(next(&mut state)%16384)as usize,1+(next(&mut state)%16384)as usize];let uv=[(next(&mut state)>>8)as f32/16777215.,(next(&mut state)>>8)as f32/16777215.];let mut n=0;let mut old_order=Vec::new();let f=sampling::linear_rgba8(extent,uv,|x,y|{old_order.push((x,y));let out=taps[n];n+=1;Ok::<_,u8>(out)}).unwrap();let expected=sampling::source_over_rgba8(dest,f).unwrap();let mut n=0;let mut new_order=Vec::new();let actual=compose::linear_over(dest,extent,uv,|x,y|{new_order.push((x,y));let out=taps[n];n+=1;Ok::<_,u8>(out)}).unwrap();assert_eq!(actual,expected,"case{i} extent{extent:?} uv{uv:?} taps{taps:?} dest{dest:?}");assert_eq!(new_order,old_order);assert_eq!(n,4);composed+=1;
 }
 for (extent,uv,error)in[([0,1],[0.;2],Error::Extent),([16385,1],[0.;2],Error::Extent),([1,1],[f32::NAN,0.],Error::NonFinite),([1,1],[-0.01,0.],Error::Coordinates),([1,1],[1.01,0.],Error::Coordinates)]{assert_eq!(compose::linear_over([0;4],extent,uv,|_,_|->Result<[u8;4],u8>{panic!("invalid source fetched")}),Err(SampleError::Profile(error)));}
 for fail in 0..4{let mut n=0;assert_eq!(compose::linear_over([4;4],[1;2],[0.;2],|_,_|{let at=n;n+=1;if at==fail{Err(77)}else{Ok([0;4])}}),Err(SampleError::Texel(77)));assert_eq!(n,fail+1);}
 println!("{{\"passed\":true,\"quantizer_boundary_checks\":{q},\"random_finite_quantizers\":{random_quantizers},\"blend_cases\":{blends},\"composition_cases\":{composed},\"fetch_order_and_error_checks\":true}}");
}

#[path="kernel/paged.rs"]mod candidate;
use wanted_round::symbol_scene::gpu_profile::sampling::{self,paged::Paged};
fn next(s:&mut u64)->u32{*s^=*s<<13;*s^=*s>>7;*s^=*s<<17;(*s>>16)as u32}
fn texture(w:usize,h:usize,missing:bool)->Vec<u8>{
 let columns=w.div_ceil(16);let rows=h.div_ceil(16);let count=columns*rows;let mut out=b"WTPAGE01".to_vec();for v in[w as u32,h as u32,16,count as u32]{out.extend(v.to_le_bytes());}for i in 0..count{let page=if missing&&i==1{65535}else{(count-1-i)as u16};out.extend(page.to_le_bytes());}let payload=out.len();out.resize(payload+count*1024,0);let mut state=0xdbe531a04c7f9b23;
 for page in 0..count{for y in 0..16{for x in 0..16{let at=payload+(count-1-page)*1024+(y*16+x)*4;out[at..at+4].copy_from_slice(&next(&mut state).to_le_bytes());}}}out
}
fn equivalent<const CACHE:bool>(bytes:&[u8],uvs:&[[f32;2]]){
 let original=Paged::new(bytes).unwrap();let pages=candidate::Paged::new(bytes).unwrap();let mut sampler=pages.sampler::<CACHE>();
 for &uv in uvs{let expected=sampling::linear_rgba8(original.extent(),uv,|x,y|original.fetch(x,y));let actual=sampler.sample(uv);match(expected,actual){(Ok(a),Ok(b))=>assert_eq!(a.map(f32::to_bits),b.map(f32::to_bits),"uv{uv:?} cache{CACHE}"),(Err(a),Err(b))=>assert_eq!(format!("{a:?}"),format!("{b:?}")),(a,b)=>panic!("different admission at{uv:?}: {a:?} {b:?}")}}
}
fn main(){
 let mut state=0x64a0f19be28375dcu64;let mut uvs=vec![[0.,0.],[1.,1.],[-0.,1.],[1.,-0.],[f32::NAN,0.],[0.,f32::INFINITY],[-0.01,0.],[1.01,0.]];
 for _ in 0..100_000{uvs.push([(next(&mut state)>>8)as f32/16777215.,(next(&mut state)>>8)as f32/16777215.]);}
 let mut checks=0;for extent in [[1,1],[16,16],[17,17],[35,19],[64,32],[16384,1]]{
  for missing in[false,true]{if missing&&extent[0]<=16&&extent[1]<=16{continue;}let bytes=texture(extent[0],extent[1],missing);let mut coordinates=uvs.clone();for axis in 0..2{for pixel in(0..extent[axis]).step_by(16){for sign in[-1i32,0,1]{let uv=(pixel as f32+0.5)/extent[axis]as f32;let mut p=[0.5;2];p[axis]=f32::from_bits(uv.to_bits().wrapping_add_signed(sign));coordinates.push(p);}}}equivalent::<false>(&bytes,&coordinates);equivalent::<true>(&bytes,&coordinates);checks+=coordinates.len()*2;
  }
 }
 // Sampling plans outlive the temporary view, while borrowing the source bytes.
 let bytes=texture(35,19,false);let mut a={let p=candidate::Paged::new(&bytes).unwrap();p.sampler::<true>()};let mut b={let p=candidate::Paged::new(&bytes).unwrap();p.sampler::<true>()};for uv in [[0.,0.],[0.1,0.1],[1.,1.],[0.1,0.1],[0.,0.]]{assert_eq!(a.sample(uv).unwrap().map(f32::to_bits),b.sample(uv).unwrap().map(f32::to_bits));}
 println!("{{\"passed\":true,\"scalar_and_grouped_and_cached_results_identical\":true,\"sample_comparisons\":{checks},\"source_lifetime_and_cache_revisit_checks\":true}}");
}

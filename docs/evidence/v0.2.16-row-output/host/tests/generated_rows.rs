use wanted_round::symbol_scene::gpu_profile::{Vertex,clipping::Primitive};
use reference_round::symbol_scene::gpu_profile::{Vertex as ReferenceVertex,clipping::Primitive as Reference};

#[test]
fn perspective_rows_match_the_frozen_full_callback_stream(){
 let mut seed=0x7b51a3c902dd401eu64;
 let mut next=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed as u32};
 let(mut admitted,mut rejected,mut callbacks,mut draw_errors)=(0,0,0,0);
 for case in 0..2000{
  let frame=[1+next()as usize%64,1+next()as usize%64];
  let scissor=if case%3==0{[-4,-7,frame[0]as i32+5,frame[1]as i32+9]}else{[3,2,frame[0]as i32-1,frame[1]as i32-1]};
  let v:[Vertex;3]=core::array::from_fn(|_|{
   let w=(1+next()%32)as f32/8.;
   let clip=core::array::from_fn(|i|if i==3{w}else{((next()%4097)as f32-2048.)/1024.*w});
   let uv=core::array::from_fn(|_|((next()%8193)as f32-4096.)/256.);
   Vertex{clip,uv}
  });
  let reference=Reference::new(v.map(|v|ReferenceVertex{clip:v.clip,uv:v.uv}),frame,scissor);
  let candidate=Primitive::new(v,frame,scissor);
  assert_eq!(format!("{:?}",reference.as_ref().err()),format!("{:?}",candidate.as_ref().err()));
  let(Ok(reference),Ok(candidate))=(reference,candidate)else{rejected+=1;continue;};admitted+=1;
  let mut expected=Vec::new();let result=reference.draw(|x,y,uv|{expected.push((x,y,uv.map(f32::to_bits)));Ok::<_,u8>(())});let reference_error=format!("{:?}",result.as_ref().err());
  let mut at=0;let mut candidate_error="None".to_owned();for row in 0..=frame[1]{let result=candidate.draw_row(row,|x,y,uv|{assert_eq!(expected[at],(x,y,uv.map(f32::to_bits)),"case={case} callback={at}");at+=1;Ok::<_,u8>(())});if result.is_err(){candidate_error=format!("{:?}",result.as_ref().err());draw_errors+=1;break;}}
  assert_eq!(candidate_error,reference_error,"case={case}");assert_eq!(at,expected.len());callbacks+=at;
 }
 assert_eq!(admitted+rejected,2000);assert!(admitted>1000&&callbacks>10000);
 println!("generated perspective cases=2000 admitted={admitted} rejected={rejected} draw_errors={draw_errors} callbacks={callbacks}");
}

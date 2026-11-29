use wanted_round::symbol_scene::gpu_profile::{Vertex,clipping::Primitive};
use reference_round::symbol_scene::gpu_profile::{Vertex as OldVertex,clipping::Primitive as Old};
const INPUT:&[u8]=include_bytes!("../kernel/cases.bin");
fn word(at:usize)->u32{u32::from_le_bytes(INPUT[at*4..at*4+4].try_into().unwrap())}
#[test]
fn captured_single_rows_match_the_unmodified_full_primitive_callback_stream(){
 let(mut admitted,mut rejected,mut total)=(0,0,0);
 for case in 0..345{let at=4+case*128;let v:[Vertex;6]=core::array::from_fn(|n|Vertex{clip:core::array::from_fn(|k|f32::from_bits(word(at+92+n*4+k))),uv:core::array::from_fn(|k|f32::from_bits(word(at+116+n*2+k)))});let sc=if word(at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};
  for vertices in v.chunks_exact(3){let v:[Vertex;3]=vertices.try_into().unwrap();let old=Old::new(v.map(|v|OldVertex{clip:v.clip,uv:v.uv}),[466,466],sc);let new=Primitive::new(v,[466,466],sc);assert_eq!(format!("{:?}",old.as_ref().err()),format!("{:?}",new.as_ref().err()));let(Ok(old),Ok(new))=(old,new)else{rejected+=1;continue;};admitted+=1;
   let mut expected=Vec::new();old.draw(|x,y,uv|{expected.push((x,y,uv.map(f32::to_bits)));Ok::<_,u8>(())}).unwrap();let mut cursor=0;for y in 0..466{new.draw_row(y,|x,py,uv|{assert_eq!(expected[cursor],(x,py,uv.map(f32::to_bits)),"case{case} at{cursor}");cursor+=1;Ok::<_,u8>(())}).unwrap();}assert_eq!(cursor,expected.len());total+=cursor;
   assert_eq!(new.draw_row(466,|_,_,_|->Result<(),u8>{panic!("out-of-range callback")}),Ok(0));assert_eq!(new.draw_row(usize::MAX,|_,_,_|->Result<(),u8>{panic!("overflow row callback")}),Ok(0));
   if let Some(&(_,y,_))=expected.get(17){let row:Vec<_>=expected.iter().copied().filter(|p|p.1==y).collect();for stop in[1,row.len()]{let mut n=0;let result=new.draw_row(y,|x,py,uv|{assert_eq!(row[n],(x,py,uv.map(f32::to_bits)));n+=1;if n==stop{Err(77)}else{Ok(())}});assert_eq!(n,stop);assert_eq!(format!("{result:?}"),"Err(Sink(77))");}}
  }
 }assert!(admitted>500&&total>1_000_000);println!("captured triangles admitted={admitted} rejected={rejected} callbacks={total}");
}

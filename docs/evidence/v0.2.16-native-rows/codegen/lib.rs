#![no_std]
use wanted_round::symbol_scene::gpu_profile::{Triangle,Vertex};
#[unsafe(no_mangle)]
pub fn wanted_row_codegen(vertices:[Vertex;3],result:&mut u32)->usize {
 match Triangle::new(vertices,[466,466],[0,0,466,466]) {
  Ok(t)=>t.draw(|x,y,uv|{
   *result=result.rotate_left(5) ^ x as u32 ^ ((y as u32)<<10) ^ uv[0].to_bits() ^ uv[1].to_bits();
   Ok::<_,()>(())
  }).unwrap_or(usize::MAX),
  Err(_)=>usize::MAX,
 }
}

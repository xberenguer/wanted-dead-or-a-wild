#![no_std]
use wanted_round::symbol_scene::gpu_profile::{Vertex,clipping::Primitive};
#[unsafe(no_mangle)]
pub fn wanted_clip_codegen(vertices:[Vertex;3],result:&mut u32)->usize {
 match Primitive::new(vertices,[466,466],[0,0,466,466]) {
  Ok(p)=>p.draw(|x,y,uv|{*result=result.rotate_left(5)^x as u32^((y as u32)<<10)^uv[0].to_bits()^uv[1].to_bits();Ok::<_,()>(())}).unwrap_or(usize::MAX),
  Err(_)=>usize::MAX,
 }
}
#[unsafe(no_mangle)] pub fn wanted_clip_state_bytes()->usize {core::mem::size_of::<Primitive>()}

#![no_std]
use wanted_round::symbol_scene::gpu_profile::{Program,Vertex,Triangle,Error};
#[unsafe(no_mangle)]pub fn profile_vertex(g:[f32;20],v:[f32;32],f:[f32;36],p:[f32;3],uv:[f32;2])->Result<Vertex,Error>{Program::from_uploads(g,v,f)?.vertex(p,uv)}
#[unsafe(no_mangle)]pub fn profile_triangle(vertices:[Vertex;3],extent:[usize;2],scissor:[i32;4])->Result<usize,Error>{let t=Triangle::new(vertices,extent,scissor)?;let mut checksum=0u32;let n=t.draw(|x,y,uv|{checksum=checksum.wrapping_add((x^y)as u32^uv[0].to_bits()^uv[1].to_bits());Ok::<_,()>(())}).map_err(|_|Error::NonFinite)?;core::hint::black_box(checksum);Ok(n)}

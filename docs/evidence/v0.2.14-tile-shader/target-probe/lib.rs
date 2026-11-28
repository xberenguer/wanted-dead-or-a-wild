#![no_std]
use wanted_round::symbol_scene::{uv::Uniforms,shader::{Program,Globals,Varyings,Error}};
#[unsafe(no_mangle)]pub fn wanted_globals_bytes()->usize{core::mem::size_of::<Globals>()}
#[unsafe(no_mangle)]pub fn wanted_varyings_bytes()->usize{core::mem::size_of::<Varyings>()}
#[unsafe(no_mangle)]pub fn wanted_program_bytes()->usize{core::mem::size_of::<Program<'static>>()}
#[unsafe(no_mangle)]pub fn wanted_vertex(tiles:&[Uniforms],g:Globals,uv:[f64;2])->Result<Varyings,Error>{Ok(Program::new(tiles,g)?.vertex(uv))}
#[unsafe(no_mangle)]pub fn wanted_shade(tiles:&[Uniforms],g:Globals,v:Varyings,pixel:[f64;4],textures:[[f64;4];2])->Option<[f64;4]>{Program::new(tiles,g).ok()?.shade(v,pixel,|i,_|Ok::<_,()>(textures[i])).ok()}

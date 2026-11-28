#![no_std]
use wanted_round::symbol_scene::{raster::{self,Fragment,State,Stats,Vertex},sampler::{Camera,Packet},shader::Program};
#[unsafe(no_mangle)]pub fn wanted_raster_sizes()->[usize;4]{[core::mem::size_of::<Vertex>(),core::mem::size_of::<Fragment>(),core::mem::size_of::<State>(),core::mem::size_of::<Stats>()]}
#[unsafe(no_mangle)]pub fn wanted_raster_triangle(v:[Vertex;3],s:State,pixels:&mut[u16])->Result<Stats,raster::DrawError<raster::Error>>{let mut target=raster::Rgb565::new(pixels,s.extent)?;raster::triangle(v,s,|f|target.blend(f.x,f.y,[f.varying.quad[0],f.varying.quad[1],0.5,0.5]))}
#[unsafe(no_mangle)]pub fn wanted_raster_packet(p:&Packet,c:Camera,program:&Program<'_>,s:State,pixels:&mut[u16])->Result<Stats,raster::DrawError<raster::Error>>{let mut target=raster::Rgb565::new(pixels,s.extent)?;raster::packet(p,c,program,s,|f|target.blend(f.x,f.y,[f.varying.quad[0],f.varying.quad[1],0.5,0.5]))}

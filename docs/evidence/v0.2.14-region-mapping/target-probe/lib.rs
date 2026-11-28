#![no_std]
use wanted_round::symbol_scene::{art,paint,raster,sampler::{Camera,Packet},shader::Globals};
#[unsafe(no_mangle)]
pub fn wanted_regions(p:&Packet,c:Camera,i:paint::Input<'_,'_>,g:Globals,s:raster::State,pixels:&mut[u16])->Result<paint::RegionStats,paint::Error<raster::Error>> {
 let mut target=raster::Rgb565::new(pixels,s.extent).map_err(paint::Error::Geometry)?;
 paint::packet_white_regions(p,c,i,g,s,|x,y,color|target.blend_packed(x,y,color))
}
#[unsafe(no_mangle)]
pub fn wanted_plan_pixel(plan:&raster::mapping::Plan<'_,'_,'_>,x:i32,y:i32)->Option<art::Packed> {plan.sample(x,y)}
#[unsafe(no_mangle)]
pub fn wanted_prepare<'t,'i,'p>(tri:&'t raster::Prepared,image:&'i art::Image<'p>,u:&wanted_round::symbol_scene::uv::Uniforms)->Option<raster::mapping::Plan<'t,'i,'p>> {raster::mapping::Plan::new(tri,image,u)}
#[unsafe(no_mangle)]
pub static WANTED_REGION_SIZES:[u32;4]=[
 core::mem::size_of::<raster::Prepared>() as u32,
 core::mem::size_of::<raster::mapping::Plan<'_,'_,'_>>() as u32,
 core::mem::size_of::<art::Image<'_>>() as u32,
 core::mem::size_of::<paint::RegionStats>() as u32,
];

#![no_std]
use wanted_round::{symbol_scene::{Surface,sampler::Packet,uv::{self,Mapping,Properties,Settings,Uniforms,Region}},tile_animation::Tile};
#[unsafe(no_mangle)]pub fn wanted_mapping_bytes()->usize{core::mem::size_of::<Mapping>()}
#[unsafe(no_mangle)]pub fn wanted_uniform_bytes()->usize{core::mem::size_of::<Uniforms>()}
#[unsafe(no_mangle)]pub fn wanted_properties_bytes()->usize{core::mem::size_of::<Properties>()}
#[unsafe(no_mangle)]pub fn wanted_region_bytes()->usize{core::mem::size_of::<Region>()}
#[unsafe(no_mangle)]pub fn wanted_resolve(surface:&Surface,target:u8,previous:Properties,settings:Settings)->Option<Mapping>{uv::resolve(surface,target,previous,settings).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_packet_mapping(packet:&Packet,previous:Properties,settings:Settings)->Option<Mapping>{uv::resolve(&packet.surface,0,previous,settings).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_region(tile:u32)->Option<Region>{uv::region(Tile(tile))}

#![no_std]
use wanted_round::{symbol_scene::art::{self,Image},symbol_animation::Name,tile_animation::Tile,win_assets::Frame};
#[unsafe(no_mangle)]pub fn wanted_image_bytes()->usize{core::mem::size_of::<Image<'static>>()}
#[unsafe(no_mangle)]pub fn wanted_frame_bytes()->usize{core::mem::size_of::<Frame<'static>>()}
#[unsafe(no_mangle)]pub fn wanted_extra_static_sample(name:u16,uv:[f64;2])->Option<[f64;4]>{let bytes:&[u8]=&[];Image::static_image(Name(name),&bytes).ok()?.sample(uv).ok()}
#[unsafe(no_mangle)]pub fn wanted_regular_sample(tile:u32,uv:[f64;2],scratch:&mut[u16;art::PIXELS])->Option<[f64;4]>{Image::regular(Tile(tile),scratch).ok()?.sample(uv).ok()}
#[unsafe(no_mangle)]pub fn wanted_sticky_sample(tile:u32,uv:[f64;2],frame:&Frame<'_>,scratch:&mut[u8;art::PIXELS*3])->Option<[f64;4]>{Image::sticky(Tile(tile),frame,scratch).ok()?.sample(uv).ok()}

#![no_std]
use core::mem::{size_of,MaybeUninit};
use wanted_round::{line_presentation::Actor,win_presentation::LineVariant,win_assets::{Player,RowCache,SliceReader,Quad,GRID}};
#[unsafe(no_mangle)]pub fn wanted_line_actor_bytes()->usize{size_of::<Actor>()}
#[unsafe(no_mangle)]pub fn wanted_line_initialize(storage:&mut MaybeUninit<Actor>,rows:[[u8;5];15],mask:u32,count:u8)->bool{Actor::initialize(storage,LineVariant::Normal,mask,count,rows).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_line_end(actor:&mut Actor)->bool{actor.request_end().is_ok()}
#[unsafe(no_mangle)]pub fn wanted_line_command(actor:&mut Actor)->bool{actor.next_command_event().is_ok()}
#[unsafe(no_mangle)]pub fn wanted_line_next(actor:&mut Actor)->bool{actor.next_event().is_ok()}
#[unsafe(no_mangle)]pub fn wanted_line_draw(a:&Actor,q:Quad,pack:&[u8],cache_bytes:&mut[u8],compressed:&mut[u8],pixels:&mut[u16])->bool{
 let Ok(mut player)=Player::open(SliceReader(pack),&mut[])else{return false};
 let Some(mut cache)=RowCache::new(cache_bytes)else{return false};
 a.draw_material(0,0,q,&mut player,pixels,466,466,GRID,compressed,&mut cache).is_ok()
}

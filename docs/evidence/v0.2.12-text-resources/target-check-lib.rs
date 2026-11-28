#![no_std]
use core::mem::size_of;
use wanted_round::{body_player::SliceReader, countup_assets::Player, text_presentation::{Actor,Event,fit::Bounds,resources::{Resources,Money,Projection,matrix::Affine}}};
#[unsafe(no_mangle)]pub fn wanted_resources_bytes()->usize{size_of::<Resources>()}
#[unsafe(no_mangle)]pub fn wanted_resources_apply(r:&mut Resources,a:&mut Actor,e:Event,model:Affine,allowed:Bounds)->bool{
 r.apply(a,e,model,Money{decimal_digits:2,decimal_separator:Some("."),thousand_separator:Some(",")},|_|Some(allowed)).is_ok()
}
#[unsafe(no_mangle)]pub fn wanted_resources_draw(r:&Resources,a:&Actor,model:Affine,p:Projection,font:&[u8],pixels:&mut[u16],scratch:&mut[u8])->bool{
 let Ok(mut player)=Player::new(SliceReader(font))else{return false};
 r.draw(a.snapshot(),model,p,&mut player,pixels,466,466,scratch,||{}).is_ok()
}

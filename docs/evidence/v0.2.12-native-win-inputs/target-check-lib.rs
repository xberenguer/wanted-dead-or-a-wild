#![no_std]
use core::mem::size_of;
use wanted_round::{game::Game,reel_vs::native::{Award,Session},text_presentation::{Actor,owners::Owners},win_events::Awards};
#[unsafe(no_mangle)]pub extern "C" fn wanted_awards_bytes()->usize{size_of::<Awards>()}
#[unsafe(no_mangle)]pub extern "C" fn wanted_native_award_bytes()->usize{size_of::<Award>()}
#[unsafe(no_mangle)]pub extern "C" fn wanted_native_session_bytes()->usize{size_of::<Session<768,16>>()}
#[unsafe(no_mangle)]pub extern "C" fn wanted_text_actor_bytes()->usize{size_of::<Actor>()}
#[unsafe(no_mangle)]pub extern "C" fn wanted_text_owners_bytes()->usize{size_of::<Owners<32,64>>()}
#[unsafe(no_mangle)]pub extern "C" fn wanted_awards_valid(g:&Game)->bool{Awards::from_game(g).is_ok()}
#[unsafe(no_mangle)]pub extern "C" fn wanted_group_text_valid(g:&Game)->bool{Awards::from_game(g).is_ok_and(|a|a.text_input(0).is_ok())}
#[unsafe(no_mangle)]pub extern "C" fn wanted_text_position_valid(mask:u32)->bool{wanted_round::text_presentation::placement::from_mask(mask,[0.55,0.5],[0.,0.,0.1]).is_ok()}

#![no_std]
use wanted_round::{symbol_scene::{compact::Graph,sampler::{self,Camera,Extras,Holder,Packet,Key},INITIAL_PASS},symbol_animation::Symbol};
type Arena=Graph<768,64,128,256>;
#[unsafe(no_mangle)]pub fn wanted_scene_bytes()->usize{core::mem::size_of::<Arena>()}
#[unsafe(no_mangle)]pub fn wanted_packet_bytes()->usize{core::mem::size_of::<Packet>()}
#[unsafe(no_mangle)]pub fn wanted_key_bytes()->usize{core::mem::size_of::<Key>()}
#[unsafe(no_mangle)]pub fn wanted_extras_bytes()->usize{core::mem::size_of::<Extras>()}
#[unsafe(no_mangle)]pub fn wanted_sample(a:&Arena,s:Symbol,i:usize,h:Holder,e:Extras,c:Camera)->Option<Packet>{sampler::sample(a,s,i,h,e,c,[466.,466.],INITIAL_PASS,false).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_sort(keys:&mut[Key],reverse:bool)->bool{sampler::sort(keys,reverse).is_ok()}

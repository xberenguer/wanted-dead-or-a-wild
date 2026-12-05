#![no_std]
use core::mem::MaybeUninit;
use wanted_round::{symbol_scene::{self as ss,targets::{self,pool::{Pool,Ticket,Completion,Error}}},symbol_animation::Symbol,text_tween::{self as tt,State,Tween},reel_objects::ObjectState,text_presentation::resources::matrix::Affine};
type Scene=ss::compact::Graph<768,0,128,256>;
type Players=Pool<768,32>;
#[unsafe(no_mangle)]pub fn wanted_scene_bytes()->usize{core::mem::size_of::<Scene>()}
#[unsafe(no_mangle)]pub fn wanted_players_bytes()->usize{core::mem::size_of::<Players>()}
#[unsafe(no_mangle)]pub fn wanted_player_bytes()->usize{core::mem::size_of::<tt::Object>()}
#[unsafe(no_mangle)]pub fn wanted_players_alignment()->usize{core::mem::align_of::<Players>()}
#[unsafe(no_mangle)]pub fn wanted_players_initialize(p:&mut MaybeUninit<Players>)->Result<&mut Players,Error>{Players::initialize(p)}
#[unsafe(no_mangle)]pub fn wanted_players_register(p:&mut Players,s:Symbol,g:&mut Scene)->Result<(),Error>{p.register(s,g)}
#[unsafe(no_mangle)]pub fn wanted_players_begin(p:&mut Players,s:Symbol,r:&[Tween],g:&mut Scene)->Result<Ticket,Error>{p.begin(s,r,g)}
#[unsafe(no_mangle)]pub fn wanted_players_advance(p:&mut Players,s:Symbol,dt:f64,g:&mut Scene)->Result<(),Error>{p.advance(s,dt,g)}
#[unsafe(no_mangle)]pub fn wanted_players_completion(p:&mut Players,s:Symbol)->Result<Option<Completion>,Error>{p.next_completion(s)}
#[unsafe(no_mangle)]pub fn wanted_players_park(p:&mut Players,s:Symbol)->Result<bool,Error>{p.park(s)}
#[unsafe(no_mangle)]pub fn wanted_players_state(p:&mut Players,s:Symbol)->Result<State,Error>{p.state(s)}
#[unsafe(no_mangle)]pub fn wanted_players_epoch(p:&Players,t:Ticket)->bool{p.same_epoch(t)}
#[unsafe(no_mangle)]pub fn wanted_players_unregister(p:&mut Players,s:Symbol)->Result<(),Error>{p.unregister(s)}
#[unsafe(no_mangle)]pub fn wanted_bound_holder(g:&Scene,s:Symbol,o:ObjectState,a:Affine,r:[f64;4])->Result<ss::sampler::Holder,ss::sampler::Error>{targets::holder(g,s,o,a,r)}

#![no_std]
use core::mem::MaybeUninit;
use wanted_round::{line_presentation::{Pose,owners::{Owners,SharedOwners,Error,Handle,Event}},win_key::Key,win_presentation::LineVariant};
pub type Pool=SharedOwners<32,128,24,192,512>;
#[unsafe(no_mangle)]pub fn wanted_dense_line_bytes()->usize{core::mem::size_of::<Owners<32,128,24,192>>()}
#[unsafe(no_mangle)]pub fn wanted_shared_line_512_bytes()->usize{core::mem::size_of::<Pool>()}
#[unsafe(no_mangle)]pub fn wanted_shared_line_256_bytes()->usize{core::mem::size_of::<SharedOwners<32,128,24,192,256>>()}
#[unsafe(no_mangle)]pub fn wanted_shared_line_initialize(p:&mut MaybeUninit<Pool>)->Result<&mut Pool,Error>{Pool::initialize(p)}
#[unsafe(no_mangle)]pub fn wanted_shared_line_start(p:&mut Pool,v:LineVariant,k:&Key<192>,m:u32,c:u8,rows:[[u8;5];15])->Result<Handle,Error>{p.start(v,k,m,c,rows)}
#[unsafe(no_mangle)]pub fn wanted_shared_line_command(p:&mut Pool)->Result<Option<Event>,Error>{p.next_command_event()}
#[unsafe(no_mangle)]pub fn wanted_shared_line_begin_update(p:&mut Pool,v:LineVariant,dt:f64)->Result<(),Error>{p.begin_update(v,dt)}
#[unsafe(no_mangle)]pub fn wanted_shared_line_update(p:&mut Pool)->Result<Option<Event>,Error>{p.next_event()}
#[unsafe(no_mangle)]pub fn wanted_shared_line_pose(p:&Pool,h:Handle,path:usize,segment:usize)->Option<Pose>{p.view(h)?.actor.pose(path,segment)}
#[unsafe(no_mangle)]pub fn wanted_shared_line_release(p:&mut Pool,h:Handle)->Result<(),Error>{p.release(h)}

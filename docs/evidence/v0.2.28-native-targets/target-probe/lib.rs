#![no_std]
#![allow(dead_code)]
#[path="../../../../firmware/src/reel_owner.rs"]mod owner;
use core::mem::MaybeUninit;
use wanted_round::{app::App,reel_objects::{Retained,Registration,Provenance,Handle,depth},symbol_scene::targets::retained::{Peer,no_actors,Error as TargetError},reel_producer::{Boundary,Hooks}};
type Targets=owner::Targets;
#[repr(C)]struct LegacyArena{model:MaybeUninit<Retained<768,17>>,draws:[MaybeUninit<depth::Draw>;35],scope:[MaybeUninit<Handle>;768]}
#[unsafe(no_mangle)]pub fn wanted_native_arena_bytes()->usize{owner::MEMORY_BYTES}
#[unsafe(no_mangle)]pub fn wanted_native_resources_bytes()->usize{core::mem::size_of::<Targets>()}
#[unsafe(no_mangle)]pub fn wanted_legacy_arena_bytes()->usize{core::mem::size_of::<LegacyArena>()}
#[unsafe(no_mangle)]pub fn wanted_native_arena_alignment()->usize{owner::ALIGNMENT}
#[unsafe(no_mangle)]pub fn wanted_native_initialize<'a>(p:&'a mut MaybeUninit<owner::Arena>,a:&App,r:&[Registration],source:Provenance)->Result<owner::Owner<'a>,wanted_round::reel_vs::Error>{owner::Owner::initialize(p,a,0,r,source)}
#[unsafe(no_mangle)]pub fn wanted_native_observe(o:&mut owner::Owner<'_>,a:&App){o.observe(a)}
#[unsafe(no_mangle)]pub fn wanted_native_update(o:&mut owner::Owner<'_>,a:&App,t:u32){o.update(a,t)}
#[unsafe(no_mangle)]pub fn wanted_eager_target(r:&mut Targets,m:&mut Retained<768,17>,h:Handle)->Result<(),wanted_round::reel_producer::Error>{Peer{resources:r,emit:&mut no_actors}.at(Boundary::Eager(h),m)}
#[unsafe(no_mangle)]pub fn wanted_target_reset(r:&mut Targets,m:&mut Retained<768,17>,h:Handle)->Result<(),TargetError>{r.boundary(Boundary::ResetCleared(h),m,&mut no_actors)}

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

use wanted_round::{cell_presentation as cp,animation_starts as ast,renderer_admission::Registration as Reg,presentation_instances as pi,symbol_animation::Symbol};
type Bodies=cp::Bodies<64,128,24>;
type Starts=ast::Starts<32,256,24,cp::Cell,Reg>;
type Owner=pi::Instances<128,64,64,24,192,147,24>;
#[unsafe(no_mangle)]pub fn wanted_named_bytes()->usize{core::mem::size_of::<owner::Named>()}
#[unsafe(no_mangle)]pub fn wanted_bodies_bytes()->usize{core::mem::size_of::<Bodies>()}
#[unsafe(no_mangle)]pub fn wanted_mixed_starts_bytes()->usize{core::mem::size_of::<Starts>()}
#[unsafe(no_mangle)]pub fn wanted_common_owner_bytes()->usize{core::mem::size_of::<Owner>()}
#[unsafe(no_mangle)]pub fn wanted_mixed_duration(r:Reg)->Result<wanted_round::animation_presentation::Duration,ast::Error>{use ast::StartBody;r.duration()}
#[unsafe(no_mangle)]pub fn wanted_bodies_initialize(p:&mut MaybeUninit<Bodies>)->Result<&mut Bodies,cp::Error>{Bodies::initialize(p)}
#[unsafe(no_mangle)]pub fn wanted_body_begin(b:&mut Bodies,o:&mut Owner,h:pi::Handle,r:Reg,w:pi::Win,s:Symbol,p:u8,d:f64)->Result<(cp::Cell,cp::Scope),cp::Error>{b.begin_present(o,h,r,w,s,p,d,true)}
#[unsafe(no_mangle)]pub fn wanted_body_next(b:&mut Bodies,o:&mut Owner,s:cp::Scope)->Result<Option<cp::Event>,cp::Error>{b.next_event(s,o)}
#[unsafe(no_mangle)]pub fn wanted_text_layer_bytes()->usize{core::mem::size_of::<wanted_round::text_presentation::keyed::KeyedLayer<32,128,64,192>>()}
#[unsafe(no_mangle)]pub fn wanted_line_owners_bytes()->usize{core::mem::size_of::<wanted_round::line_presentation::owners::SharedOwners<32,128,24,192,512>>()}
#[unsafe(no_mangle)]pub fn wanted_marks_bytes()->usize{core::mem::size_of::<wanted_round::presentation_marks::Marks<768,8>>()}
#[unsafe(no_mangle)]pub fn wanted_timer_bytes()->usize{core::mem::size_of::<wanted_round::presentation_timers::TimerPool<1024,147>>()}
#[unsafe(no_mangle)]pub fn wanted_ends_bytes()->usize{core::mem::size_of::<wanted_round::tween_ends::Ends<32,24>>()}

#[unsafe(no_mangle)]pub fn wanted_shared_line256_bytes()->usize{core::mem::size_of::<wanted_round::line_presentation::owners::SharedOwners<32,128,24,192,256>>()}
#[unsafe(no_mangle)]pub fn wanted_object_bytes()->usize{core::mem::size_of::<wanted_round::text_tween::Object>()}
#[unsafe(no_mangle)]pub fn wanted_text_actor_bytes()->usize{core::mem::size_of::<wanted_round::text_presentation::Actor>()}
#[unsafe(no_mangle)]pub fn wanted_text_resources_bytes()->usize{core::mem::size_of::<wanted_round::text_presentation::resources::Resources>()}

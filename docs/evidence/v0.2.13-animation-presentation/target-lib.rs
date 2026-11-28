#![no_std]
use wanted_round::{animation_presentation::{Presentations,Cell,Scope,Config,Callback,Event},presentation_instances::{Instances,Handle},symbol_animation::{Symbol,Name,Bank},presentation_timers::TimerPool};
type Front=Presentations<256,16>;
type Owner=Instances<768,64,128,16,192,147,32>;
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_bytes()->usize{core::mem::size_of::<Front>()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_event_bytes()->usize{core::mem::size_of::<Event>()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_init(s:&mut core::mem::MaybeUninit<Front>)->bool{Front::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_start(f:&mut Front,o:&mut Owner,h:Handle,s:Symbol,p:u8,d:f64,c:Config,publish:bool)->Option<(Cell,Scope)>{f.begin_present(o,h,s,p,d,c,publish).ok()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_result(f:&mut Front,s:Scope,d:Option<f64>,l:bool)->bool{f.play_result(s,d,l).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_symbol(f:&mut Front,c:Cell)->Option<Scope>{f.begin_symbol_done(c).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_timer(f:&mut Front,c:Callback)->Option<Scope>{f.begin_timer(c).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_observe(f:&mut Front,c:Cell)->Option<Scope>{f.begin_observe(c).ok()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_next(f:&mut Front,s:Scope,o:&mut Owner)->Option<Event>{f.next_event(s,o).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_animation_presentations_release(f:&mut Front,c:Cell)->bool{f.release(c).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_requested_loop(b:&Bank<'_, '_>,s:Symbol,n:Name)->Option<bool>{b.requested_loop(s,n).ok()}
#[unsafe(no_mangle)]pub fn wanted_schedule_source_timer(t:&mut TimerPool<512,147>,b:u8,s:f64,id:u32)->bool{t.schedule_source(b,s,id).is_ok()}

#[unsafe(no_mangle)]pub fn wanted_current_instances_bytes()->usize{core::mem::size_of::<Owner>()}
#[unsafe(no_mangle)]pub fn wanted_current_lines_bytes()->usize{core::mem::size_of::<wanted_round::line_presentation::owners::Owners<16,16,32,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_texts_bytes()->usize{core::mem::size_of::<wanted_round::text_presentation::keyed::KeyedLayer<32,64,64,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_symbols_bytes()->usize{core::mem::size_of::<wanted_round::symbol_animation::Symbols<768,64,128,16,8>>()}
#[unsafe(no_mangle)]pub fn wanted_current_timers_bytes()->usize{core::mem::size_of::<TimerPool<512,147>>()}

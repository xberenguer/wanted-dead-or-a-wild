#![no_std]
use wanted_round::{presentation_instances::{Instances,Handle,Scope,Win,Config,Metrics,Event},win_key::Key,line_presentation::owners::Owners,text_presentation::keyed::KeyedLayer,symbol_animation::Symbols,presentation_timers::{TimerPool,Cursor}};
type Arena=Instances<768,64,128,16,192,147,32>;
#[unsafe(no_mangle)]pub fn wanted_instances_bytes()->usize{core::mem::size_of::<Arena>()}
#[unsafe(no_mangle)]pub fn wanted_instances_view_bytes()->usize{core::mem::size_of::<wanted_round::presentation_instances::View>()}
#[unsafe(no_mangle)]pub fn wanted_current_lines_bytes()->usize{core::mem::size_of::<Owners<16,16,32,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_texts_bytes()->usize{core::mem::size_of::<KeyedLayer<32,64,64,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_symbols_bytes()->usize{core::mem::size_of::<Symbols<768,64,128,16,8>>()}
#[unsafe(no_mangle)]pub fn wanted_current_timers_bytes()->usize{core::mem::size_of::<TimerPool<512,147>>()}
#[unsafe(no_mangle)]pub fn wanted_current_timer_cursor_bytes()->usize{core::mem::size_of::<Cursor<147>>()}
#[unsafe(no_mangle)]pub fn wanted_instances_init(s:&mut core::mem::MaybeUninit<Arena>)->bool{Arena::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_register(a:&mut Arena,r:u8,c:Config)->bool{a.register(r,c).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_create(a:&mut Arena,r:u8,k:&Key<192>,w:Win,p:Option<u8>)->Option<Scope>{a.begin_create(r,k,w,p).ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_end(a:&mut Arena,r:u8,k:&Key<192>)->Option<Scope>{a.begin_end(r,k).ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_clear(a:&mut Arena,r:u8)->Option<Scope>{a.begin_clear(r).ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_signal(a:&mut Arena,h:Handle,n:u8)->Option<Scope>{match n{0=>a.begin_gate(h),1=>a.begin_show(h),2=>a.begin_complete(h),_=>a.begin_finish_end(h)}.ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_next(a:&mut Arena,s:Scope)->Option<Event>{a.next_event(s).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_instances_metrics(a:&mut Arena,h:Handle,m:Metrics)->bool{a.set_metrics(h,m).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_max(a:&Arena,r:u8)->Option<f64>{a.max_duration(r).ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_retain(a:&mut Arena,h:Handle)->bool{a.retain(h).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_unretain(a:&mut Arena,h:Handle)->bool{a.unretain(h).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_release(a:&mut Arena,h:Handle)->bool{a.release(h).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_instances_next_releasable(a:&Arena)->Option<Handle>{a.next_releasable()}

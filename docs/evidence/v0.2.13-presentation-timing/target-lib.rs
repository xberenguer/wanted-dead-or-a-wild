#![no_std]
use wanted_round::{presentation_grid::Timing,presentation_timers::{TimerPool,Cursor},line_presentation::owners::Owners,text_presentation::keyed::KeyedLayer};
type Timers=TimerPool<512,147>;
#[unsafe(no_mangle)]pub fn wanted_presentation_timers_bytes()->usize{core::mem::size_of::<Timers>()}
#[unsafe(no_mangle)]pub fn wanted_presentation_cursor_bytes()->usize{core::mem::size_of::<Cursor<147>>()}
#[unsafe(no_mangle)]pub fn wanted_current_lines_bytes()->usize{core::mem::size_of::<Owners<16,16,32,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_texts_bytes()->usize{core::mem::size_of::<KeyedLayer<32,64,64,192>>()}
#[unsafe(no_mangle)]pub fn wanted_presentation_timers_init(s:&mut core::mem::MaybeUninit<Timers>){Timers::initialize(s);}
#[unsafe(no_mangle)]pub fn wanted_presentation_timer_schedule(t:&mut Timers,b:u8,d:f64,tag:u32)->bool{t.schedule(b,d,tag).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_presentation_timer_next(t:&mut Timers,c:&mut Cursor<147>)->Option<u32>{t.next_expired(c)}
#[unsafe(no_mangle)]pub fn wanted_presentation_delays(mask:u32,col:f64,out:&mut[Option<f64>;25])->bool{let t=Timing{base:0.,rows:0.,columns:col,random:0.};let Ok(v)=t.delays(mask,||0.37)else{return false};*out=v;true}

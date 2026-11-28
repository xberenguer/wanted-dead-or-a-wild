#![no_std]
use wanted_round::{animation_starts::{Starts,Group,Scope,Selected,Callback,Event},animation_presentation::{Cell,Config},presentation_instances::{Instances,Win},presentation_marks::Marks,win_key::Key};
type Parent=Starts<128,256,16>;
type Owner=Instances<768,64,128,16,192,147,32>;
type Markers=Marks<768>;
#[unsafe(no_mangle)]pub fn wanted_parent_starts_bytes()->usize{core::mem::size_of::<Parent>()}
#[unsafe(no_mangle)]pub fn wanted_parent_markers_bytes()->usize{core::mem::size_of::<Markers>()}
#[unsafe(no_mangle)]pub fn wanted_parent_event_bytes()->usize{core::mem::size_of::<Event>()}
#[unsafe(no_mangle)]pub fn wanted_parent_init(s:&mut core::mem::MaybeUninit<Parent>)->bool{Parent::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_parent_markers_init(s:&mut core::mem::MaybeUninit<Markers>){let _=Markers::initialize(s);}
#[unsafe(no_mangle)]pub fn wanted_parent_begin(p:&mut Parent,o:&mut Owner,r:u8,k:&Key<192>,w:Win,phase:Option<u8>,c:Config)->Option<(Group,Scope)>{p.begin_start(o,r,k,w,phase,c).ok()}
#[unsafe(no_mangle)]pub fn wanted_parent_select(p:&mut Parent,s:Scope,c:&[Selected])->bool{p.select_result(s,c).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_parent_presented(p:&mut Parent,s:Scope,c:Cell)->bool{p.presented_result(s,c).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_parent_done(p:&mut Parent,c:Cell)->Option<Scope>{p.begin_cell_done(c).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_parent_timer(p:&mut Parent,c:Callback)->Option<Scope>{p.begin_timer(c).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_parent_next(p:&mut Parent,s:Scope,o:&mut Owner,m:&mut Markers)->Option<Event>{p.next_event(s,o,m).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_parent_release(p:&mut Parent,g:Group,o:&mut Owner)->bool{p.release(g,o).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_parent_select_bound(d:&wanted_round::renderer_admission::Dispatcher,r:wanted_round::renderer_admission::Registration,c:&wanted_round::renderer_admission::Cursor,context:wanted_round::renderer_admission::Context,g:&wanted_round::renderer_admission::Grids<'_>)->bool{wanted_round::animation_starts::select(d,r,c,context,g,||0.37).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_current_instances_bytes()->usize{core::mem::size_of::<Owner>()}
#[unsafe(no_mangle)]pub fn wanted_current_lines_bytes()->usize{core::mem::size_of::<wanted_round::line_presentation::owners::Owners<16,16,32,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_texts_bytes()->usize{core::mem::size_of::<wanted_round::text_presentation::keyed::KeyedLayer<32,64,64,192>>()}
#[unsafe(no_mangle)]pub fn wanted_current_symbols_bytes()->usize{core::mem::size_of::<wanted_round::symbol_animation::Symbols<768,64,128,16,8>>()}
#[unsafe(no_mangle)]pub fn wanted_current_timers_bytes()->usize{core::mem::size_of::<wanted_round::presentation_timers::TimerPool<512,147>>()}
#[unsafe(no_mangle)]pub fn wanted_current_cells_bytes()->usize{core::mem::size_of::<wanted_round::animation_presentation::Presentations<256,16>>()}

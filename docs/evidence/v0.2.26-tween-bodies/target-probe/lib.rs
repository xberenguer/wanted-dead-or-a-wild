#![no_std]
use core::mem::MaybeUninit;
use wanted_round::{animation_starts as a,animation_presentation as ap,presentation_instances as pi,presentation_marks::Marks,renderer_admission::Registration,symbol_animation::Symbol,tween_ends as e,tween_presentation as f,win_key::Key};
type Owner=pi::Instances<32,16,24,24,192,147,16>;
type Flow=f::Presentations<64,24>;
type Ends=e::Ends<16,24>;
type Starts=a::Starts<8,64,24,f::Cell,Registration>;
type OldStarts=a::Starts<8,64,24,ap::Cell,ap::Config>;
#[unsafe(no_mangle)]pub fn wanted_flow_bytes()->usize{core::mem::size_of::<Flow>()}
#[unsafe(no_mangle)]pub fn wanted_ends_bytes()->usize{core::mem::size_of::<Ends>()}
#[unsafe(no_mangle)]pub fn wanted_starts_bytes()->usize{core::mem::size_of::<Starts>()}
#[unsafe(no_mangle)]pub fn wanted_animation_starts_bytes()->usize{core::mem::size_of::<OldStarts>()}
#[unsafe(no_mangle)]pub fn wanted_flow_alignment()->usize{core::mem::align_of::<Flow>()}
#[unsafe(no_mangle)]pub fn wanted_flow_initialize(s:&mut MaybeUninit<Flow>)->Result<&mut Flow,f::Error>{Flow::initialize(s)}
#[unsafe(no_mangle)]pub fn wanted_flow_begin(f:&mut Flow,o:&mut Owner,h:pi::Handle,r:Registration,w:pi::Win,s:Symbol,p:u8,d:f64)->Result<(f::Cell,f::Scope),f::Error>{f.begin_present(o,h,r,w,s,p,d,true)}
#[unsafe(no_mangle)]pub fn wanted_flow_end_cell(f:&mut Flow,o:&mut Owner,h:pi::Handle,r:Registration,w:pi::Win,s:Symbol,p:u8,d:f64)->Result<(f::Cell,f::Scope),f::Error>{f.begin_end_cell(o,h,r,w,s,p,d)}
#[unsafe(no_mangle)]pub fn wanted_flow_next(f:&mut Flow,s:f::Scope,o:&mut Owner)->Result<Option<f::Event>,f::Error>{f.next_event(s,o)}
#[unsafe(no_mangle)]pub fn wanted_flow_target(f:&mut Flow,c:f::Cell,t:Option<f::Target>)->Result<(),f::Error>{f.target_result(c,t)}
#[unsafe(no_mangle)]pub fn wanted_flow_play(f:&mut Flow,c:f::Cell,p:f::Playback)->Result<(),f::Error>{f.play_return(c,p)}
#[unsafe(no_mangle)]pub fn wanted_flow_done(f:&mut Flow,c:f::Cell)->Result<Option<f::Scope>,f::Error>{f.begin_tween_done(c)}
#[unsafe(no_mangle)]pub fn wanted_flow_timer(f:&mut Flow,c:f::Cell)->Result<Option<f::Scope>,f::Error>{f.begin_timer(c)}
#[unsafe(no_mangle)]pub fn wanted_flow_observe(f:&mut Flow,c:f::Cell)->Result<f::Scope,f::Error>{f.begin_observe(c)}
#[unsafe(no_mangle)]pub fn wanted_flow_release(f:&mut Flow,c:f::Cell,o:&mut Owner)->Result<(),f::Error>{f.release(c,o)}
#[unsafe(no_mangle)]pub fn wanted_ends_initialize(s:&mut MaybeUninit<Ends>)->Result<&mut Ends,e::Error>{Ends::initialize(s)}
#[unsafe(no_mangle)]pub fn wanted_ends_begin(e:&mut Ends,o:&mut Owner,h:pi::Handle,r:Registration,w:pi::Win,m:u32)->Result<(e::End,e::Scope),e::Error>{e.begin_body(o,h,r,w,m)}
#[unsafe(no_mangle)]pub fn wanted_ends_next(e:&mut Ends,s:e::Scope,o:&mut Owner)->Result<Option<e::Event>,e::Error>{e.next_event(s,o)}
#[unsafe(no_mangle)]pub fn wanted_ends_grid(e:&mut Ends,id:e::End,g:e::Grid)->Result<(),e::Error>{e.grid_result(id,g)}
#[unsafe(no_mangle)]pub fn wanted_ends_read(e:&mut Ends,id:e::End,v:Option<(Symbol,f64)>)->Result<(),e::Error>{e.read_result(id,v)}
#[unsafe(no_mangle)]pub fn wanted_ends_cell(e:&mut Ends,id:e::End,c:f::Cell)->Result<(),e::Error>{e.cell_return(id,c)}
#[unsafe(no_mangle)]pub fn wanted_ends_done(e:&mut Ends,id:e::End,c:f::Cell)->Result<Option<e::Scope>,e::Error>{e.begin_done(id,c)}
#[unsafe(no_mangle)]pub fn wanted_ends_release(e:&mut Ends,id:e::End,o:&mut Owner)->Result<(),e::Error>{e.release(id,o)}
#[unsafe(no_mangle)]pub fn wanted_starts_begin(a:&mut Starts,o:&mut Owner,r:Registration,k:&Key<192>,w:pi::Win)->Result<(a::Group,a::Scope),a::Error>{a.begin_start(o,r.index(),k,w,Some(4),r)}
#[unsafe(no_mangle)]pub fn wanted_starts_next(a:&mut Starts,s:a::Scope,o:&mut Owner,m:&mut Marks<128>)->Result<Option<a::Event<f::Cell,Registration>>,a::Error>{a.next_event(s,o,m)}
#[unsafe(no_mangle)]pub fn wanted_starts_presented(a:&mut Starts,s:a::Scope,c:f::Cell)->Result<(),a::Error>{a.presented_result(s,c)}
#[unsafe(no_mangle)]pub fn wanted_starts_done(a:&mut Starts,c:f::Cell)->Result<Option<a::Scope>,a::Error>{a.begin_cell_done(c)}
#[unsafe(no_mangle)]pub fn wanted_custom_end(o:&mut Owner,r:u8,k:&Key<192>)->Result<pi::Scope,pi::Error>{o.begin_custom_end(r,k)}

#[unsafe(no_mangle)]pub fn wanted_start_select(d:&wanted_round::renderer_admission::Dispatcher,r:Registration,c:&wanted_round::renderer_admission::Cursor,ctx:wanted_round::renderer_admission::Context,g:&wanted_round::renderer_admission::Grids<'_>)->Result<a::Selection,a::Error>{a::select(d,r,c,ctx,g,||0.75)}

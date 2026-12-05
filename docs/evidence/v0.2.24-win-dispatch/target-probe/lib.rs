#![no_std]
use wanted_round::{renderer_admission::{Registration,Catalog,Context,Grids},win_dispatch::{Renderer,Show,Event,Error},win_run::{self,Step,Run},show_win::{Invocation,Actor,Callback,Future}};
#[unsafe(no_mangle)]pub fn wanted_dispatcher_bytes()->usize{core::mem::size_of::<Renderer>()}
#[unsafe(no_mangle)]pub fn wanted_typed_parent_bytes()->usize{core::mem::size_of::<Invocation<80,Registration>>()}
#[unsafe(no_mangle)]pub fn wanted_wide_parent_bytes()->usize{core::mem::size_of::<Invocation<80,Actor>>()}
#[unsafe(no_mangle)]pub fn wanted_typed_show_bytes()->usize{core::mem::size_of::<Show<80>>()}
#[unsafe(no_mangle)]pub fn wanted_bound_show_bytes()->usize{core::mem::size_of::<win_run::Show<80,Registration>>()}
#[unsafe(no_mangle)]pub fn wanted_wide_bound_show_bytes()->usize{core::mem::size_of::<win_run::Show<80>>()}
#[unsafe(no_mangle)]pub fn wanted_dispatch_alignment()->usize{core::mem::align_of::<Show<80>>()}
#[unsafe(no_mangle)]pub fn wanted_dispatch_new(id:u64,c:Catalog)->Result<Renderer,Error>{Renderer::new(id,c)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_begin(r:&Renderer,id:u64,s:Step)->Result<Show<80>,Error>{r.begin(id,s,None,false)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_next(r:&mut Renderer,s:&mut Show<80>)->Result<Option<Event>,Error>{r.next(s)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_admit(r:&Renderer,s:&Show<80>,c:Context,g:&Grids<'_>)->Result<wanted_round::renderer_admission::Admission,Error>{r.admit(s,c,g)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_select(r:&Renderer,s:&Show<80>,c:Context,g:&Grids<'_>)->Result<wanted_round::animation_starts::Selection,Error>{r.select_animation(s,c,g,||0.)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_start(s:&mut Show<80>,c:Callback,f:Future)->Result<(),Error>{s.start_return(c,f)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_start_ready(s:&mut Show<80>,c:Callback)->Result<bool,Error>{s.start_ready(c)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_end(s:&mut Show<80>,c:Callback,f:Future)->Result<(),Error>{s.end_return(c,f)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_end_ready(s:&mut Show<80>,c:Callback)->Result<bool,Error>{s.end_ready(c)}
#[unsafe(no_mangle)]pub fn wanted_dispatch_observe(s:&mut Show<80>)->Result<(),Error>{s.begin_observe()}
#[unsafe(no_mangle)]pub fn wanted_dispatch_resolve(s:&mut Show<80>,r:&mut Run)->Result<(),Error>{s.resolve(r)}

#![no_std]
use wanted_round::{renderer_admission::*,win_sequence::SummaryBehavior};
#[unsafe(no_mangle)] pub fn wanted_dispatcher_bytes()->usize{core::mem::size_of::<Dispatcher>()}
#[unsafe(no_mangle)] pub fn wanted_cursor_bytes()->usize{core::mem::size_of::<Cursor>()}
#[unsafe(no_mangle)] pub fn wanted_dispatcher_start(d:&mut Dispatcher)->bool{d.begin(Phase::Wins,SummaryBehavior::None,Win{symbol:Some(1),mask:31,count:3,cents:10,position:None}).is_ok()}
#[unsafe(no_mangle)] pub fn wanted_dispatcher_admit(d:&Dispatcher,r:Registration,c:&Cursor,ctx:Context,g:&Grids<'_>)->u32{match d.admit(r,c,ctx,g){Admission::Skip=>u32::MAX,Admission::Start{cells}=>cells}}
#[unsafe(no_mangle)] pub fn wanted_dispatcher_next(d:&Dispatcher,c:&mut Cursor)->u8{d.next(c).map_or(u8::MAX,|r|r.index())}
#[unsafe(no_mangle)] pub fn wanted_dispatcher_new(c:Catalog)->Option<Dispatcher>{Dispatcher::new(c).ok()}

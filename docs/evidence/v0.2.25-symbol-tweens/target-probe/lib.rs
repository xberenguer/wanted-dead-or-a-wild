#![no_std]
use wanted_round::{renderer_admission::Registration,symbol_tween::{self as st,Batch},text_tween::{self as tt,Object,State,Completion}};
#[unsafe(no_mangle)] pub fn wanted_tween_object_bytes()->usize{core::mem::size_of::<Object>()}
#[unsafe(no_mangle)] pub fn wanted_tween_object_alignment()->usize{core::mem::align_of::<Object>()}
#[unsafe(no_mangle)] pub fn wanted_tween_batch_bytes()->usize{core::mem::size_of::<Batch>()}
#[unsafe(no_mangle)] pub fn wanted_tween_new(s:State)->Result<Object,tt::Error>{Object::with_state(s)}
#[unsafe(no_mangle)] pub fn wanted_tween_sync(o:&mut Object,s:State)->Result<(),tt::Error>{o.sync_state(s)}
#[unsafe(no_mangle)] pub fn wanted_tween_calculate(r:Registration,delay:f64)->Result<Batch,st::Error>{st::calculate(Some(st::registration(r)?.start),delay)}
#[unsafe(no_mangle)] pub fn wanted_tween_begin(o:&mut Object,b:&Batch)->Result<u32,tt::Error>{o.begin(b.as_slice())}
#[unsafe(no_mangle)] pub fn wanted_tween_update(o:&mut Object,dt:f64)->Result<(),tt::Error>{o.advance(dt)}
#[unsafe(no_mangle)] pub fn wanted_tween_state(o:&Object)->State{o.state()}
#[unsafe(no_mangle)] pub fn wanted_tween_complete(o:&mut Object)->Option<Completion>{o.next_completion()}

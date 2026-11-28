#![no_std]
use core::mem::{size_of,MaybeUninit};
use wanted_round::{line_presentation::{Actor,owners::Owners},win_key::Key,win_presentation::LineVariant,text_presentation::keyed::KeyedLayer};
type Lines=Owners<16,16,32,192>;
#[unsafe(no_mangle)]pub fn wanted_lines_bytes()->usize{size_of::<Lines>()}
#[unsafe(no_mangle)]pub fn wanted_line_bytes()->usize{size_of::<Actor>()}
#[unsafe(no_mangle)]pub fn wanted_texts_bytes()->usize{size_of::<KeyedLayer<32,64,64,192>>()}
#[unsafe(no_mangle)]pub fn wanted_lines_initialize(s:&mut MaybeUninit<Lines>)->bool{Lines::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_start(o:&mut Lines,mask:u32,count:u8,rows:[[u8;5];15])->bool{let Ok(k)=Key::native(Some(3),mask,count,100,None,None,Some(&[]))else{return false};o.start(LineVariant::Normal,&k,mask,count,rows).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_command(o:&mut Lines)->bool{let Some(scope)=o.current_call()else{return true};o.next_call_event(scope).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_begin(o:&mut Lines,dt:f64)->bool{o.begin_update(LineVariant::Normal,dt).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_next(o:&mut Lines)->bool{o.next_event().is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_release(o:&mut Lines)->bool{let Some(h)=o.next_releasable()else{return true};o.release(h).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_end(o:&mut Lines)->bool{let Ok(k)=Key::native(Some(3),31,5,100,None,None,Some(&[]))else{return false};o.end_key(LineVariant::Normal,&k).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_clear(o:&mut Lines)->bool{o.clear(LineVariant::Normal).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_lines_duration(o:&Lines)->f64{o.max_duration(LineVariant::Normal)}
#[unsafe(no_mangle)]pub fn wanted_lines_read(o:&Lines)->u64{let Some((m,rank))=o.next_attached_after(0)else{return 0};let Some(v)=o.view(m.handle)else{return 0};rank+v.members.count_ones() as u64}

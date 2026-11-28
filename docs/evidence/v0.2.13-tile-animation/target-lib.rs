#![no_std]
use wanted_round::tile_animation::*;
#[derive(Clone,Copy)] pub struct Surface { pub tile:Option<Tile>,pub width:Option<f64>,pub height:Option<f64> }
impl Material for Surface { fn targets(&self)->usize{1}fn diffuse(&self,_:u8)->Option<Tile>{self.tile}fn width(&self,_:u8)->Option<f64>{self.width}fn height(&self,_:u8)->Option<f64>{self.height}fn set_diffuse(&mut self,_:u8,v:Option<Tile>){self.tile=v}fn set_width(&mut self,_:u8,v:Option<f64>){self.width=v}fn set_height(&mut self,_:u8,v:Option<f64>){self.height=v} }
type Core=Animator<8>;
#[unsafe(no_mangle)]pub fn wanted_tile_bytes()->usize{core::mem::size_of::<Core>()}
#[unsafe(no_mangle)]pub fn wanted_tile_snapshot_bytes()->usize{core::mem::size_of::<Snapshot>()}
#[unsafe(no_mangle)]pub fn wanted_tile_new(s:&Surface)->Option<Core>{Core::new(s).ok()}
#[unsafe(no_mangle)]pub fn wanted_tile_play(a:&mut Core,c:&mut[Animation<'_>],s:&mut Surface,index:usize)->bool{a.play(c,index,None,None,None,Future::Observed(1),s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_tile_update(a:&mut Core,c:&[Animation<'_>],s:&mut Surface,dt:f64)->Option<Scope>{a.begin_update(dt,c,s).ok().flatten()}
#[unsafe(no_mangle)]pub fn wanted_tile_cancel(a:&mut Core,c:&[Animation<'_>],s:&mut Surface)->Option<Scope>{a.begin_cancel(c,s).ok()}
#[unsafe(no_mangle)]pub fn wanted_tile_stop(a:&mut Core,c:&mut[Animation<'_>])->bool{a.stop(c,Stop::Default,None,Future::Observed(2)).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_tile_next(a:&mut Core,c:&mut[Animation<'_>],s:&mut Surface,scope:Scope)->u32{match a.next_event(scope,c,s){Ok(Some(Event::Complete(t)))=>t,Ok(None)=>u32::MAX,Err(_)=>0}}

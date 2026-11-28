#![no_std]
use wanted_round::{symbol_animation::*,tile_animation::{self as tile,Material,Future}};
type Core=Symbols<768,64,128,16,8>;
pub struct Surface { tile:Option<tile::Tile>,width:Option<f64>,height:Option<f64> }
impl Material for Surface {fn targets(&self)->usize{1}fn diffuse(&self,_:u8)->Option<tile::Tile>{self.tile}fn width(&self,_:u8)->Option<f64>{self.width}fn height(&self,_:u8)->Option<f64>{self.height}fn set_diffuse(&mut self,_:u8,v:Option<tile::Tile>){self.tile=v}fn set_width(&mut self,_:u8,v:Option<f64>){self.width=v}fn set_height(&mut self,_:u8,v:Option<f64>){self.height=v}}
pub struct Layout{nodes:[Node;2],surfaces:[Surface;2],overlay:Option<Name>}
impl Scene for Layout {type Surface=Surface;fn base(&self,_:Symbol)->Result<Element,Error>{Ok(Element(1))}fn overlay(&self,_:Symbol,n:Name)->Option<Element>{if self.overlay==Some(n){Some(Element(2))}else{None}}fn create_overlay(&mut self,_:Symbol,n:Name,t:Option<tile::Tile>,_:usize,_:&Bank<'_,'_>)->Result<Element,Error>{self.overlay=Some(n);self.surfaces[1].tile=t;Ok(Element(2))}fn node(&self,e:Element)->Result<Node,Error>{self.nodes.get(e.0 as usize-1).copied().ok_or(Error::Scene)}fn node_mut(&mut self,e:Element)->Result<&mut Node,Error>{self.nodes.get_mut(e.0 as usize-1).ok_or(Error::Scene)}fn material_mut(&mut self,e:Element)->Result<&mut Surface,Error>{self.surfaces.get_mut(e.0 as usize-1).ok_or(Error::Scene)}fn child_count(&self,_:Symbol)->usize{if self.overlay.is_some(){2}else{1}}fn child_at(&self,_:Symbol,i:usize)->Option<Element>{if i<self.child_count(Symbol(1)){Some(Element(i as u32+1))}else{None}}fn animation_child(&self,e:Element)->bool{e.0==2}fn detach(&mut self,_:Element)->Result<(),Error>{self.overlay=None;Ok(())}fn stencil(&self,_:Element)->Result<Option<u32>,Error>{Ok(Some(1))}fn set_stencil(&mut self,_:Element,_:Option<u32>)->Result<(),Error>{Ok(())}}
#[unsafe(no_mangle)]pub fn wanted_symbols_bytes()->usize{core::mem::size_of::<Core>()}
#[unsafe(no_mangle)]pub fn wanted_symbol_state_bytes()->usize{core::mem::size_of::<State>()}
#[unsafe(no_mangle)]pub fn wanted_symbols_init(s:&mut core::mem::MaybeUninit<Core>)->bool{Core::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_symbols_register(s:&mut Core,id:u16)->bool{s.register(Symbol(id)).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_symbols_play(s:&mut Core,id:u16,n:u16)->Option<Scope>{s.begin_play(Symbol(id),Name(n),0.,Future::Observed(1)).ok()}
#[unsafe(no_mangle)]pub fn wanted_symbols_update(s:&mut Core,id:u16,dt:f64)->Option<Scope>{s.begin_update(Symbol(id),dt).ok()}
#[unsafe(no_mangle)]pub fn wanted_symbols_cancel(s:&mut Core,id:u16)->Option<Scope>{s.begin_cancel(Symbol(id)).ok()}
#[unsafe(no_mangle)]pub fn wanted_symbols_next(s:&mut Core,b:&mut Bank<'_,'_>,g:&mut Layout,c:Scope)->u32{match s.next_event(c,b,g){Ok(Some(Event::Complete(n)))=>n,Ok(None)=>u32::MAX,Err(_)=>0}}
#[unsafe(no_mangle)]pub fn wanted_symbols_release(s:&mut Core)->bool{let Some(h)=s.next_releasable()else{return true};s.release(h).is_ok()}

#![no_std]
use wanted_round::{symbol_scene::{Graph,Construction,Surface},symbol_animation::{Symbols,Symbol,Name,Element,Node,Scene,Scope,Event},symbol_catalog::Catalog};
type Arena=Graph<768,64>;
type Animators=Symbols<768,64,128,16,8>;
#[unsafe(no_mangle)]pub fn wanted_scene_bytes()->usize{core::mem::size_of::<Arena>()}
#[unsafe(no_mangle)]pub fn wanted_scene_surface_bytes()->usize{core::mem::size_of::<Surface>()}
#[unsafe(no_mangle)]pub fn wanted_scene_construction_bytes()->usize{core::mem::size_of::<Construction>()}
#[unsafe(no_mangle)]pub fn wanted_scene_catalog_bytes()->usize{core::mem::size_of::<Catalog>()}
#[unsafe(no_mangle)]pub fn wanted_scene_init(s:&mut core::mem::MaybeUninit<Arena>)->bool{Arena::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_scene_bind(a:&mut Arena,s:Symbol,n:Name)->Option<Element>{a.bind(s,Construction::original(n)?).ok()}
#[unsafe(no_mangle)]pub fn wanted_scene_node(a:&Arena,e:Element)->Option<Node>{a.node(e).ok()}
#[unsafe(no_mangle)]pub fn wanted_scene_pump(a:&mut Arena,s:&mut Animators,c:&mut Catalog,scope:Scope)->Option<Event>{s.next_event(scope,&mut c.bank(),a).ok().flatten()}

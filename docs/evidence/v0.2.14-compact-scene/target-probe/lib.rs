#![no_std]
use wanted_round::{symbol_scene::{Graph as Baseline,compact::Graph},symbol_animation::{Symbols,Symbol,Name,Element,Node,Scene,Scope,Event},symbol_catalog::Catalog};
type Arena=Graph<768,64,128,256>;type Animators=Symbols<768,64,128,16,8>;
#[unsafe(no_mangle)]pub fn wanted_compact_scene_bytes()->usize{core::mem::size_of::<Arena>()}
#[unsafe(no_mangle)]pub fn wanted_unshared_scene_bytes()->usize{core::mem::size_of::<Baseline<768,64>>()}
#[unsafe(no_mangle)]pub fn wanted_scene_catalog_bytes()->usize{core::mem::size_of::<Catalog>()}
#[unsafe(no_mangle)]pub fn wanted_compact_init(s:&mut core::mem::MaybeUninit<Arena>)->bool{Arena::initialize(s).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_compact_bind(a:&mut Arena,s:Symbol,n:Name)->Option<Element>{a.bind(s,super_construction(n)?).ok()}
fn super_construction(n:Name)->Option<wanted_round::symbol_scene::Construction>{wanted_round::symbol_scene::Construction::original(n)}
#[unsafe(no_mangle)]pub fn wanted_compact_node(a:&Arena,e:Element)->Option<Node>{a.node(e).ok()}
#[unsafe(no_mangle)]pub fn wanted_compact_live(a:&mut Arena,s:Symbol,v:bool)->bool{a.set_live(s,v).is_ok()}
#[unsafe(no_mangle)]pub fn wanted_compact_fold(a:&mut Arena)->bool{a.compact().is_ok()}
#[unsafe(no_mangle)]pub fn wanted_compact_audit(a:&Arena)->bool{a.audit().is_ok()}
#[unsafe(no_mangle)]pub fn wanted_compact_pump(a:&mut Arena,s:&mut Animators,c:&mut Catalog,scope:Scope)->Option<Event>{s.next_event(scope,&mut c.bank(),a).ok().flatten()}

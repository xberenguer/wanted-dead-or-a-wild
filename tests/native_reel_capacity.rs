use wanted_round::reel_producer::*;
use retained::{Retained,Fresh,Provenance,Registration};
fn fresh()->Fresh{Fresh{x:0.,y:0.,z:0.,resting_z:0.,visible:true,layer:0,flags:0,stenciled:Some(false)}}
#[test]fn seventeen_kind_historical_peaks_retain_595_objects_not_35(){
 let mut arena=Box::<Retained<768,17>>::new_uninit();let regs=core::array::from_fn::<_,17,_>(|kind|Registration{kind:kind as u8,preallocate:5});let m=Retained::initialize(&mut arena,&regs,Provenance::NativePolicy{sha256:[1;32]}).unwrap();let p=Producer::new(Config::wanted_backings()).unwrap();
 let mut highest=0;for pass in 0..3{for kind in 0..17{let handles:Vec<_>=(0..35).map(|_|{let h=m.checkout(kind,fresh()).unwrap();highest=highest.max(h.key());m.parent_write(h,true).unwrap();h}).collect();for h in handles{p.remove_symbol(m,h,&mut NoHooks).unwrap();}}assert_eq!(highest,595,"historical highwater retained after pass{pass}");}
 let seed=m.identity().first_handle().unwrap();let mut stack=[seed;768];for kind in 0..17{assert_eq!(m.identity().pool_stack(kind,&mut stack).unwrap(),35);}
}
#[test]fn capacity256_is_a_bounded_capacity_not_the_original_unbounded_pool_limit(){
 let mut arena=Box::<Retained<256,17>>::new_uninit();let regs=core::array::from_fn::<_,17,_>(|kind|Registration{kind:kind as u8,preallocate:5});let m=Retained::initialize(&mut arena,&regs,Provenance::NativePolicy{sha256:[1;32]}).unwrap();let p=Producer::new(Config::wanted_backings()).unwrap();let mut exhausted=false;for kind in 0..17{let mut live=Vec::new();for _ in 0..35{match m.checkout(kind,fresh()){Ok(h)=>{m.parent_write(h,true).unwrap();live.push(h)},Err(_)=>{exhausted=true;break}}}for h in live{p.remove_symbol(m,h,&mut NoHooks).unwrap()}if exhausted{break}}assert!(exhausted);
}

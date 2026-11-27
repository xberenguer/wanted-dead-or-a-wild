#[allow(dead_code)]#[path="../firmware/src/reel_owner.rs"]mod reel_owner;
use wanted_round::{app::App,reel_objects::{Registration,Provenance},render::{Canvas,NoReelEffects,PIXELS}};
#[test]fn caller_owned_arena_initializes_in_place_and_draw_adapter_compiles(){
 let mut app=App::fresh_boot(1,None);let regs=core::array::from_fn::<_,17,_>(|kind|Registration{kind:kind as u8,preallocate:5});let mut memory=Box::<reel_owner::Arena>::new_uninit();let mut owner=reel_owner::Owner::initialize(&mut memory,&app,0,&regs,Provenance::NativePolicy{sha256:[1;32]}).unwrap();assert!(owner.usable());assert!(reel_owner::MEMORY_BYTES>74000);assert!(reel_owner::ALIGNMENT>=8);
 app.large_button(false,0);owner.observe(&app);for _ in 0..5{app.large_button(false,0);owner.observe(&app)}for _ in 0..6{app.small_button(false,0);owner.observe(&app)}app.large_button(false,0);owner.observe(&app);app.large_button(false,100);owner.observe(&app);app.tick(133);owner.observe(&app);owner.update(&app,133);assert!(owner.usable());
 let data=std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/wanted-assets.bin")).unwrap();let mut p:Box<[u16;PIXELS]>=vec![0;PIXELS].into_boxed_slice().try_into().unwrap();let mut inner=NoReelEffects;let mut frame=owner.frame(&data[..],None,&mut inner);Canvas{pixels:&mut p,data:&data[..],sprites:None}.draw_with_effects(&app,133,&mut frame);
 owner.invalidate();owner.invalidate();assert!(!owner.usable());assert_eq!(owner.faults,1);
}

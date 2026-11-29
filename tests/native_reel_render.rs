use wanted_round::reel_producer::*;
use retained::{Retained,Handle,Registration,Provenance,depth};
use wanted_round::{app::{App,Screen},render::{Canvas,ReelEffects,NoReelEffects,PIXELS}};
fn fund(a:&mut App){for _ in 0..5{a.large_button(false,0)}for _ in 0..6{a.small_button(false,0)}a.large_button(false,0);assert_eq!(a.screen,Screen::Game)}
fn setup<'a>(storage:&'a mut core::mem::MaybeUninit<Retained<768,17>>,a:&App)->(&'a mut Retained<768,17>,native::NativeSession){let regs=core::array::from_fn::<_,17,_>(|kind|Registration{kind:kind as u8,preallocate:5});let m=Retained::initialize(storage,&regs,Provenance::NativePolicy{sha256:[1;32]}).unwrap();let s=native::NativeSession::seed(m,&a.game,0,&mut NoHooks).unwrap();(m,s)}
fn camera()->depth::Camera{depth::Camera{numerator:[-1.010101010100505e-6,0.,-1.010101010100505,9.09090909090404],denominator:[-9.999999999995e-7,0.,-0.9999999999995,9.999999999995],reverse_depth:false}}
fn parent()->depth::Parent{depth::Parent{x_axis:[1.,0.,0.],y_axis:[0.,1.,0.],z_axis:[0.,0.,1.],translation:[0.01,-0.07,0.]}}
struct Polled(usize);impl ReelEffects for Polled{fn poll(&mut self){self.0+=1}}
fn draw(a:&App,now:u32,data:&[u8],s:&native::NativeSession,m:&Retained<768,17>,out:&mut[u16;PIXELS],poll:&mut Polled){let seed=m.identity().first_handle().unwrap();let mut draws=[depth::Draw::scratch(seed);35];let mut scope=[seed;768];let mut frame=render_bridge::Frame{session:s,model:m,data,sprites:None,inner:poll,camera:camera(),parent:parent(),draws:&mut draws,scope:&mut scope};Canvas{pixels:out,data,sprites:None}.draw_with_effects(a,now,&mut frame);}
#[test]fn native_canvas_hook_draws_each_buffer_without_updating_owner_and_fault_selects_full_legacy(){
 let data=std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/wanted-assets.bin")).unwrap();let mut a=App::fresh_boot(1,None);assert!(a.open_credits(0));fund(&mut a);let mut arena=Box::<Retained<768,17>>::new_uninit();let(m,mut s)=setup(&mut arena,&a);let mut x:Box<[u16;PIXELS]>=vec![0;PIXELS].into_boxed_slice().try_into().unwrap();let mut y=x.clone();let mut legacy=x.clone();let mut poll=Polled(0);
 Canvas{pixels:&mut legacy,data:&data[..],sprites:None}.draw(&a,0);draw(&a,0,&data,&s,m,&mut x,&mut poll);assert_eq!(&x[..],&legacy[..],"settled initial canvas parity");
 a.large_button(false,100);s.observe(m,&a.game,&mut NoHooks).unwrap();let mut mixed=false;for n in 1..=60{let now=100+n*33;a.tick(now);s.update(m,&a.game,now,n as u64,&mut NoHooks).unwrap();if a.game.stopped>0&&a.game.stopped<5{mixed=true;}let old=m.freeze_visible();let h=old.cells[0].unwrap();let state=m.state(h).unwrap();draw(&a,now,&data,&s,m,&mut x,&mut poll);draw(&a,now,&data,&s,m,&mut y,&mut poll);assert_eq!(x,y,"two exchange buffers{n}");assert_eq!(old,m.freeze_visible());let after=m.state(h).unwrap();assert_eq!(state.pose,after.pose);assert_eq!(state.references,after.references);
  // Original green title is an existing composition acceptance condition.
  Canvas{pixels:&mut legacy,data:&data[..],sprites:None}.draw(&a,now);let mut green=0;for py in 85..107{for px in 161..312{let v=legacy[py*466+px];let r=(v>>11)&31;let g=(v>>5)&63;let b=v&31;if g>r*2&&g>b*2&&g>20{assert_eq!(x[py*466+px],v,"green title at {px},{py} frame{n}");green+=1;}}}assert!(green>100);
 }
 assert!(mixed,"mixed moving/stopped columns exercised");assert!(poll.0>35);let token=s.producer.spin_token();a.large_button(false,2100);assert_eq!(s.observe(m,&a.game,&mut NoHooks),Err(Error::Unsupported));assert_eq!(token,s.producer.spin_token());a.tick(2133);assert!(s.update(m,&a.game,2133,61,&mut NoHooks).is_err());assert!(!s.usable());draw(&a,2133,&data,&s,m,&mut x,&mut poll);Canvas{pixels:&mut legacy,data:&data[..],sprites:None}.draw_with_effects(&a,2133,&mut NoReelEffects);assert_eq!(&x[..],&legacy[..],"entire fallback frame, never blank/partial");
}
// Handle is intentionally typed, not a rank/cell integer usable as an ID.
const _:usize=core::mem::size_of::<Handle>();

#[test]fn synchronous_callback_fault_after_partial_creation_falls_back_before_any_retained_pixel(){
 let data=std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/wanted-assets.bin")).unwrap();let mut a=App::fresh_boot(1,None);assert!(a.open_credits(0));fund(&mut a);let mut arena=Box::<Retained<768,17>>::new_uninit();let(m,mut session)=setup(&mut arena,&a);
 struct Fail(usize);impl<const N:usize,const K:usize>Hooks<N,K>for Fail{fn at(&mut self,e:Boundary,_:&mut Retained<N,K>)->Result<(),Error>{if matches!(e,Boundary::Created(_)){self.0+=1;if self.0==2{return Err(Error::Callback)}}Ok(())}}
 a.large_button(false,100);assert_eq!(session.observe(m,&a.game,&mut Fail(0)),Err(Error::Callback));assert!(!session.usable());assert!(session.producer.faulted());let mut x:Box<[u16;PIXELS]>=vec![0;PIXELS].into_boxed_slice().try_into().unwrap();let mut y=x.clone();draw(&a,100,&data,&session,m,&mut x,&mut Polled(0));Canvas{pixels:&mut y,data:&data[..],sprites:None}.draw(&a,100);assert_eq!(x,y);
}

#[test]fn award_between_effect_ticks_uses_full_legacy_until_next_actual_traversal(){
 let data=std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/wanted-assets.bin")).unwrap();let mut a=App::fresh_boot(1,None);assert!(a.open_credits(0));fund(&mut a);let mut arena=Box::<Retained<768,17>>::new_uninit();let(m,mut session)=setup(&mut arena,&a);a.large_button(false,100);session.observe(m,&a.game,&mut NoHooks).unwrap();let end=100+a.game.spin_duration_ms();let mut token=0;
 for now in (100..end).step_by(25){a.tick(now);token+=1;session.update(m,&a.game,now,token,&mut NoHooks).unwrap();}
 a.tick(end);assert_eq!(a.game.phase,wanted_round::game::Phase::Award);session.observe(m,&a.game,&mut NoHooks).unwrap();assert!(session.usable());assert!(!session.draw_coherent(&a.game));assert_eq!(m.grid().height(),7);
 let mut x:Box<[u16;PIXELS]>=vec![0;PIXELS].into_boxed_slice().try_into().unwrap();let mut y=x.clone();draw(&a,end,&data,&session,m,&mut x,&mut Polled(0));Canvas{pixels:&mut y,data:&data[..],sprites:None}.draw(&a,end);assert_eq!(x,y,"complete transition fallback");assert_eq!(m.grid().height(),7,"render did not crop/advance");
 token+=1;session.update(m,&a.game,end,token,&mut NoHooks).unwrap();assert!(session.draw_coherent(&a.game));assert_eq!(m.grid().height(),5);
}

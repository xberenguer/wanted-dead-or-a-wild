use wanted_round::reel_producer::*;
use retained::{Provenance,Registration,Retained,Fresh};
fn regs()->[Registration;17]{core::array::from_fn(|kind|Registration{kind:kind as u8,preallocate:5})}
fn grid()->Grid{core::array::from_fn(|r|core::array::from_fn(|c|1+((r*5+c)%10)as u8))}
fn sample(t:f64,finished:bool)->[Sample;5]{[Sample{symbols:t,started:true,finished,movement:retained::depth::Movement::Spin};5]}
#[derive(Default)]struct Log{events:Vec<Boundary>}
impl<const N:usize,const K:usize> Hooks<N,K> for Log{fn at(&mut self,e:Boundary,_:&mut Retained<N,K>)->Result<(),Error>{self.events.push(e);Ok(())}}
#[test]fn real_column_batches_margins_depth_and_owned_award(){
 let mut arena=Box::<Retained<256,17>>::new_uninit();let m=Retained::initialize(&mut arena,&regs(),Provenance::NativePolicy{sha256:[9;32]}).unwrap();let mut p=Producer::new(Config::wanted_backings()).unwrap();let mut log=Log::default();p.seed(m,grid(),&mut log).unwrap();let old=m.freeze_visible();let target=grid().map(|r|r.map(|v|1+v%10));let policy=NativePolicy{previous:grid(),landed:target,filler_seed:42,targets:[12;5]};
 p.activate(m,old.cells[23].unwrap(),true,&mut log).unwrap();p.activate(m,old.cells[0].unwrap(),true,&mut log).unwrap();let rank=m.state(old.cells[23].unwrap()).unwrap().uid_rank;assert_eq!(rank,Some(0));
 p.begin(m,policy,1,&mut log).unwrap();assert_eq!(m.grid().height(),7);assert_eq!(old,m.freeze_visible());
 let untouched=m.grid().at(4,0).unwrap();assert!(!m.state(untouched).unwrap().pose.visible);assert_eq!(m.state(untouched).unwrap().pose.z,0.);
 let mut s=sample(-0.2,false);for e in &mut s[1..]{e.started=false;}p.advance(m,s,1./30.,&mut log).unwrap();assert!(m.state(m.grid().at(0,0).unwrap()).unwrap().pose.visible);assert!(!m.state(untouched).unwrap().pose.visible);
 log.events.clear();p.advance(m,sample(1.2,false),1./30.,&mut log).unwrap();
 for c in 0..5{let first=m.grid().at(c,0).unwrap();assert_eq!(m.state(first).unwrap().pose.z,0.);}
 // One column's retired batch is fully reset before its first checkout.
 let mut reset=0;for e in &log.events{match e{Boundary::ResetFinished(_)=>reset+=1,Boundary::Created(_)=>{assert!(reset>0);},Boundary::ColumnSpliced(_)=>reset=0,_=>{}}}
 for step in 4..=24{p.advance(m,sample(step as f64/2.,step==24),1./30.,&mut log).unwrap_or_else(|e|panic!("step {step}: {e:?}"));}
 p.complete_view(m,&mut log).unwrap();assert_eq!(m.grid().height(),5);assert_eq!(p.completed_token(),Some(1));let award=p.freeze_award(m,1).unwrap();assert_ne!(award,old);
 for i in 0..25{assert_eq!(m.state(award.cells[i].unwrap()).unwrap().kind,target[i/5][i%5]);}
 let new=NativePolicy{previous:target,landed:grid(),filler_seed:7,targets:[12;5]};p.begin(m,new,2,&mut log).unwrap();assert_eq!(award,m.freeze_visible());assert_eq!(m.state(old.cells[23].unwrap()).unwrap().uid_rank,rank);
 // Frozen membership remains the same handles even when next view recycles.
 p.advance(m,sample(1.4,false),0.033,&mut log).unwrap();assert_ne!(m.freeze_visible(),award);assert_eq!(p.freeze_award(m,1),Err(Error::State));
}
#[test]fn exact_old_target_callbacks_survive_reuse_and_parentless_reset(){
 let mut arena=Box::<Retained<256,17>>::new_uninit();let m=Retained::initialize(&mut arena,&regs(),Provenance::NativePolicy{sha256:[1;32]}).unwrap();let mut p=Producer::new(Config::wanted_backings()).unwrap();p.seed(m,grid(),&mut NoHooks).unwrap();let h=m.freeze_visible().cells[0].unwrap();let kind=m.state(h).unwrap().kind;
 p.activate(m,h,false,&mut NoHooks).unwrap();let rank=m.state(h).unwrap().uid_rank;
 m.begin_remove(h).unwrap();assert!(m.finish_remove(h).unwrap());m.parent_write(h,false).unwrap();let reused=m.checkout(kind,Fresh{x:0.,y:0.,z:0.,resting_z:0.,visible:true,layer:0,flags:0,stenciled:Some(false)}).unwrap();assert_eq!(reused,h);m.parent_write(h,true).unwrap();p.activate(m,h,false,&mut NoHooks).unwrap();p.deactivate(m,h,true).unwrap();assert_eq!(m.state(h).unwrap().references,None);assert_eq!(m.state(h).unwrap().uid_rank,rank);
 struct Reentrant;impl<const N:usize,const K:usize>Hooks<N,K>for Reentrant{fn at(&mut self,e:Boundary,m:&mut Retained<N,K>)->Result<(),Error>{if let Boundary::Eager(h)=e{m.begin_remove(h)?;assert!(!m.finish_remove(h)?);}Ok(())}}
 p.activate(m,h,true,&mut Reentrant).unwrap();assert!(m.state(h).unwrap().pose.attached);assert!(!m.state(h).unwrap().in_pool);assert_eq!(m.state(h).unwrap().references,Some(1));
}
#[test]fn gap_refusal_and_no_per_draw_identity_or_fake_completion(){
 let mut arena=Box::<Retained<256,17>>::new_uninit();let m=Retained::initialize(&mut arena,&regs(),Provenance::NativePolicy{sha256:[1;32]}).unwrap();let mut p=Producer::new(Config::wanted_backings()).unwrap();p.seed(m,grid(),&mut NoHooks).unwrap();p.begin(m,NativePolicy{previous:grid(),landed:grid(),filler_seed:1,targets:[12;5]},1,&mut NoHooks).unwrap();let before=m.freeze_visible();assert_eq!(p.advance(m,sample(4.0,false),0.5,&mut NoHooks),Err(Error::Gap));assert!(p.faulted());assert_eq!(m.freeze_visible(),before);assert_eq!(m.identity().active_count(),0);
}

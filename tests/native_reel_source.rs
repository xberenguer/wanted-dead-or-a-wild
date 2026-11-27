use wanted_round::reel_producer::*;
use retained::{Retained,Handle,Registration,Provenance,depth};
struct R{b:&'static[u8],p:usize}
impl R{fn u8(&mut self)->u8{let x=self.b[self.p];self.p+=1;x}fn u16(&mut self)->u16{let x=u16::from_le_bytes(self.b[self.p..self.p+2].try_into().unwrap());self.p+=2;x}fn u32(&mut self)->u32{let x=u32::from_le_bytes(self.b[self.p..self.p+4].try_into().unwrap());self.p+=4;x}fn f(&mut self)->f64{let x=f64::from_le_bytes(self.b[self.p..self.p+8].try_into().unwrap());self.p+=8;x}fn text(&mut self)->String{let n=self.u16()as usize;let x=std::str::from_utf8(&self.b[self.p..self.p+n]).unwrap().to_owned();self.p+=n;x}}
fn camera()->depth::Camera{depth::Camera{numerator:NUM,denominator:DEN,reverse_depth:false}}
fn check(m:&Retained<256,17>,r:&mut R){
 let name=r.text();assert_eq!(m.grid().height(),r.u8(),"{name} height");for h in m.grid().cells(){assert_eq!(h.map(Handle::key).unwrap_or(0),r.u16(),"{name} grid");}
 let n=r.u16();for _ in 0..n{let key=r.u16();let s=m.state(m.object(key).unwrap_or_else(||panic!("{name} unknown {key}"))).unwrap();assert_eq!(s.kind,r.u8(),"{name}kind{key}");let rank=r.u32();assert_eq!(s.uid_rank,if rank==u32::MAX{None}else{Some(rank)},"{name}rank{key}");let refs=r.u32();assert_eq!(s.references,if refs==u32::MAX{None}else{Some(refs as i32)},"{name}refs{key}");assert_eq!(s.in_pool,r.u8()!=0,"{name}pool{key}");
  for(field,a)in [("x",s.pose.x),("y",s.pose.y),("z",s.pose.z),("rest",s.pose.resting_z)]{let b=r.f();if field=="z"||field=="rest"{assert_eq!(a.to_bits(),b.to_bits(),"{name} exact {field}{key}");}assert!((a-b).abs()<1e-12,"{name} {field}{key}: {a} vs {b}");}
  assert_eq!(s.pose.visible,r.u8()!=0,"{name}visible{key}");assert_eq!(s.pose.attached,r.u8()!=0,"{name}parent{key}");assert_eq!(s.flags,r.u32(),"{name}flags{key}");let st=r.u8();assert_eq!(s.stenciled,match st{0=>None,1=>Some(false),2=>Some(true),_=>panic!()},"{name}stencil{key}");
 }
 let seed=m.identity().first_handle().unwrap();let mut scope=[seed;256];for kind in 0..17{let n=m.identity().pool_stack(kind,&mut scope).unwrap();assert_eq!(n,r.u16()as usize,"{name} poollen{kind}");for h in &scope[..n]{assert_eq!(h.key(),r.u16(),"{name} poolLIFO{kind}");}}
 let mut scratch=[seed;60];let n=m.update_order(&mut scope,&mut scratch).unwrap();assert_eq!(n,r.u16()as usize,"{name} updateslen");for h in &scope[..n]{assert_eq!(h.key(),r.u16(),"{name} updateorder");}
 let mut draws=[depth::Draw::scratch(seed);256];let parent=depth::Parent{x_axis:[1.,0.,0.],y_axis:[0.,1.,0.],z_axis:[0.,0.,1.],translation:[0.01,-0.07,0.]};let n=m.draw_order(camera(),parent,&mut draws,&mut scope).unwrap();assert_eq!(n,r.u16()as usize,"{name}drawlen");for d in &draws[..n]{assert_eq!(d.object.key(),r.u16(),"{name}draworder");}
}
#[test]fn seventeen_original_update_end_reel_pool_and_pass_sort_snapshots(){
 let mut r=R{b:include_bytes!("fixtures/native-reel/trace.bin"),p:8};assert_eq!(&r.b[..8],b"NREEL01\0");assert_eq!(r.u16(),17);
 let regs=core::array::from_fn::<_,17,_>(|kind|Registration{kind:kind as u8,preallocate:5});let mut arena=Box::<Retained<256,17>>::new_uninit();let m=Retained::initialize(&mut arena,&regs,Provenance::NativePolicy{sha256:[42;32]}).unwrap();let mut p=Producer::new(Config::wanted_backings()).unwrap();let prev=core::array::from_fn(|row|core::array::from_fn(|c|1+((row*5+c)%10)as u8));let landed=prev.map(|r|r.map(|v|1+v%10));let mut h=NoHooks;p.seed(m,prev,&mut h).unwrap();check(m,&mut r);let old=m.freeze_visible();p.activate(m,old.cells[23].unwrap(),true,&mut h).unwrap();p.activate(m,old.cells[0].unwrap(),true,&mut h).unwrap();check(m,&mut r);p.begin(m,NativePolicy{previous:prev,landed,filler_seed:42,targets:[12;5]},1,&mut h).unwrap();check(m,&mut r);
 let steps=[(-0.2,1u8),(1.2,1),(1.2,30),(3.6,31),(3.6,31),(3.4,31),(4.1,31),(6.9,31),(9.7,31),(12.,31)];let mut travel=[0.;5];for(t,mask)in steps{let s=core::array::from_fn(|c|{let started=mask&(1<<c)!=0;if started{travel[c]=t;}Sample{symbols:travel[c],started,finished:false,movement:depth::Movement::Spin}});p.advance(m,s,1.,&mut h).unwrap();check(m,&mut r);}
 let stopped=[Sample{symbols:12.,started:true,finished:true,movement:depth::Movement::EndReel};5];p.advance(m,stopped,0.,&mut h).unwrap();check(m,&mut r);for _ in 0..2{p.advance(m,stopped,0.,&mut h).unwrap();check(m,&mut r);}p.complete_view(m,&mut h).unwrap();check(m,&mut r);assert_eq!(r.p,r.b.len());
}

const NUM:[f64;4]=[-1.010101010100505e-06, 0.0, -1.010101010100505, 9.09090909090404];
const DEN:[f64;4]=[-9.999999999995e-07, 0.0, -0.9999999999995, 9.999999999995];

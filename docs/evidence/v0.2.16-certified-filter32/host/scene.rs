#[allow(dead_code)]
#[path="kernel/mod.rs"]mod probe;
fn main(){
 let mut frame:Box<[u32;probe::PIXELS]>=vec![0x12345678;probe::PIXELS].into_boxed_slice().try_into().unwrap();let mut hash=None;
 for mode in 0..4{
  let start=std::time::Instant::now();let mut polls=0;
  macro_rules! measure{($m:literal)=>{probe::measure::<$m>(&mut frame,||start.elapsed().as_micros()as u64,||polls+=1)};}
  let r=match mode{0=>measure!(0),1=>measure!(1),2=>measure!(2),3=>measure!(3),_=>unreachable!()};
  assert_eq!((r.errors,r.compared,r.mismatches),(0,217156,0));assert_eq!((r.counts.fragments,r.counts.shaded,r.counts.taps,r.counts.rows,r.polls),(138140,50733,202932,466,1030));assert_eq!(polls,r.polls+467);assert_eq!(r.counts.routes.iter().sum::<u32>(),50733);assert!(frame[probe::PIXELS/2..].iter().all(|&v|v==0x12345678));
  if let Some(hash)=hash{assert_eq!(hash,r.hash);}hash=Some(r.hash);
  println!("{{\"mode\":{mode},\"passed\":true,\"compared\":{},\"mismatches\":{},\"fragments\":{},\"shaded\":{},\"logical_taps\":{},\"rows\":{},\"polls\":{},\"route_float\":{},\"route_transparent\":{},\"route_opaque\":{},\"sha256\":\"{}\"}}",r.compared,r.mismatches,r.counts.fragments,r.counts.shaded,r.counts.taps,r.counts.rows,r.polls,r.counts.routes[0],r.counts.routes[1],r.counts.routes[2],core::str::from_utf8(&probe::hex_hash(r.hash)).unwrap());
 }
 let v=probe::validate(&mut frame,||{});assert_eq!((v.errors,v.compared,v.mismatches),(0,868624,0));println!("{{\"rgba8_check\":true,\"compared\":{},\"mismatches\":{},\"errors\":{}}}",v.compared,v.mismatches,v.errors);
 let v=probe::selftest::run(||{});assert_eq!((v.checked,v.mismatches,v.environment_errors),(30455,0,0));println!("{{\"selftest\":true,\"checked\":{},\"mismatches\":{},\"routes\":{:?}}}",v.checked,v.mismatches,v.routes);
}

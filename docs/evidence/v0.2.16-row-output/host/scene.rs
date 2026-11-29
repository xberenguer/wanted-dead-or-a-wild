#[allow(dead_code)]
#[path="kernel/mod.rs"]mod probe;
fn main(){
 let mut frame:Box<[u32;probe::PIXELS]>=vec![0x12345678;probe::PIXELS].into_boxed_slice().try_into().unwrap();let mut hash=None;
 for mode in 0..2{
  let start=std::time::Instant::now();let mut polls=0;let r=if mode==0{probe::measure::<false>(&mut frame,||start.elapsed().as_micros()as u64,||polls+=1)}else{frame[probe::PIXELS/2..].fill(0x12345678);probe::measure::<true>(&mut frame,||start.elapsed().as_micros()as u64,||polls+=1)};
  assert_eq!((r.errors,r.compared,r.mismatches),(0,217156,0));assert_eq!((r.counts.fragments,r.counts.shaded,r.counts.taps,r.counts.rows),(138140,50733,202932,466));assert_eq!(r.polls,if mode==0{1137}else{1030});assert_eq!(polls,r.polls+467);
  if mode==1{assert_eq!(hash,Some(r.hash));assert!(frame[probe::PIXELS/2..].iter().all(|&v|v==0x12345678));}hash=Some(r.hash);
  println!("{{\"mode\":{mode},\"passed\":true,\"compared\":{},\"mismatches\":{},\"fragments\":{},\"shaded\":{},\"logical_taps\":{},\"rows\":{},\"polls\":{},\"sha256\":\"{}\"}}",r.compared,r.mismatches,r.counts.fragments,r.counts.shaded,r.counts.taps,r.counts.rows,r.polls,core::str::from_utf8(&probe::hex_hash(r.hash)).unwrap());
 }
 let v=probe::validate(&mut frame,||{});assert_eq!((v.errors,v.compared,v.mismatches),(0,434312,0));println!("{{\"rgba8_check\":true,\"compared\":{},\"mismatches\":{},\"errors\":{}}}",v.compared,v.mismatches,v.errors);
}

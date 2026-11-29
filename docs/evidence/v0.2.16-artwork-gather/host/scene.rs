#[allow(dead_code)]
#[path="kernel/mod.rs"]mod probe;
#[path="kernel/oracle.rs"]mod oracle;
use sha2::{Digest,Sha256};
const PAID:&[u8]=include_bytes!("kernel/paid.rle");
fn run<const MODE:u8>(frame:&mut[u32;probe::PIXELS]){
 let mut polls=0;let c=probe::draw::<MODE,false>(frame,||polls+=1).unwrap();assert_eq!(polls,c.polls);assert_eq!((c.fragments,c.shaded,c.triangles,c.polls,c.logical_taps),(138140,50733,50,671,202932));let mut expected=oracle::Oracle::<1>::new(PAID,0).unwrap();let mut sha=Sha256::new();let(mut differences,mut nonzero)=(0,0);
 for &p in frame.iter(){let gpu=expected.next().unwrap()[0];differences+=u32::from(p!=gpu);nonzero+=u32::from(p>>24!=0);sha.update(p.to_le_bytes());}assert!(expected.finished());let hash:[u8;32]=sha.finalize().into();assert_eq!(hash,probe::expected_hash());assert_eq!(differences,0);assert_eq!(nonzero,42738);
 println!("{{\"mode\":{MODE},\"passed\":true,\"mismatches\":{differences},\"nonzero\":{nonzero},\"fragments\":{},\"shaded\":{},\"triangles\":{},\"polls\":{},\"logical_taps\":{},\"sha256\":\"{}\"}}",c.fragments,c.shaded,c.triangles,c.polls,c.logical_taps,core::str::from_utf8(&probe::hex_hash(hash)).unwrap());
}
fn main(){
 let mut frame:Box<[u32;probe::PIXELS]>=vec![0;probe::PIXELS].into_boxed_slice().try_into().unwrap();run::<0>(&mut frame);run::<1>(&mut frame);run::<2>(&mut frame);
 let r=probe::float_check::run(||{});assert_eq!((r.words,r.mismatches,r.grouped_mismatches,r.shaded,r.errors),(21715600,0,0,50733,0));println!("{{\"float_check\":true,\"words\":{},\"mismatches\":{},\"grouped_mismatches\":{},\"shaded\":{},\"errors\":{}}}",r.words,r.mismatches,r.grouped_mismatches,r.shaded,r.errors);
 let mut decoded=oracle::Oracle::<1>::new(PAID,0).unwrap();let mut sha=Sha256::new();for _ in 0..probe::PIXELS{sha.update(decoded.next().unwrap()[0].to_le_bytes());}assert_eq!(<[u8;32]>::from(sha.finalize()),probe::expected_hash());assert!(decoded.finished());
 assert!(oracle::Oracle::<1>::new(&PAID[..PAID.len()-1],0).is_err());assert!(oracle::Oracle::<1>::new(PAID,1).is_err());let mut invalid=PAID.to_vec();invalid[32..40].fill(0);let mut decoder=oracle::Oracle::<1>::new(&invalid,0).unwrap();assert!(decoder.next().is_err());
}

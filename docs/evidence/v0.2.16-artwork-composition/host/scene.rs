#[allow(dead_code)]
#[path="kernel/mod.rs"]mod probe;
use sha2::{Digest,Sha256};
fn run<const MODE:u8>(frame:&mut[u32;probe::PIXELS]) {
 let gpu=include_bytes!("kernel/golden.rgba");let mut polls=0;let c=probe::draw::<MODE,false>(frame,||polls+=1).unwrap();assert_eq!(polls,c.polls);assert_eq!((c.fragments,c.shaded,c.triangles,c.polls,c.fetches),(138140,50733,50,671,202932));
 let mut digest=Sha256::new();let mut mismatches=0;let mut nonzero=0;for(i,p)in frame.iter().enumerate(){let bytes=p.to_le_bytes();digest.update(bytes);mismatches+=usize::from(bytes!=gpu[i*4..i*4+4]);nonzero+=usize::from(bytes[3]!=0);}let hash:[u8;32]=digest.finalize().into();assert_eq!(hash,probe::expected_hash());assert_eq!(mismatches,0);assert_eq!(nonzero,42738);
 println!("{{\"mode\":{MODE},\"passed\":true,\"mismatches\":{mismatches},\"nonzero\":{nonzero},\"fragments\":{},\"shaded\":{},\"triangles\":{},\"polls\":{},\"fetches\":{},\"sha256\":\"{}\"}}",c.fragments,c.shaded,c.triangles,c.polls,c.fetches,core::str::from_utf8(&probe::hex_hash(hash)).unwrap());
}
fn main(){assert_eq!(probe::quantizer_checks(),(65800,0));let mut frame:Box<[u32;probe::PIXELS]>=vec![0;probe::PIXELS].into_boxed_slice().try_into().unwrap();run::<0>(&mut frame);run::<1>(&mut frame);run::<2>(&mut frame);}

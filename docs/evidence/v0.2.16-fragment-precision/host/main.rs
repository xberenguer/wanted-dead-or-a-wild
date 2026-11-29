#[path="../kernel.rs"]
mod raster_probe;
use sha2::{Digest,Sha256};
const GPU:&[u8]=include_bytes!("../../../..//tests/fixtures/gpu_clipping/original.rle");
const PIXELS:usize=raster_probe::PIXELS;
fn word(at:usize)->u32{u32::from_le_bytes(GPU[at*4..at*4+4].try_into().unwrap())}
fn expected(c:usize)->Vec<u8>{
 assert_eq!(&GPU[..8],b"WTCLIP01");assert_eq!((word(2),word(3)),(359,PIXELS as u32));
 let at=4+c*3;assert_eq!(word(at),c as u32);let mut p=16+359*12+word(at+1)as usize;let end=p+word(at+2)as usize;
 let mut cursor=0;let mut frame=vec![0;PIXELS*4];
 while cursor<PIXELS{
  let skipped=u32::from_le_bytes(GPU[p..p+4].try_into().unwrap())as usize;let n=u32::from_le_bytes(GPU[p+4..p+8].try_into().unwrap())as usize;p+=8;cursor+=skipped;
  frame[cursor*4..(cursor+n)*4].copy_from_slice(&GPU[p..p+n*4]);p+=n*4;cursor+=n;
 }
 assert_eq!(p,end);frame
}
fn main(){
 let mut frame:Box<[u32;PIXELS]>=vec![0u32;PIXELS].into_boxed_slice().try_into().unwrap();
 for pass in 0..2{
  let cases=if pass==0{vec![186,202,210]}else{(0..359).collect()};
  for case in cases{
   let mut polls=0;let c=raster_probe::render(case,pass==0,&mut frame,||polls+=1).unwrap();assert_eq!(polls,c.polls);
   let mut digest=Sha256::new();let gpu=expected(case);let mut mismatch=0;
   for(i,w)in frame.iter().enumerate(){let bytes=w.to_le_bytes();digest.update(bytes);if bytes!=gpu[i*4..i*4+4]{mismatch+=1;}}
   assert_eq!(mismatch,usize::from(pass==0),"case {case} pass {pass}");
   let hash:[u8;32]=digest.finalize().into();assert_eq!(hash,raster_probe::expected_hash(case,pass==0));
   println!("{{\"pass\":{pass},\"case\":{case},\"fragments\":{},\"shaded\":{},\"polls\":{},\"mismatches\":{mismatch},\"sha256\":\"{}\",\"passed\":true}}",c.fragments,c.shaded,c.polls,core::str::from_utf8(&raster_probe::hex_hash(hash)).unwrap());
  }
 }
}

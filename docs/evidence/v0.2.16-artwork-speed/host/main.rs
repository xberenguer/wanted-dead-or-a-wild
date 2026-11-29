#[allow(dead_code)]
#[path="kernel/mod.rs"]mod probe;
#[path="kernel/paged.rs"]mod paged;
#[path="kernel/blend.rs"]mod blend;
use sha2::{Digest,Sha256};
use wanted_round::symbol_scene::gpu_profile::sampling;
fn run<const MODE:u8,const PROFILE:bool>(frame:&mut[u32;probe::PIXELS]) {
 let gpu=include_bytes!("kernel/golden.rgba");let mut polls=0;let c=probe::draw::<MODE,PROFILE>(frame,||polls+=1).unwrap();assert_eq!(polls,c.polls);assert_eq!((c.fragments,c.shaded,c.triangles,c.polls,c.fetches),(138140,50733,50,671,202932));
 let mut digest=Sha256::new();let mut mismatches=0;let mut nonzero=0;for(i,p)in frame.iter().enumerate(){let bytes=p.to_le_bytes();digest.update(bytes);mismatches+=usize::from(bytes!=gpu[i*4..i*4+4]);nonzero+=usize::from(bytes[3]!=0);}let hash:[u8;32]=digest.finalize().into();assert_eq!(hash,probe::expected_hash());assert_eq!(mismatches,0);assert_eq!(nonzero,42738);
 println!("{{\"mode\":{MODE},\"profile\":{PROFILE},\"passed\":true,\"mismatches\":{mismatches},\"nonzero\":{nonzero},\"fragments\":{},\"shaded\":{},\"triangles\":{},\"polls\":{},\"fetches\":{},\"sha256\":\"{}\"}}",c.fragments,c.shaded,c.triangles,c.polls,c.fetches,core::str::from_utf8(&probe::hex_hash(hash)).unwrap());
}
fn main(){
 assert_eq!(probe::normalization_differences(),0);for (i,bits)in probe::normalize_words().into_iter().enumerate(){assert_eq!(bits,(std::hint::black_box(i as f32)/std::hint::black_box(255.)).to_bits());}
 // Check every destination byte, edge/clamped sources, and 513 alpha levels.
 let values=[-1.,0.,f32::from_bits(1),0.001,0.25,0.5,0.999,1.,2.];let mut blends=0;
 for d in 0..=255u8{for a in 0..=512{for &v in &values{let dest=[d,d.wrapping_mul(17),255-d,d.wrapping_add(91)];let source=[v,0.5,1.-v,a as f32/512.];assert_eq!(blend::source_over(dest,source),sampling::source_over_rgba8(dest,source));blends+=1;}}}
 for invalid in [f32::NAN,f32::INFINITY,f32::NEG_INFINITY]{for channel in 0..4{let mut source=[0.;4];source[channel]=invalid;assert_eq!(blend::source_over([0;4],source),Err(sampling::Error::NonFinite));}}
 let bytes=include_bytes!("kernel/pages.bin");let pages=paged::Paged::new(bytes).unwrap();let sparse=include_bytes!("kernel/texels.bin");let entries=u32::from_le_bytes(sparse[8..12].try_into().unwrap())as usize;
 for i in 0..entries{let at=20+i*8;let key=u32::from_le_bytes(sparse[at..at+4].try_into().unwrap())as usize;assert_eq!(pages.fetch(key%2048,key/2048).unwrap(),&sparse[at+4..at+8]);}
 assert_eq!(pages.fetch(2048,0),Err(paged::Error::Coordinates));let mut missing=0;for y in (0..2048).step_by(16){for x in (0..2048).step_by(16){if let Err(e)=pages.fetch(x,y){assert_eq!(e,paged::Error::Unresident);missing+=1;}}}assert_eq!(missing,16384-1770);
 assert!(matches!(paged::Paged::new(&bytes[..bytes.len()-1]),Err(paged::Error::Length)));let mut wrong=bytes.to_vec();wrong[24..26].copy_from_slice(&1770u16.to_le_bytes());assert!(matches!(paged::Paged::new(&wrong),Err(paged::Error::PageIndex)));
 println!("{{\"preflight\":true,\"normalization_words\":256,\"blend_cases\":{blends},\"source_texels\":{entries},\"unresident_page_errors\":{missing}}}");
 let mut frame:Box<[u32;probe::PIXELS]>=vec![0;probe::PIXELS].into_boxed_slice().try_into().unwrap();run::<0,false>(&mut frame);run::<1,false>(&mut frame);run::<2,false>(&mut frame);run::<3,false>(&mut frame);run::<0,true>(&mut frame);run::<3,true>(&mut frame);
}

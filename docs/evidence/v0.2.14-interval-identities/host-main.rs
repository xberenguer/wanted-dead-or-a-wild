#[path="../trial/firmware/src/region_bench/mod.rs"]mod bench;
fn main(){
 let data=include_bytes!("../sprites.bin");assert_eq!(bench::sprites_fnv(data),3702529763);
 let mut pixels=vec![0;wanted_round::render::PIXELS];let frame=<&mut [u16;wanted_round::render::PIXELS]>::try_from(pixels.as_mut_slice()).unwrap();
 let mut tick=0;let mut polls=0;
 let mut clock=||{tick+=1;tick};let mut pump=||polls+=1;
 let a=bench::measure::<false>(frame,data,&mut clock,&mut pump);
 let b=bench::measure::<true>(frame,data,&mut clock,&mut pump);
 assert_eq!((a.elapsed_us,b.elapsed_us),(1,1));assert_eq!((a.fragments,b.fragments),(138140,138140));
 assert_eq!((a.triangles,b.triangles),(50,50));assert_eq!((a.checksum,b.checksum),(1612992183,1612992183));
 assert_eq!((a.mismatches,b.mismatches,a.errors,b.errors),(0,0,0,0));assert_eq!((b.plans,b.certified,b.fallback),(50,138140,0));assert_eq!((a.plans,a.certified,a.fallback),(50,138140,0));
 assert!(polls>1000);
 println!("{{\"passed\":true,\"scope\":\"Host full-kernel/dataset correctness; simulated clock, not native timing\",\"checksum\":{},\"fragments\":{},\"certified\":{},\"fallback\":{},\"polls\":{polls}}}",b.checksum,b.fragments,b.certified,b.fallback);
}

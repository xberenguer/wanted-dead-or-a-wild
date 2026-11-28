#[path="../kernel.rs"]#[allow(dead_code)]mod bench;
fn main(){
 let data=include_bytes!("../../v0.2.14-native-regions/sprites.bin");let mut pixels=vec![0;wanted_round::render::PIXELS];
 let frame=<&mut[u16;wanted_round::render::PIXELS]>::try_from(pixels.as_mut_slice()).unwrap();
 let direct=bench::measure::<true>(frame,data,||1,||{});
 assert_eq!((direct.errors,direct.mismatches,direct.checksum),(0,0,1612992183));
 assert_eq!((direct.fragments,direct.certified,direct.fallback,direct.plans),(138140,138140,0,50));
 let mut tick=0;let mut polls=0;
 let report=bench::stages(frame,data,||{tick+=1;tick},||polls+=1).unwrap();let r=report.report;
 assert_eq!((r.errors,r.mismatches,r.checksum),(0,0,1612992183));assert_eq!((r.fragments,r.certified,r.fallback,r.plans),(138140,138140,0,50));
 assert_eq!((report.setup_us,report.coverage_us,report.pixels_us),(50,50,50));assert_eq!(r.elapsed_us,301);assert_eq!(report.other_us,151);assert!(report.max_rows<=128);
 println!("{{\"passed\":true,\"scope\":\"Host staged-kernel preparation, simulated clock; not a native measurement\",\"checksum\":{},\"max_rows\":{},\"polls\":{polls}}}",r.checksum,report.max_rows);
}

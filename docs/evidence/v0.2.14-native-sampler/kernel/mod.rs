use core::hint::black_box;
use wanted_round::{asset_view::RenderAssets,assets,game::Mode,render::PIXELS,symbol_animation::Name,symbol_scene::art::{Image,Packed,bounded::Sampler}};
const ITERATIONS:usize=32;
struct Case{uv:[f64;2],word:u16,alpha:u8}
include!("cases.rs");
struct Data;
impl RenderAssets for Data{
 fn range(&self,offset:usize,n:usize)->Option<&[u8]>{(offset==assets::IMAGES[5].offset&&n==8192).then_some(include_bytes!("symbol.bin").as_slice())}
 fn duel_intro(&self,_:&mut[u16;PIXELS],_:&mut dyn FnMut())->bool{false}
 fn buy_icon(&self,_:&mut[u16;PIXELS],_:Mode,_:i32,_:i32,_:&mut dyn FnMut())->bool{false}
}
fn fold(sum:u32,p:Packed)->u32{sum.wrapping_mul(16777619)^((u32::from(p.rgb565)<<8)|u32::from(p.alpha))}
pub struct Verification{pub samples:u32,pub mismatches:u32,pub certified:[u32;2],pub checksums:[u32;2],pub repeated_checksums:[u32;2]}
pub fn verify()->Option<Verification>{let image=Image::static_image(Name(0),&Data).ok()?;let sampler=Sampler::new(&image)?;let mut out=Verification{samples:0,mismatches:0,certified:[0;2],checksums:[0;2],repeated_checksums:[0;2]};for(group,cases)in CASES.iter().enumerate(){for case in cases{let p=Packed{rgb565:case.word,alpha:case.alpha};let a=image.sample_packed(case.uv);let b=sampler.sample_packed(case.uv);out.mismatches+=u32::from(a!=Ok(p)||b!=a);out.samples+=1;out.certified[group]+=u32::from(sampler.classify(case.uv).is_some());out.checksums[group]=fold(out.checksums[group],p);}for _ in 0..ITERATIONS{for case in cases{out.repeated_checksums[group]=fold(out.repeated_checksums[group],Packed{rgb565:case.word,alpha:case.alpha});}}}Some(out)}
pub struct Measurement{pub samples:u32,pub elapsed_us:u64,pub checksum:u32,pub errors:u32}
pub fn measure<const BOUNDED:bool>(group:usize,mut clock:impl FnMut()->u64,mut poll:impl FnMut())->Option<Measurement>{let image=Image::static_image(Name(0),&Data).ok()?;let sampler=Sampler::new(&image)?;let cases=CASES.get(group)?;let mut out=Measurement{samples:0,elapsed_us:0,checksum:0,errors:0};for _ in 0..ITERATIONS{for chunk in cases.chunks(8){poll();let start=clock();for case in chunk{let uv=black_box(case.uv);let p=if BOUNDED{sampler.sample_packed(uv)}else{image.sample_packed(uv)};match p{Ok(p)=>out.checksum=black_box(fold(out.checksum,p)),Err(_)=>out.errors+=1};out.samples+=1;}out.elapsed_us+=clock().saturating_sub(start);poll();}}Some(out)}

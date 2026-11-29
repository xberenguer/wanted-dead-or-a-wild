//! Finite original-shader encoded-atlas probe; no Game or panel ownership.
#[allow(dead_code)]
mod reference;
use wanted_round::symbol_scene::gpu_profile as corrected;
pub const PIXELS:usize=466*466;
const INPUT:&[u8]=include_bytes!("cases.bin");
const CONTROL:&[u8]=include_bytes!("controls.bin");
const EXPECTED:&[u8]=include_bytes!("expected-sha256.bin");
const BASELINE:&[u8]=include_bytes!("baseline-sha256.bin");
fn word(data:&[u8],at:usize)->u32{u32::from_le_bytes(data[at*4..at*4+4].try_into().unwrap())}
pub fn read_fcr()->u32{
 #[cfg(target_arch="xtensa")] { let r;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r }
 #[cfg(not(target_arch="xtensa"))] {0}
}
pub fn read_fsr()->u32{
 #[cfg(target_arch="xtensa")] { let r;unsafe{core::arch::asm!("rur.fsr {r}",r=out(reg)r,options(nostack,nomem));}r }
 #[cfg(not(target_arch="xtensa"))] {0}
}
pub fn restore_fsr(value:u32){
 #[cfg(target_arch="xtensa")] unsafe{core::arch::asm!("wur.fsr {r}","rsync",r=in(reg)value,options(nostack,nomem));}
 #[cfg(not(target_arch="xtensa"))] let _=value;
}
pub fn expected_hash(case:usize,baseline:bool)->[u8;32]{
 let (data,at)=if baseline{(BASELINE,[186,202,210].iter().position(|&c|c==case).unwrap())}else{(EXPECTED,case)};
 data[at*32..at*32+32].try_into().unwrap()
}
pub fn hex_hash(bytes:[u8;32])->[u8;64]{
 let mut hex=[0;64];let digits=b"0123456789abcdef";
 for (i,b) in bytes.into_iter().enumerate(){hex[i*2]=digits[(b>>4)as usize];hex[i*2+1]=digits[(b&15)as usize];}hex
}
#[derive(Default,Debug)]
pub struct Counts{pub fragments:u32,pub shaded:u32,pub polls:u32}
macro_rules! render_case {
 ($module:ident,$case:ident,$frame:ident,$poll:ident)=>{{
  use $module::{Program,Vertex,clipping::Primitive};
  let mut count=Counts::default();
  for chunk in $frame.chunks_mut(2048){chunk.fill(0);$poll();count.polls+=1;}
  let (data,at,go,vo,fo)=if $case<345{(INPUT,4+$case*128,4,24,56)}else{(CONTROL,3+($case-345)*88,0,20,52)};
  let p=Program::from_uploads(core::array::from_fn(|i|f32::from_bits(word(data,at+go+i))),core::array::from_fn(|i|f32::from_bits(word(data,at+vo+i))),core::array::from_fn(|i|f32::from_bits(word(data,at+fo+i)))).map_err(|_|())?;
  if p.pixel_color()!=[1.;4]{return Err(());}
  let points=[[-0.5,-0.5,0.],[0.5,-0.5,0.],[-0.5,0.5,0.],[0.5,0.5,0.]];
  let uv=[[0.,1.],[1.,1.],[0.,0.],[1.,0.]];
  let mut vertices=[Vertex{clip:[0.;4],uv:[0.;2]};6];
  for (n,i)in [0,1,2,2,1,3].into_iter().enumerate(){
   let computed=p.vertex(points[i],uv[i]).map_err(|_|())?;
   if $case<345{
    let saved=Vertex{clip:core::array::from_fn(|k|f32::from_bits(word(INPUT,at+92+n*4+k))),uv:core::array::from_fn(|k|f32::from_bits(word(INPUT,at+116+n*2+k)))};
    if computed.clip.map(f32::to_bits)!=saved.clip.map(f32::to_bits)||computed.uv.map(f32::to_bits)!=saved.uv.map(f32::to_bits){return Err(());}
    vertices[n]=saved;
   }else{vertices[n]=computed;}
  }
  let atlas=if $case<345{[word(INPUT,at+2),word(INPUT,at+3)]}else{[2048,2048]};
  let scissor=if $case<345&&word(INPUT,at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};
  for v in vertices.chunks_exact(3){
   let primitive=Primitive::new(v.try_into().unwrap(),[466,466],scissor).map_err(|_|())?;
   let mut callbacks=0;
   let rendered=primitive.draw(|x,y,domain|{
    callbacks+=1;
    if let Some(uv)=p.texture_uv(domain).map_err(|_|())?{
     let [a,b]=core::array::from_fn::<_,2,_>(|i|libm::floorf(uv[i]*atlas[i]as f32).clamp(0.,atlas[i]as f32-1.)as u16);
     $frame[y*466+x]=a as u8 as u32|((b as u8 as u32)<<8)|((((a>>8)<<4|(b>>8))as u32)<<16)|0xff000000;
     count.shaded+=1;
    }
    if(count.fragments+callbacks)%256==0{$poll();count.polls+=1;}
    Ok::<_,()>(())
   }).map_err(|_|())?;
   if rendered!=callbacks as usize{return Err(());}count.fragments+=rendered as u32;
  }
  Ok(count)
 }};
}
pub fn render(case:usize,baseline:bool,frame:&mut[u32;PIXELS],mut poll:impl FnMut())->Result<Counts,()>{
 if case>=359{return Err(());}
 if baseline{render_case!(reference,case,frame,poll)}else{render_case!(corrected,case,frame,poll)}
}
#[cfg(target_arch="xtensa")]
#[derive(Default)]
pub struct Report{pub render_us:u64,pub digest_us:u64,pub fragments:u32,pub shaded:u32,pub polls:u32,pub errors:u32,pub hash:[u8;32]}
#[cfg(target_arch="xtensa")]
pub fn measure(case:usize,baseline:bool,frame:&mut[u32;PIXELS],mut clock:impl FnMut()->u64,mut poll:impl FnMut())->Report{
 use sha2::{Digest,Sha256};
 poll();let start=clock();let drawn=render(case,baseline,frame,&mut poll);let render_us=clock().saturating_sub(start);
 let mut r=match drawn{Ok(c)=>Report{render_us,fragments:c.fragments,shaded:c.shaded,polls:c.polls,..Report::default()},Err(())=>Report{render_us,errors:1,..Report::default()}};
 let start=clock();let mut digest=Sha256::new();
 // ESP32-S3 is little endian; hash actual PSRAM bytes, including transparent pixels.
 for chunk in frame.chunks(2048){let bytes=unsafe{core::slice::from_raw_parts(chunk.as_ptr().cast::<u8>(),chunk.len()*4)};digest.update(bytes);poll();}
 r.hash=digest.finalize().into();r.digest_us=clock().saturating_sub(start);r
}

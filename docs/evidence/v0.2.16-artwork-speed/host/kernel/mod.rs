//! Same-output renderer profiling. Source texels only; no Game/panel ownership.
mod paged;
mod blend;
use wanted_round::symbol_scene::gpu_profile::{Program,clipping::Primitive,sampling};
pub const PIXELS:usize=466*466;
const INPUT:&[u8]=include_bytes!("cases.bin");
const SPARSE:&[u8]=include_bytes!("texels.bin");
const PAGES:&[u8]=include_bytes!("pages.bin");
const EXPECTED:&[u8;PIXELS*4]=include_bytes!("golden.rgba");
const EXPECTED_HASH:[u8;32]=[0x36,0x99,0xed,0xb8,0x49,0xd5,0x33,0x3d,0xd3,0x89,0x68,0xf7,0xd7,0x52,0xc3,0x2c,0x22,0x6f,0x8b,0xcf,0x93,0xc6,0xb9,0x80,0x6d,0x46,0x46,0x62,0x8d,0x86,0x79,0x5c];
fn word(data:&[u8],at:usize)->u32{u32::from_le_bytes(data[at*4..at*4+4].try_into().unwrap())}
pub fn read_fcr()->u32{#[cfg(target_arch="xtensa")]{let r;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r}#[cfg(not(target_arch="xtensa"))]{0}}
pub fn read_fsr()->u32{#[cfg(target_arch="xtensa")]{let r;unsafe{core::arch::asm!("rur.fsr {r}",r=out(reg)r,options(nostack,nomem));}r}#[cfg(not(target_arch="xtensa"))]{0}}
pub fn restore_fsr(value:u32){#[cfg(target_arch="xtensa")]unsafe{core::arch::asm!("wur.fsr {r}","rsync",r=in(reg)value,options(nostack,nomem));}#[cfg(not(target_arch="xtensa"))]let _=value;}
#[inline(always)]pub fn cycles()->u32{#[cfg(target_arch="xtensa")]{let r;unsafe{core::arch::asm!("rsr.ccount {r}",r=out(reg)r,options(nostack,preserves_flags));}r}#[cfg(not(target_arch="xtensa"))]{0}}
#[inline(always)]fn begin<const P:bool>()->u32{if P{cycles()}else{0}}
#[inline(always)]fn elapsed<const P:bool>(start:u32)->u64{if P{cycles().wrapping_sub(start)as u64}else{0}}
pub fn hex_hash(bytes:[u8;32])->[u8;64]{let mut out=[0;64];let digits=b"0123456789abcdef";for(i,b)in bytes.into_iter().enumerate(){out[i*2]=digits[(b>>4)as usize];out[i*2+1]=digits[(b&15)as usize];}out}
pub fn expected_hash()->[u8;32]{EXPECTED_HASH}
fn sparse_fetch(x:usize,y:usize)->Result<[u8;4],()>{if x>=2048||y>=2048{return Err(());}let key=(y*2048+x)as u32;let(mut lo,mut hi)=(0,word(SPARSE,2)as usize);while lo<hi{let mid=(lo+hi)/2;let i=word(SPARSE,5+mid*2);if i==key{return Ok(word(SPARSE,6+mid*2).to_le_bytes());}else if i<key{lo=mid+1;}else{hi=mid;}}Err(())}
#[derive(Default,Debug)]pub struct Stages{pub clear:u64,pub setup:u64,pub draw:u64,pub callback:u64,pub map:u64,pub sample:u64,pub fetch:u64,pub blend:u64,pub poll:u64,pub callback_poll:u64}
#[derive(Default,Debug)]pub struct Counts{pub fragments:u32,pub shaded:u32,pub triangles:u32,pub polls:u32,pub fetches:u32,pub stages:Stages}
#[inline(always)]fn pump<const PROFILE:bool>(poll:&mut impl FnMut(),counts:&mut Counts,callback:bool){let start=begin::<PROFILE>();poll();let n=elapsed::<PROFILE>(start);counts.polls+=1;counts.stages.poll+=n;if callback{counts.stages.callback_poll+=n;}}
#[inline(never)]
pub fn draw<const MODE:u8,const PROFILE:bool>(frame:&mut[u32;PIXELS],mut poll:impl FnMut())->Result<Counts,()>{
 if MODE>3{return Err(());}let pages=paged::Paged::new(PAGES).map_err(|_|())?;let mut c=Counts::default();
 for chunk in frame.chunks_mut(2048){let start=begin::<PROFILE>();chunk.fill(0);c.stages.clear+=elapsed::<PROFILE>(start);pump::<PROFILE>(&mut poll,&mut c,false);}
 for case in 0..25{
  let setup_start=begin::<PROFILE>();let at=4+case*128;let p=Program::from_uploads(core::array::from_fn(|i|f32::from_bits(word(INPUT,at+4+i))),core::array::from_fn(|i|f32::from_bits(word(INPUT,at+24+i))),core::array::from_fn(|i|f32::from_bits(word(INPUT,at+56+i)))).map_err(|_|())?;if p.pixel_color()!=[1.;4]{return Err(());}
  let points=[[-0.5,-0.5,0.],[0.5,-0.5,0.],[-0.5,0.5,0.],[0.5,0.5,0.]];let uv=[[0.,1.],[1.,1.],[0.,0.],[1.,0.]];let v=[0,1,2,2,1,3].map(|i|p.vertex(points[i],uv[i]));let v=[v[0].map_err(|_|())?,v[1].map_err(|_|())?,v[2].map_err(|_|())?,v[3].map_err(|_|())?,v[4].map_err(|_|())?,v[5].map_err(|_|())?];let sc=if word(INPUT,at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};c.stages.setup+=elapsed::<PROFILE>(setup_start);
  for tri in v.chunks_exact(3){let start=begin::<PROFILE>();let t=Primitive::new(tri.try_into().unwrap(),[466,466],sc).map_err(|_|())?;c.stages.setup+=elapsed::<PROFILE>(start);c.triangles+=1;let mut callbacks=0;let draw_start=begin::<PROFILE>();let rendered=t.draw(|x,y,domain|{
   let cb_start=begin::<PROFILE>();callbacks+=1;let start=begin::<PROFILE>();let mapped=p.texture_uv(domain).map_err(|_|())?;c.stages.map+=elapsed::<PROFILE>(start);
   if let Some(uv)=mapped{
    let start=begin::<PROFILE>();let color=sampling::linear_rgba8([2048,2048],uv,|x,y|{let start=begin::<PROFILE>();let result=if MODE&2!=0{pages.fetch(x,y).map_err(|_|())}else{sparse_fetch(x,y)};c.stages.fetch+=elapsed::<PROFILE>(start);c.fetches+=1;result}).map_err(|_|())?;c.stages.sample+=elapsed::<PROFILE>(start);
    let at=y*466+x;let dest=frame[at].to_le_bytes();let start=begin::<PROFILE>();let out=if MODE&1!=0{blend::source_over(dest,color)}else{sampling::source_over_rgba8(dest,color)}.map_err(|_|())?;c.stages.blend+=elapsed::<PROFILE>(start);frame[at]=u32::from_le_bytes(out);c.shaded+=1;
   }
   if(c.fragments+callbacks)%256==0{pump::<PROFILE>(&mut poll,&mut c,true);}c.stages.callback+=elapsed::<PROFILE>(cb_start);Ok::<_,()>(())
  }).map_err(|_|())?;c.stages.draw+=elapsed::<PROFILE>(draw_start);if rendered!=callbacks as usize{return Err(());}c.fragments+=rendered as u32;}
  pump::<PROFILE>(&mut poll,&mut c,false);
 }Ok(c)
}
#[derive(Default)]pub struct Report{pub render_us:u64,pub digest_us:u64,pub render_cycles:u32,pub counts:Counts,pub compared:u32,pub mismatches:u32,pub coverage_mismatches:u32,pub max_channel_delta:u32,pub nonzero:u32,pub errors:u32,pub hash:[u8;32]}
#[cfg(target_arch="xtensa")]
#[inline(never)]
pub fn measure<const MODE:u8,const PROFILE:bool>(frame:&mut[u32;PIXELS],mut clock:impl FnMut()->u64,mut poll:impl FnMut())->Report{
 use sha2::{Digest,Sha256};poll();let start=clock();let cy=cycles();let drawn=draw::<MODE,PROFILE>(frame,&mut poll);let render_cycles=cycles().wrapping_sub(cy);let render_us=clock().saturating_sub(start);let mut r=match drawn{Ok(c)=>Report{render_us,render_cycles,counts:c,..Report::default()},Err(())=>Report{render_us,render_cycles,errors:1,..Report::default()}};
 let start=clock();let mut digest=Sha256::new();for(block,chunk)in frame.chunks(2048).enumerate(){for(i,&actual)in chunk.iter().enumerate(){let at=(block*2048+i)*4;let expected=u32::from_le_bytes(EXPECTED[at..at+4].try_into().unwrap());r.compared+=1;r.nonzero+=u32::from(actual>>24!=0);if actual!=expected{r.mismatches+=1;r.coverage_mismatches+=u32::from((actual>>24!=0)!=(expected>>24!=0));for(a,b)in actual.to_le_bytes().into_iter().zip(expected.to_le_bytes()){r.max_channel_delta=r.max_channel_delta.max(a.abs_diff(b)as u32);}}}let bytes=unsafe{core::slice::from_raw_parts(chunk.as_ptr().cast::<u8>(),chunk.len()*4)};digest.update(bytes);poll();}r.hash=digest.finalize().into();r.digest_us=clock().saturating_sub(start);r
}
pub fn timer_pairs()->(u32,u32,u64){let(mut min,mut max,mut sum)=(u32::MAX,0,0u64);for _ in 0..8192{let a=cycles();let b=cycles();let n=b.wrapping_sub(a);min=min.min(n);max=max.max(n);sum+=n as u64;}(min,max,sum)}
pub fn normalize_words()->[u32;256]{blend::NORMALIZE.map(f32::to_bits)}
pub fn normalization_differences()->u32{let mut errors=0;for i in 0..256{let actual=core::hint::black_box(i as f32)/core::hint::black_box(255.);errors+=u32::from(actual.to_bits()!=blend::NORMALIZE[i].to_bits());}errors}

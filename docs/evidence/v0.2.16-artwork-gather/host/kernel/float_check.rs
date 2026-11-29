//! Untimed per-row original RGBA32F validation. No second full framebuffer.
use super::{INPUT,PAGES,word,paged,oracle::Oracle};
use wanted_round::symbol_scene::gpu_profile::{Program,clipping::Primitive};
const EXPECTED:&[u8]=include_bytes!("preblend.rle");
#[derive(Default)]pub struct Report{pub words:u32,pub mismatches:u32,pub grouped_mismatches:u32,pub shaded:u32,pub errors:u32}
#[inline(never)]pub fn run(mut poll:impl FnMut())->Report{
 let mut r=Report::default();if execute(&mut r,&mut poll).is_err(){r.errors+=1;}r
}
fn execute(r:&mut Report,poll:&mut impl FnMut())->Result<(),()>{
 let pages=paged::Paged::new(PAGES).map_err(|_|())?;let mut grouped=pages.sampler::<false>();let mut cached=pages.sampler::<true>();let mut row=[0u32;466*4];
 for case in 0..25{
  let at=4+case*128;let p=Program::from_uploads(core::array::from_fn(|i|f32::from_bits(word(INPUT,at+4+i))),core::array::from_fn(|i|f32::from_bits(word(INPUT,at+24+i))),core::array::from_fn(|i|f32::from_bits(word(INPUT,at+56+i)))).map_err(|_|())?;
  let points=[[-0.5,-0.5,0.],[0.5,-0.5,0.],[-0.5,0.5,0.],[0.5,0.5,0.]];let uv=[[0.,1.],[1.,1.],[0.,0.],[1.,0.]];let v=[0,1,2,2,1,3].map(|i|p.vertex(points[i],uv[i]));let v=[v[0].map_err(|_|())?,v[1].map_err(|_|())?,v[2].map_err(|_|())?,v[3].map_err(|_|())?,v[4].map_err(|_|())?,v[5].map_err(|_|())?];let sc=if word(INPUT,at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};let mut expected=Oracle::<4>::new(EXPECTED,case)?;
  for y in 0..466{
   row.fill(0);
   if y>=sc[1]as usize&&y<(sc[3]as usize){for tri in v.chunks_exact(3){let t=Primitive::new(tri.try_into().unwrap(),[466,466],[sc[0],y as i32,sc[2],y as i32+1]).map_err(|_|())?;t.draw(|x,py,domain|{if py!=y{return Err(());}if let Some(uv)=p.texture_uv(domain).map_err(|_|())?{let color=cached.sample(uv).map_err(|_|())?.map(f32::to_bits);let alternate=grouped.sample(uv).map_err(|_|())?.map(f32::to_bits);for(a,b)in color.into_iter().zip(alternate){r.grouped_mismatches+=u32::from(a!=b);}row[x*4..x*4+4].copy_from_slice(&color);r.shaded+=1;}Ok::<_,()>(())}).map_err(|_|())?;}}
   for actual in row.chunks_exact(4){let gpu=expected.next()?;for(a,b)in actual.iter().zip(gpu){r.words+=1;r.mismatches+=u32::from(*a!=b);}}
   poll();
  }if !expected.finished(){return Err(());}
 }Ok(())
}

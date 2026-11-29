//! Private row-owned RGBA8 composition followed by final RGB565 conversion.
use wanted_round::symbol_scene::gpu_profile::{Program,clipping::Primitive,sampling::{self,paged::Paged}};
pub const PIXELS:usize=466*466;
const INPUT:&[u8]=include_bytes!("cases.bin");
const PAGES:&[u8]=include_bytes!("pages.bin");
fn word(at:usize)->u32{u32::from_le_bytes(INPUT[at*4..at*4+4].try_into().unwrap())}
struct Tile{program:Program,triangles:[Primitive;2]}
fn scene(poll:&mut impl FnMut())->Result<[Option<Tile>;25],()>{
 let mut scene:[Option<Tile>;25]=[const{None};25];for case in 0..25{
  let at=4+case*128;let program=Program::from_uploads(core::array::from_fn(|i|f32::from_bits(word(at+4+i))),core::array::from_fn(|i|f32::from_bits(word(at+24+i))),core::array::from_fn(|i|f32::from_bits(word(at+56+i)))).map_err(|_|())?;if program.pixel_color()!=[1.;4]{return Err(());}
  let points=[[-0.5,-0.5,0.],[0.5,-0.5,0.],[-0.5,0.5,0.],[0.5,0.5,0.]];let uv=[[0.,1.],[1.,1.],[0.,0.],[1.,0.]];let v=[0,1,2,2,1,3].map(|i|program.vertex(points[i],uv[i]));let v=[v[0].map_err(|_|())?,v[1].map_err(|_|())?,v[2].map_err(|_|())?,v[3].map_err(|_|())?,v[4].map_err(|_|())?,v[5].map_err(|_|())?];let sc=if word(at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};let triangles=[Primitive::new(v[..3].try_into().unwrap(),[466,466],sc).map_err(|_|())?,Primitive::new(v[3..].try_into().unwrap(),[466,466],sc).map_err(|_|())?];scene[case]=Some(Tile{program,triangles});poll();
 }Ok(scene)
}
#[derive(Default,Debug)]pub struct Counts{pub fragments:usize,pub shaded:usize,pub rows:usize,pub taps:usize,pub routes:[u32;3]}
#[inline(always)]pub fn rgb565(p:u32)->u16{(((p&0xf8)<<8)|((p&0xfc00)>>5)|((p&0xf80000)>>19))as u16}
/// The row callback is a validation sink here, and compiles out in a timing build.
#[inline(never)]pub fn rows<const MODE:u8>(target:&mut[u32;PIXELS],mut inspect:impl FnMut(usize,&[u32;466])->Result<(),()>,mut poll:impl FnMut())->Result<Counts,()>{
 let scene=scene(&mut poll)?;let source=Paged::new(PAGES).map_err(|_|())?;let mut row=[0u32;466];let mut counts=Counts::default();
 for y in 0..466{
  row.fill(0);for item in scene.iter().flatten(){for tri in &item.triangles{let rendered=tri.draw_row(y,|x,py,domain|{counts.fragments+=1;if counts.fragments%256==0{poll();}if py!=y{return Err(());}if let Some(uv)=item.program.texture_uv(domain).map_err(|_|())?{let destination=row[x].to_le_bytes();let(out,route)=if MODE==0{let color=sampling::linear_rgba8([2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?;(sampling::source_over_rgba8(destination,color).map_err(|_|())?,super::certified::Route::Float)}else if MODE==1{super::certified::linear_over::<false,false,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?}else if MODE==2{super::certified::linear_over::<true,false,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?}else{super::certified::linear_over::<true,true,_>(destination,[2048,2048],uv,|x,y|source.fetch(x,y)).map_err(|_|())?};counts.routes[route as usize]+=1;row[x]=u32::from_le_bytes(out);counts.shaded+=1;counts.taps+=4;}Ok::<_,()>(())}).map_err(|_|())?;let _=rendered;}}
  inspect(y,&row)?;for pair in 0..233{target[y*233+pair]=u32::from(rgb565(row[pair*2]))|(u32::from(rgb565(row[pair*2+1]))<<16);}counts.rows+=1;poll();
 }Ok(counts)
}


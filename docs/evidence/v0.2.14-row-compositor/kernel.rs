//! Controlled complete CPU draw of the same actual paid symbol snapshot.
//! No game action/clock/randomness, no panel transfer or HUD timing is claimed.
use wanted_round::{asset_view::RenderAssets,assets,game::Mode,render::{self,PIXELS},symbol_animation::{Element,Name,Symbol},symbol_scene::{Surface,INITIAL_PASS,art,paint,raster,sampler,shader,uv},text_presentation::resources::matrix::Affine,tile_animation::Tile};
include!("../v0.2.14-native-regions/cases.rs");
const GOLDEN:&[u8;PIXELS*2]=include_bytes!("../v0.2.14-native-regions/golden.bin");
struct Data<'a>(&'a[u8]);
impl RenderAssets for Data<'_> {
 fn range(&self,offset:usize,n:usize)->Option<&[u8]>{let start=offset.checked_sub(assets::IMAGES[5].offset)?;self.0.get(start..start.checked_add(n)?)}
 fn duel_intro(&self,_:&mut[u16;PIXELS],_:&mut dyn FnMut())->bool{false}
 fn buy_icon(&self,_:&mut[u16;PIXELS],_:Mode,_:i32,_:i32,_:&mut dyn FnMut())->bool{false}
}
#[derive(Debug,Default,Clone,Copy)]
pub struct Report {pub elapsed_us:u64,pub fragments:u32,pub triangles:u32,pub plans:u32,pub certified:u32,pub fallback:u32,pub mismatches:u32,pub checksum:u32,pub errors:u32}
pub fn sprites_fnv(sprites:&[u8])->u32 {sprites.iter().fold(2166136261u32,|sum,b|sum.wrapping_mul(16777619)^u32::from(*b))}
fn draw<const BULK:bool>(pixels:&mut[u16;PIXELS],sprites:&[u8],mut poll:impl FnMut())->Result<Report,()> {
 for chunk in pixels.chunks_mut(2048) {chunk.fill(0x3d1a);poll();}
 let data=Data(sprites);let mut target=raster::Rgb565::new(pixels,[466,466]).map_err(|_|())?;
 let mut report=Report::default();let mut counter=0u32;
 for index in 0..25 {
  let(packet,name,stencil)=case(index).ok_or(())?;
  let image=art::Image::static_image(name,&data).map_err(|_|())?;
  let mapping=uv::resolve(&packet.surface,0,uv::Properties::CONSTRUCTOR,uv::Settings::CONSTRUCTOR).map_err(|_|())?.ok_or(())?;
  let globals=shader::Globals::from_uniforms(&mapping.uniforms);
  let state=raster::State {extent:[466,466],scissor:if stencil {raster::Rect {left:render::REEL_X,top:render::REEL_Y,right:render::REEL_X+render::REEL_WIDTH,bottom:render::REEL_Y+render::REEL_HEIGHT}}else{raster::Rect{left:0,top:0,right:466,bottom:466}},cull:raster::Cull::Back,edge:raster::EdgeRule::TopLeft};
  let stats=if BULK {
   let stats=paint::packet_blend_white_regions(&packet,camera(),paint::Input{mapping:&mapping,image:&image},globals,state,&mut target,&mut poll).map_err(|_|())?;
   report.plans+=stats.region_tests as u32;report.certified+=stats.certified_fragments as u32;report.fallback+=stats.fallback_fragments as u32;stats.raster
  } else {
   let stats=paint::packet_white_regions(&packet,camera(),paint::Input{mapping:&mapping,image:&image},globals,state,|x,y,color| {
    target.blend_packed(x,y,color)?;counter+=1;if counter%256==0 {poll();}Ok::<_,raster::Error>(())
   }).map_err(|_|())?;
   report.plans+=stats.region_tests as u32;report.certified+=stats.certified_fragments as u32;report.fallback+=stats.fallback_fragments as u32;stats.raster
  };
  report.fragments+=stats.fragments as u32;report.triangles+=stats.raster_triangles as u32;poll();
 }
 Ok(report)
}
pub fn measure<const BULK:bool>(pixels:&mut[u16;PIXELS],sprites:&[u8],mut clock:impl FnMut()->u64,mut poll:impl FnMut())->Report {
 poll();let start=clock();let drawn=draw::<BULK>(pixels,sprites,&mut poll);let elapsed=clock().saturating_sub(start);
 let mut report=drawn.unwrap_or(Report{errors:1,..Report::default()});report.elapsed_us=elapsed;report.checksum=2166136261;
 // Every pixel checked, not merely a checksum; verification is outside timing.
 for (chunk_index,chunk) in pixels.chunks(1024).enumerate() {
  for (i,p) in chunk.iter().enumerate() {
   let index=chunk_index*1024+i;let bytes=p.to_le_bytes();
   report.mismatches+=u32::from(bytes!=[GOLDEN[index*2],GOLDEN[index*2+1]]);
   for b in bytes {report.checksum=report.checksum.wrapping_mul(16777619)^u32::from(b);}
  }poll();
 }
 report
}

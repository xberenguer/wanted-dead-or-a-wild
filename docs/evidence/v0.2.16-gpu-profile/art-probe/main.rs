mod fast;
mod art;
use wanted_round::{symbol_scene::{raster,shader::Varyings}, render::{W,PIXELS}};
const DATA:&[u8]=include_bytes!("../cases.bin");
const POINTS:[[f32;3];4]=[[-0.5,-0.5,0.],[0.5,-0.5,0.],[-0.5,0.5,0.],[0.5,0.5,0.]];
const UV:[[f32;2];4]=[[0.,1.],[1.,1.],[0.,0.],[1.,0.]];
const INDEX:[usize;6]=[0,1,2,2,1,3];
fn word(at:usize)->u32{u32::from_le_bytes(DATA[at*4..at*4+4].try_into().unwrap())}
fn dot(a:[f32;4],b:&[f32])->f32{let x=a[0]*b[0];let x=libm::fmaf(a[1],b[1],x);let x=libm::fmaf(a[2],b[2],x);libm::fmaf(a[3],b[3],x)}
fn vertex(vg:&[f32;20],vp:&[f32;32],point:[f32;3],uv:[f32;2])->([f32;4],[f32;2]){
 assert_eq!(vp[19],0.,"rotation not measured yet");let p=[point[0],point[1],point[2],1.];let world=[dot(p,&vp[0..4]),dot(p,&vp[4..8]),dot(p,&vp[8..12]),1.];let mut clip=core::array::from_fn(|i|dot(world,&vg[4+i*4..8+i*4]));clip[1]*=vg[0];clip[2]+=clip[2]-clip[3];
 let mut domain=[uv[0]*vp[20],uv[1]*vp[21]];if vp[18]!=0.{for i in 0..2{domain[i]=domain[i]*vp[16+i]+vp[22+i];}}(clip,domain)
}
fn address(fp:&[f32;36],uv:[f64;2],gpu32:bool)->Option<[f64;2]>{
 if !gpu32 {let mut p=uv;if fp[20]!=0.{for i in 0..2{let interval=f64::from(fp[21+i]);p[i]-=(p[i]/interval).floor()*interval;}}for i in 0..2{p[i]+=f64::from(fp[24+i]);if p[i]<f64::from(fp[28+i])||p[i]>f64::from(fp[30+i]){return None;}p[i]=p[i].clamp(f64::from(fp[32+i]),f64::from(fp[34+i]));}return Some(p);}
 let mut p=[uv[0]as f32,uv[1]as f32];if fp[20]!=0.{for i in 0..2{let interval=fp[21+i];p[i]-=(p[i]/interval).floor()*interval;}}
 for i in 0..2{p[i]+=fp[24+i];if p[i]<fp[28+i]||p[i]>fp[30+i]{return None;}p[i]=p[i].clamp(fp[32+i],fp[34+i]);}Some(p.map(f64::from))
}
fn main(){assert_eq!(&DATA[..8],b"WTGPUP01");let count=word(2)as usize;assert_eq!(word(3),128);let mut clip_errors=0;let mut uv_errors=0;let mut frames:[Vec<u8>;6]=core::array::from_fn(|_|vec![0u8;PIXELS*4]);
 for c in 0..count{let at=4+c*128;let vg:[f32;20]=core::array::from_fn(|i|f32::from_bits(word(at+4+i)));let vp:[f32;32]=core::array::from_fn(|i|f32::from_bits(word(at+24+i)));let fp:[f32;36]=core::array::from_fn(|i|f32::from_bits(word(at+56+i)));let mut vertices=[raster::Vertex{clip:[0.;4],varying:Varyings{quad:[0.;2],calculated:[0.;2],domain:[0.;2],domain2:None}};6];
 for n in 0..6{let i=INDEX[n];let(clip,uv)=vertex(&vg,&vp,POINTS[i],UV[i]);for k in 0..4{if clip[k].to_bits()!=word(at+92+n*4+k){clip_errors+=1;if clip_errors<=3{println!("clip mismatch case{c} v{n} k{k}");}}}for k in 0..2{if uv[k].to_bits()!=word(at+116+n*2+k){uv_errors+=1;}}
 vertices[n]=raster::Vertex{clip:[f64::from(clip[0]),f64::from(clip[1]),(f64::from(clip[2])+f64::from(clip[3]))*0.5,f64::from(clip[3])],varying:Varyings{quad:[0.;2],calculated:[0.;2],domain:uv.map(f64::from),domain2:None}};}
 if c<25{let scissor=if word(at+1)!=0{raster::Rect{left:81,top:111,right:386,bottom:386}}else{raster::Rect{left:0,top:0,right:466,bottom:466}};let state=raster::State{extent:[W,W],scissor,cull:raster::Cull::None,edge:raster::EdgeRule::TopLeft};
 for(mode,pixels)in frames.iter_mut().enumerate(){
 if mode>=4{for tri in vertices.chunks_exact(3){let v=core::array::from_fn(|i|fast::Vertex{clip:[tri[i].clip[0]as f32,tri[i].clip[1]as f32,(tri[i].clip[2]*2.-tri[i].clip[3])as f32,tri[i].clip[3]as f32],uv:tri[i].varying.domain.map(|v|v as f32)});let t=fast::Triangle::new(v,[466,466],[scissor.left,scissor.top,scissor.right,scissor.bottom]).expect("paid triangle inside clip bounds");t.draw(mode==5,|x,y,p|{if let Some(uv)=address(&fp,p.map(f64::from),true){let ax=(uv[0]*word(at+2)as f64).floor().clamp(0.,word(at+2)as f64-1.)as u16;let ay=(uv[1]*word(at+3)as f64).floor().clamp(0.,word(at+3)as f64-1.)as u16;let at=(y*W+x)*4;pixels[at..at+4].copy_from_slice(&[ax as u8,ay as u8,(((ax>>8)<<4)|(ay>>8))as u8,255]);}});}continue;}
 let mut shape=vertices;
 if mode>=2{let snap=if mode==2{256.}else{16.};for v in &mut shape{let w=v.clip[3];let sx=(v.clip[0]/w+1.)*233.;let sy=(1.-v.clip[1]/w)*233.;let sx=(sx*snap).round()/snap;let sy=(sy*snap).round()/snap;v.clip[0]=(sx/233.-1.)*w;v.clip[1]=(1.-sy/233.)*w;}}
 for tri in shape.chunks_exact(3){raster::triangle_spans(tri.try_into().unwrap(),state,|f|{if let Some(uv)=address(&fp,f.varying.domain,mode>=1){let x=(uv[0]*word(at+2)as f64).floor().clamp(0.,word(at+2)as f64-1.)as u16;let y=(uv[1]*word(at+3)as f64).floor().clamp(0.,word(at+3)as f64-1.)as u16;let at=(f.y*W+f.x)*4;pixels[at..at+4].copy_from_slice(&[x as u8,y as u8,(((x>>8)<<4)|(y>>8))as u8,255]);}Ok::<_,()>(())}).unwrap();}}
 }}
 println!("cases={count} clip_word_mismatches={clip_errors} domain_word_mismatches={uv_errors}");assert_eq!(clip_errors+uv_errors,0);
 let reference=include_bytes!("../../gpu.rgba");for(i,p)in frames.iter().enumerate(){let different=p.chunks_exact(4).zip(reference.chunks_exact(4)).filter(|(a,b)|a!=b).count();let mask=p.chunks_exact(4).zip(reference.chunks_exact(4)).filter(|(a,b)|a[3]!=b[3]).count();println!("mode{i}: differing_pixels={different} coverage={mask}");std::fs::write(format!("work/tile-gpu-precision/profile/mode{i}.rgba"),p).unwrap();}
 let atlas=std::fs::read("work/animation-reference/symbols.rgba").unwrap();let gpu=std::fs::read("work/tile-gpu-precision/gpu-art1.rgba").unwrap();
 for quant in [false,true]{let mut coords=vec![0u32;PIXELS*4];let mut pixels=vec![0u8;PIXELS*4];for c in 0..25{let at=4+c*128;let vg:[f32;20]=core::array::from_fn(|i|f32::from_bits(word(at+4+i)));let vp:[f32;32]=core::array::from_fn(|i|f32::from_bits(word(at+24+i)));let fp:[f32;36]=core::array::from_fn(|i|f32::from_bits(word(at+56+i)));let verts:[fast::Vertex;6]=core::array::from_fn(|n|{let i=INDEX[n];let(clip,uv)=vertex(&vg,&vp,POINTS[i],UV[i]);fast::Vertex{clip,uv}});let scissor=if word(at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};for tri in verts.chunks_exact(3){let t=fast::Triangle::new(tri.try_into().unwrap(),[466,466],scissor).unwrap();t.draw(true,|x,y,domain|{if let Some(uv)=address(&fp,domain.map(f64::from),true){let color=art::sample(&atlas,uv.map(|v|v as f32),quant);if !quant&&color[3]>0.{let at=(y*466+x)*4;coords[at..at+4].copy_from_slice(&[domain[0].to_bits(),domain[1].to_bits(),(uv[0]as f32).to_bits(),(uv[1]as f32).to_bits()]);}art::blend(&mut pixels,x,y,color);}});}}
 if !quant{let data:Vec<u8>=coords.into_iter().flat_map(u32::to_le_bytes).collect();std::fs::write("work/tile-gpu-precision/profile/cpu-coordinates.rgba",data).unwrap();}let mismatched=pixels.chunks_exact(4).zip(gpu.chunks_exact(4)).filter(|(a,b)|a!=b).count();let max_delta=pixels.iter().zip(&gpu).map(|(a,b)|a.abs_diff(*b)).max().unwrap();let mask=pixels.chunks_exact(4).zip(gpu.chunks_exact(4)).filter(|(a,b)|(a[3]!=0)!=(b[3]!=0)).count();println!("real_art normalized16={quant} differing_pixels={mismatched} max_channel_delta={max_delta} nonzero_mask_differences={mask}");std::fs::write(format!("work/tile-gpu-precision/profile/art-{quant}.rgba"),pixels).unwrap();}
}

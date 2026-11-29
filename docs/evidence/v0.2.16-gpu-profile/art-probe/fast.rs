//! WORK ONLY: measured 4-bit subpixel reference profile, no live Game adoption.
//! Fully visible triangles only; caller must retain its clipping/stencil/depth path.
#[derive(Clone,Copy,Debug)]
pub struct Vertex {pub clip:[f32;4],pub uv:[f32;2]}
#[derive(Clone,Copy)]
struct Screen{p:[i32;2],clip_y:f32,w:f32,uv:[f32;2]}
#[derive(Clone,Copy)]
struct Edge{a:i32,b:i32,c:i32,inclusive:bool}
impl Edge{
 fn new(a:[i32;2],b:[i32;2])->Self{let dx=b[0]-a[0];let dy=b[1]-a[1];Self{a:-dy,b:dx,c:a[0]*b[1]-a[1]*b[0],inclusive:dy<0||(dy==0&&dx>0)}}
 fn value(self,x:i32,y:i32)->i32{self.a*x+self.b*y+self.c}
 fn inside(self,v:i32)->bool{v>0||(v==0&&self.inclusive)}
}
#[derive(Clone,Copy)]
struct Plane{a:f32,b:f32,c:f32}
impl Plane{fn value(self,x:f32,y:f32)->f32{libm::fmaf(self.a,x,self.b*y+self.c)}}
pub struct Triangle{v:[Screen;3],edges:[Edge;3],area:f32,bounds:[i32;4],origin:[f32;2],rhw:Plane,uv:[Plane;2]}
fn plane(values:[f32;3],m:[[f32;3];3])->Plane{let row=|i|((values[0]*m[0][i])+(values[1]*m[1][i]))+(values[2]*m[2][i]);Plane{a:row(0),b:row(1),c:row(2)}}
impl Triangle{
 pub fn new(vertices:[Vertex;3],extent:[usize;2],scissor:[i32;4])->Option<Self>{
  if extent.into_iter().any(|v|v==0||v>1024){return None;}
  let mut v=[Screen{p:[0;2],clip_y:0.,w:0.,uv:[0.;2]};3];
  for(i,p)in vertices.iter().enumerate(){let[x,y,z,w]=p.clip;if !p.clip.into_iter().chain(p.uv).all(f32::is_finite)||w<=0.||x.abs()>w||y.abs()>w||z.abs()>w{return None;}
   let rhw=1./w;let hx=extent[0]as f32*8.;let hy=extent[1]as f32*8.;let px=libm::fmaf(x*rhw,hx,hx)/16.;let py=libm::fmaf(-y*rhw,hy,hy)/16.;
   v[i]=Screen{p:[libm::rintf(px*16.)as i32,libm::rintf(py*16.)as i32],clip_y:-y,w,uv:p.uv};
  }
  let original=v;let mut area=Edge::new(v[0].p,v[1].p).value(v[2].p[0],v[2].p[1]);if area==0{return None;}if area<0{v.swap(1,2);area=-area;}
  let edges=[Edge::new(v[1].p,v[2].p),Edge::new(v[2].p,v[0].p),Edge::new(v[0].p,v[1].p)];
  let min=|axis|v.iter().map(|v|v.p[axis]).min().unwrap();let max=|axis|v.iter().map(|v|v.p[axis]).max().unwrap();
  let bounds=[((min(0)+7)/16).max(scissor[0]).max(0),((min(1)+7)/16).max(scissor[1]).max(0),((max(0)+8)/16).min(scissor[2]).min(extent[0]as i32),((max(1)+8)/16).min(scissor[3]).min(extent[1]as i32)];
  // Public SwiftShader setup math, under Apache2: SetupRoutine.cpp setupGradient.
  // Match its rotation order: minimumY, then maximumW, retaining original order.
  let mut sorted=original;let miny=sorted.iter().map(|v|v.clip_y).fold(f32::INFINITY,f32::min);let low1=sorted[1].clip_y==miny;let low2=sorted[2].clip_y==miny;if low1{sorted.rotate_left(1);}if low2{sorted.rotate_right(1);}
  let maxw=sorted.iter().map(|v|v.w).fold(f32::NEG_INFINITY,f32::max);let max1=sorted[1].w==maxw;let max2=sorted[2].w==maxw;if max1{sorted.rotate_left(1);}if max2{sorted.rotate_right(1);}
  let[a,b,c]=sorted;let x1=b.w*((b.p[0]-a.p[0])as f32/16.);let y1=b.w*((b.p[1]-a.p[1])as f32/16.);let x2=c.w*((c.p[0]-a.p[0])as f32/16.);let y2=c.w*((c.p[1]-a.p[1])as f32/16.);let inv=1./(x1*y2-x2*y1);let r0=1./a.w;let d=inv*r0;
  let m=[[(y1*c.w-y2*b.w)*d,(x2*b.w-x1*c.w)*d,r0],[y2*inv,-x2*inv,0.],[-y1*inv,x1*inv,0.]];
  let rhw=plane([1.;3],m);let uv=core::array::from_fn(|i|plane([a.uv[i],b.uv[i],c.uv[i]],m));
  if ![rhw,uv[0],uv[1]].into_iter().flat_map(|v|[v.a,v.b,v.c]).all(f32::is_finite){return None;}
  Some(Self{v,edges,area:area as f32,bounds,origin:[a.p[0]as f32/16.,a.p[1]as f32/16.],rhw,uv})
 }
 pub fn draw(&self,planes:bool,mut visit:impl FnMut(usize,usize,[f32;2])){
  for y in self.bounds[1]..self.bounds[3]{let cy=y*16+8;let mut e=self.edges.map(|e|e.value(self.bounds[0]*16+8,cy));
   for x in self.bounds[0]..self.bounds[2]{if(0..3).all(|i|self.edges[i].inside(e[i])){
    let uv=if planes{let fx=x as f32+0.5-self.origin[0];let fy=y as f32+0.5-self.origin[1];let rhw=1./self.rhw.value(fx,fy);self.uv.map(|v|v.value(fx,fy)*rhw)}else{
     let q=core::array::from_fn::<_,3,_>(|i|e[i]as f32/self.area/self.v[i].w);let sum=(q[0]+q[1])+q[2];core::array::from_fn(|k|((self.v[0].uv[k]*q[0]+self.v[1].uv[k]*q[1])+self.v[2].uv[k]*q[2])/sum)
    };visit(x as usize,y as usize,uv);
   }for i in 0..3{e[i]+=self.edges[i].a*16;}}
  }
 }
}

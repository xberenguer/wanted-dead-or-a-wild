#[allow(dead_code)] mod profile;
use profile::{Triangle,Vertex};
const DATA:&[u8]=include_bytes!("../cases.bin");
fn w(at:usize)->u32{u32::from_le_bytes(DATA[at*4..at*4+4].try_into().unwrap())}
fn compare(t:&Triangle,label:usize)->(usize,usize,usize,usize){
 let mut original=Vec::new();let expected=t.draw(|x,y,uv|{original.push((x,y,uv.map(f32::to_bits)));Ok::<_,usize>(())});
 let mut index=0;let actual=t.draw_rows(|x,y,uv|{assert_eq!(original[index],(x,y,uv.map(f32::to_bits)),"case={label} fragment={index}");index+=1;Ok::<_,usize>(())});
 assert_eq!(expected.as_ref().err(),actual.as_ref().err(),"case={label}");assert_eq!(index,original.len());
 if let(Ok(n),Ok(a))=(expected,actual){assert_eq!(n,a.fragments);assert_eq!(n,a.reciprocal_divides+a.reciprocal_reuses);(n,a.rows,a.constant_denominator_rows,a.constant_uv_axes)}else{(original.len(),0,0,0)}
}
fn error_at(t:&Triangle,n:usize){
 let mut a=Vec::new();let mut b=Vec::new();let old=t.draw(|x,y,uv|{a.push((x,y,uv.map(f32::to_bits)));if a.len()==n{Err(n)}else{Ok(())}});
 let new=t.draw_rows(|x,y,uv|{b.push((x,y,uv.map(f32::to_bits)));if b.len()==n{Err(n)}else{Ok(())}});
 assert_eq!(a,b);assert_eq!(old.err(),new.err());
}
fn main(){let mut admitted=0;let mut rejected=0;let mut total=(0,0,0,0);let mut paid=(0,0,0,0);
 for c in 0..345{let at=4+c*128;let v:[Vertex;6]=core::array::from_fn(|n|Vertex{clip:core::array::from_fn(|k|f32::from_bits(w(at+92+n*4+k))),uv:core::array::from_fn(|k|f32::from_bits(w(at+116+n*2+k)))});let sc=if w(at+1)!=0{[81,111,386,386]}else{[0,0,466,466]};let ts:Vec<_>=v.chunks_exact(3).map(|t|Triangle::new(t.try_into().unwrap(),[466,466],sc)).collect();if ts.iter().any(Result::is_err){rejected+=1;continue;}admitted+=1;
 for t in ts{let t=t.unwrap();let n=compare(&t,c);total.0+=n.0;total.1+=n.1;total.2+=n.2;total.3+=n.3;if c<25{paid.0+=n.0;paid.1+=n.1;paid.2+=n.2;paid.3+=n.3;}for at in [1,17,n.0/2,n.0]{if at>0{error_at(&t,at)}}}
 }
 // Fixed replayable geometric stress input; never used for game outcomes.
 let mut seed=0x13a54c7du32;
 let mut rand=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed};
 let mut generated=0;
 for i in 0..4000{
  let extent=[1+(rand()%80)as usize,1+(rand()%80)as usize];
  let sc=if i%3==0{[-5,-5,100,100]}else{let x=(rand()%90)as i32;let y=(rand()%90)as i32;[x,y,x+(rand()%30)as i32,y+(rand()%30)as i32]};
  let vertices=core::array::from_fn(|_|{let ww=0.01+(rand()%10000)as f32/100.;let x=(rand()%20001)as f32/10000.-1.;let y=(rand()%20001)as f32/10000.-1.;Vertex{clip:[x*ww,y*ww,0.,ww],uv:[(rand()as i32)as f32/1e7,(rand()as i32)as f32/1e7]}});
  if let Ok(t)=Triangle::new(vertices,extent,sc){compare(&t,1000+i);generated+=1;}
 }
 // Equal-depth triangles with signed-zero and extreme UV values exercise the
 // constant-row branch and finite-error fallback separately from the capture.
 let mut edge_cases=0;
 for z in [0.,-0.,f32::MIN_POSITIVE,f32::MAX,1e-30,-1e-30]{for invw in [0.01,1.,100.,1e20]{
 let vertices=[Vertex{clip:[-invw,-invw,0.,invw],uv:[z,z]},Vertex{clip:[invw,-invw,0.,invw],uv:[z,-z]},Vertex{clip:[-invw,invw,0.,invw],uv:[-z,z]}];
 if let Ok(t)=Triangle::new(vertices,[31,29],[0,0,31,29]){compare(&t,6000+edge_cases);edge_cases+=1;}
 }}
 let mut maximum_extent=0;
 for vertices in [
  [[-1.,-1.],[1.,-1.],[-1.,1.]],
  [[-1.,1.],[1.,-1.],[1.,1.]],
  [[1.,1.],[1.,-1.],[-1.,1.]],
 ] { for sc in [[i32::MIN,i32::MIN,i32::MAX,i32::MAX],[0,0,1024,1024],[1023,0,1024,1024],[0,1023,1024,1024],[100,100,100,100],[1024,1024,i32::MAX,i32::MAX]] {
  let vs=vertices.map(|p|Vertex{clip:[p[0],p[1],0.,1.],uv:[p[0],p[1]]});
  let t=Triangle::new(vs,[1024,1024],sc).unwrap();compare(&t,7000+maximum_extent);maximum_extent+=1;
 }}
 println!("maximum_extent_cases={maximum_extent}");
 println!(r#"{{"passed":true,"scope":"Exact coordinate, UV words, order and sink-error comparison; host only","captured_admitted":{},"captured_rejected":{},"fragments":{},"rows":{},"constant_denominator_rows":{},"constant_uv_axes":{},"paid_fragments":{},"paid_rows":{},"paid_constant_denominator_rows":{},"paid_constant_uv_axes":{},"generated_admitted":{},"edge_cases":{}}}"#,admitted,rejected,total.0,total.1,total.2,total.3,paid.0,paid.1,paid.2,paid.3,generated,edge_cases);
}

//! WORK-only real atlas filtering diagnostics. Source data is never modified.
pub fn sample(data:&[u8],uv:[f32;2],quantized:bool)->[f32;4]{
 let uv=if quantized{uv.map(|v|((v.clamp(0.,65535./65536.)*65536.)as u32)as f32/65536.)}else{uv};
 let p=uv.map(|v|v*2048.-0.5);let base=p.map(|v|v.floor());let f=[p[0]-base[0],p[1]-base[1]];let mut taps=[[0.;4];4];
 for y in 0..2{for x in 0..2{let px=(base[0]as i32+x).clamp(0,2047)as usize;let py=(base[1]as i32+y).clamp(0,2047)as usize;let at=(py*2048+px)*4;for i in 0..4{taps[(y*2+x)as usize][i]=f32::from(data[at+i]);}}}
 core::array::from_fn(|i|{let a=libm::fmaf(f[0],taps[1][i]-taps[0][i],taps[0][i]);let b=libm::fmaf(f[0],taps[3][i]-taps[2][i],taps[2][i]);libm::fmaf(f[1],b-a,a)*f32::from_bits(0x3b808081)})
}
pub fn blend(pixels:&mut[u8],x:usize,y:usize,source:[f32;4]){let at=(y*466+x)*4;for i in 0..4{let input=if i==3{source[i]}else{source[i]*source[3]};let output=input+(f32::from(pixels[at+i])/255.)*(1.-source[3]);pixels[at+i]=(output.clamp(0.,1.)*255.).round_ties_even()as u8;}}

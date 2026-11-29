use wanted_round::symbol_scene::gpu_profile::sampling::Error;
pub const NORMALIZE:[f32;256]={let mut result=[0.;256];let mut i=0;while i<256{result[i]=i as f32/255.;i+=1;}result};
#[inline(always)]fn ready()->bool{
 #[cfg(target_arch="xtensa")] {let r:u32;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r==0}
 #[cfg(not(target_arch="xtensa"))] {true}
}
pub fn source_over(destination:[u8;4],source:[f32;4])->Result<[u8;4],Error>{
 if !ready(){return Err(Error::FloatingEnvironment);}if !source.into_iter().all(f32::is_finite){return Err(Error::NonFinite);}let source=source.map(|v|v.clamp(0.,1.));Ok(core::array::from_fn(|i|{let input=if i==3{source[i]}else{source[i]*source[3]};let output=input+NORMALIZE[destination[i]as usize]*(1.-source[3]);libm::rintf(output.clamp(0.,1.)*255.)as u8}))
}

//! Same-image full-frame versus row-owned composition, including RGB565 output.
pub mod render;
mod oracle;
pub use render::PIXELS;
const PAID:&[u8]=include_bytes!("paid.rle");
pub fn read_fcr()->u32{#[cfg(target_arch="xtensa")]{let r;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r}#[cfg(not(target_arch="xtensa"))]{0}}
pub fn read_fsr()->u32{#[cfg(target_arch="xtensa")]{let r;unsafe{core::arch::asm!("rur.fsr {r}",r=out(reg)r,options(nostack,nomem));}r}#[cfg(not(target_arch="xtensa"))]{0}}
pub fn restore_fsr(value:u32){#[cfg(target_arch="xtensa")]unsafe{core::arch::asm!("wur.fsr {r}","rsync",r=in(reg)value,options(nostack,nomem));}#[cfg(not(target_arch="xtensa"))]let _=value;}
pub fn cycles()->u32{#[cfg(target_arch="xtensa")]{let r;unsafe{core::arch::asm!("rsr.ccount {r}",r=out(reg)r,options(nostack,preserves_flags));}r}#[cfg(not(target_arch="xtensa"))]{0}}
pub fn hex_hash(bytes:[u8;32])->[u8;64]{let mut out=[0;64];let digits=b"0123456789abcdef";for(i,b)in bytes.into_iter().enumerate(){out[i*2]=digits[(b>>4)as usize];out[i*2+1]=digits[(b&15)as usize];}out}
#[derive(Default)]pub struct Report{pub render_us:u64,pub render_cycles:u32,pub digest_us:u64,pub counts:render::Counts,pub polls:u32,pub compared:u32,pub mismatches:u32,pub errors:u32,pub hash:[u8;32]}
#[inline(never)]pub fn measure<const ROW:bool>(frame:&mut[u32;PIXELS],mut clock:impl FnMut()->u64,mut poll:impl FnMut())->Report{
 use sha2::{Digest,Sha256};
 poll();let start=clock();let cy=cycles();let mut polls=0;
 let drawn={let mut pump=||{poll();polls+=1;};if ROW{render::rows(frame,|_,_|Ok(()),&mut pump)}else{let result=render::full(frame,&mut pump);if result.is_ok(){render::pack(frame,&mut pump);}result}};
 let render_cycles=cycles().wrapping_sub(cy);let render_us=clock().saturating_sub(start);
 let mut r=match drawn{Ok(mut c)=>{if !ROW{c.rows=466;}Report{render_us,render_cycles,counts:c,polls,..Report::default()}},Err(())=>Report{render_us,render_cycles,polls,errors:1,..Report::default()}};
 let start=clock();let mut expected=match oracle::Oracle::<1>::new(PAID,0){Ok(v)=>v,Err(())=>{r.errors+=1;return r;}};let mut sha=Sha256::new();
 for y in 0..466{for x in 0..466{let original=match expected.next(){Ok(v)=>v[0],Err(())=>{r.errors+=1;return r;}};let at=y*466+x;let actual=(frame[at/2]>>((at%2)*16))as u16;r.compared+=1;r.mismatches+=u32::from(actual!=render::rgb565(original));sha.update(actual.to_le_bytes());}poll();}
 if !expected.finished(){r.errors+=1;}r.hash=sha.finalize().into();r.digest_us=clock().saturating_sub(start);r
}
#[derive(Default)]pub struct Validation{pub compared:u32,pub mismatches:u32,pub errors:u32}
#[inline(never)]pub fn validate(frame:&mut[u32;PIXELS],mut poll:impl FnMut())->Validation{
 let mut r=Validation::default();let mut expected=match oracle::Oracle::<1>::new(PAID,0){Ok(v)=>v,Err(())=>{r.errors+=1;return r;}};
 if render::full(frame,&mut poll).is_err(){r.errors+=1;return r;}
 for row in frame.chunks(466){for &p in row{match expected.next(){Ok(v)=>{r.compared+=1;r.mismatches+=u32::from(p!=v[0]);},Err(())=>{r.errors+=1;return r;}}}poll();}
 if !expected.finished(){r.errors+=1;return r;}
 let mut expected=match oracle::Oracle::<1>::new(PAID,0){Ok(v)=>v,Err(())=>{r.errors+=1;return r;}};
 if render::rows(frame,|_,row|{for &p in row{let v=expected.next()?;r.compared+=1;r.mismatches+=u32::from(p!=v[0]);}Ok(())},&mut poll).is_err(){r.errors+=1;}
 if !expected.finished(){r.errors+=1;}r
}

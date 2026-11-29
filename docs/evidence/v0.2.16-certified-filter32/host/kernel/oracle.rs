//! Lossless sequential reader for the authenticated existing GPU fixtures.
pub struct Oracle<'a,const N:usize>{bytes:&'a[u8],at:usize,end:usize,pixels:usize,cursor:usize,skip:usize,literal:usize}
fn u32_at(bytes:&[u8],at:usize)->Result<u32,()>{Ok(u32::from_le_bytes(bytes.get(at..at+4).ok_or(())?.try_into().map_err(|_|())?))}
impl<'a,const N:usize> Oracle<'a,N>{
 pub fn new(bytes:&'a[u8],case:usize)->Result<Self,()>{
  let magic=if N==4{b"WTARTF01"}else if N==1{b"WTARTP01"}else{return Err(())};if bytes.get(..8)!=Some(magic.as_slice()){return Err(());}let count=u32_at(bytes,8)?as usize;let pixels=u32_at(bytes,12)?as usize;if pixels!=466*466||u32_at(bytes,16)?as usize!=N*4||case>=count||count>25{return Err(());}let directory=20+case*12;if u32_at(bytes,directory)?as usize!=case{return Err(());}let at=(20+count*12).checked_add(u32_at(bytes,directory+4)?as usize).ok_or(())?;let end=at.checked_add(u32_at(bytes,directory+8)?as usize).ok_or(())?;if end>bytes.len(){return Err(());}Ok(Self{bytes,at,end,pixels,cursor:0,skip:0,literal:0})
 }
 pub fn next(&mut self)->Result<[u32;N],()>{
  if self.cursor>=self.pixels{return Err(());}if self.skip==0&&self.literal==0{
   if self.at+8>self.end{return Err(());}self.skip=u32_at(self.bytes,self.at)?as usize;self.literal=u32_at(self.bytes,self.at+4)?as usize;self.at+=8;
   let count=self.skip.checked_add(self.literal).ok_or(())?;if count==0||count>self.pixels-self.cursor||self.literal>(self.end-self.at)/(N*4){return Err(());}
  }
  self.cursor+=1;if self.skip>0{self.skip-=1;Ok([0;N])}else{
   self.literal-=1;let mut words=[0;N];for(i,w)in words.iter_mut().enumerate(){*w=u32_at(self.bytes,self.at+i*4)?;}self.at+=N*4;Ok(words)
  }
 }
 pub fn finished(&self)->bool{self.cursor==self.pixels&&self.at==self.end&&self.skip==0&&self.literal==0}
}

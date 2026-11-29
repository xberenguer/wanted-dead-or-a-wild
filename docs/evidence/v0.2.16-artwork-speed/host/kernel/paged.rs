//! Exact resident RGBA8 pages. Unresident pages return errors.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Error{Header,Extent,Length,PageIndex,Coordinates,Unresident}
pub struct Paged<'a>{bytes:&'a[u8],extent:[usize;2],columns:usize,payload:usize}
fn word(bytes:&[u8],at:usize)->usize{u32::from_le_bytes(bytes[at..at+4].try_into().unwrap())as usize}
impl<'a>Paged<'a>{
 pub fn new(bytes:&'a[u8])->Result<Self,Error>{
  if bytes.len()<24||&bytes[..8]!=b"WTPAGE01"{return Err(Error::Header);}let extent=[word(bytes,8),word(bytes,12)];if extent.into_iter().any(|v|v==0||v>16384)||word(bytes,16)!=16{return Err(Error::Extent);}let count=word(bytes,20);if count>65535{return Err(Error::PageIndex);}let columns=extent[0].div_ceil(16);let entries=columns*extent[1].div_ceil(16);let payload=24+entries*2;if bytes.len()!=payload+count*1024{return Err(Error::Length);}for c in bytes[24..payload].chunks_exact(2){let page=u16::from_le_bytes(c.try_into().unwrap())as usize;if page!=65535&&page>=count{return Err(Error::PageIndex);}}Ok(Self{bytes,extent,columns,payload})
 }
 #[inline(always)]pub fn fetch(&self,x:usize,y:usize)->Result<[u8;4],Error>{
  if x>=self.extent[0]||y>=self.extent[1]{return Err(Error::Coordinates);}let at=24+((y>>4)*self.columns+(x>>4))*2;let page=u16::from_le_bytes(self.bytes[at..at+2].try_into().unwrap())as usize;if page==65535{return Err(Error::Unresident);}let at=self.payload+page*1024+((y&15)*16+(x&15))*4;Ok(self.bytes[at..at+4].try_into().unwrap())
 }
}

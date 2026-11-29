//! Borrowed exact RGBA8 source pages for the experimental sampler.
//!
//! This internal storage format retains complete 16x16 source pages. It is not
//! an original-game asset format or a full runtime cache: the caller supplies
//! authenticated immutable source bytes and manages residency. Missing pages
//! return errors; they never supply invented transparent pixels.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Header,
    Extent,
    Length,
    PageIndex,
    Coordinates,
    Unresident,
}

/// `WTPAGE01`, four LE u32s (width, height, edge=16, resident count),
/// row-major LE u16 page indices (`0xffff` means unresident), then complete
/// resident pages in row-major RGBA8 order. No allocation or channel conversion.
pub struct Paged<'a> {
    bytes: &'a [u8],
    extent: [usize; 2],
    columns: usize,
    payload: usize,
}

fn word(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

impl<'a> Paged<'a> {
    pub fn sampler<const CACHE:bool>(&self)->Linear<'a,CACHE>{
        Linear{pages:Self{bytes:self.bytes,extent:self.extent,columns:self.columns,payload:self.payload},dimensions:self.extent.map(|v|v as f32),upper:self.extent.map(|v|v as i32-1),key:usize::MAX,cached:None}
    }
    fn page(&self,key:usize)->Result<&'a [[u8;4];256],Error>{
        let at=24+key*2;let page=u16::from_le_bytes(self.bytes[at..at+2].try_into().unwrap())as usize;
        if page==65535{return Err(Error::Unresident);}
        let at=self.payload+page*1024;let raw:&[u8;1024]=self.bytes[at..at+1024].try_into().unwrap();let(pixels,rest)=raw.as_chunks::<4>();debug_assert!(rest.is_empty());Ok(pixels.try_into().unwrap())
    }
    /// Validate the complete directory and payload length before allowing reads.
    /// At the admitted extents/counts, all sizes fit in a 32-bit usize.
    pub fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() < 24 || &bytes[..8] != b"WTPAGE01" {
            return Err(Error::Header);
        }
        let extent = [word(bytes, 8), word(bytes, 12)];
        if extent.into_iter().any(|v| v == 0 || v > 16384) || word(bytes, 16) != 16 {
            return Err(Error::Extent);
        }
        let count = word(bytes, 20);
        if count > 65535 {
            return Err(Error::PageIndex);
        }
        let columns = extent[0].div_ceil(16);
        let entries = columns * extent[1].div_ceil(16);
        let payload = 24 + entries * 2;
        if bytes.len() != payload + count * 1024 {
            return Err(Error::Length);
        }
        for c in bytes[24..payload].chunks_exact(2) {
            let page = u16::from_le_bytes(c.try_into().unwrap()) as usize;
            if page != 65535 && page >= count {
                return Err(Error::PageIndex);
            }
        }
        Ok(Self {
            bytes,
            extent,
            columns,
            payload,
        })
    }

    pub fn extent(&self) -> [usize; 2] {
        self.extent
    }

    #[inline(always)]
    pub fn fetch(&self, x: usize, y: usize) -> Result<[u8; 4], Error> {
        if x >= self.extent[0] || y >= self.extent[1] {
            return Err(Error::Coordinates);
        }
        let at = 24 + ((y >> 4) * self.columns + (x >> 4)) * 2;
        let page = u16::from_le_bytes(self.bytes[at..at + 2].try_into().unwrap()) as usize;
        if page == 65535 {
            return Err(Error::Unresident);
        }
        let at = self.payload + page * 1024 + ((y & 15) * 16 + (x & 15)) * 4;
        Ok(self.bytes[at..at + 4].try_into().unwrap())
    }
}

use wanted_round::symbol_scene::gpu_profile::sampling::{Error as ProfileError,SampleError};
#[inline(always)]fn ready()->bool{
 #[cfg(target_arch="xtensa")] {let r:u32;unsafe{core::arch::asm!("rur.fcr {r}",r=out(reg)r,options(nostack,nomem));}r==0}
 #[cfg(not(target_arch="xtensa"))] {true}
}
/// Private owned sampling plan over a previously validated immutable page view.
/// No generic callback is skipped or reordered: this API exposes no callbacks.
pub struct Linear<'a,const CACHE:bool>{pages:Paged<'a>,dimensions:[f32;2],upper:[i32;2],key:usize,cached:Option<&'a [[u8;4];256]>}
impl<const CACHE:bool> Linear<'_,CACHE>{
 pub fn sample(&mut self,uv:[f32;2])->Result<[f32;4],SampleError<Error>>{
  if !ready(){return Err(SampleError::Profile(ProfileError::FloatingEnvironment));}
  if !uv.into_iter().all(f32::is_finite){return Err(SampleError::Profile(ProfileError::NonFinite));}
  if uv.into_iter().any(|v|!(0.0..=1.0).contains(&v)){return Err(SampleError::Profile(ProfileError::Coordinates));}
  let p=[uv[0]*self.dimensions[0]-0.5,uv[1]*self.dimensions[1]-0.5];let base=p.map(libm::floorf);let fraction=[p[0]-base[0],p[1]-base[1]];
  let xs=[(base[0]as i32).clamp(0,self.upper[0])as usize,(base[0]as i32+1).clamp(0,self.upper[0])as usize];let ys=[(base[1]as i32).clamp(0,self.upper[1])as usize,(base[1]as i32+1).clamp(0,self.upper[1])as usize];
  let taps=if xs[0]>>4==xs[1]>>4&&ys[0]>>4==ys[1]>>4{
   let key=(ys[0]>>4)*self.pages.columns+(xs[0]>>4);
   let pixels=if CACHE&&self.key==key{self.cached.unwrap()}else{let pixels=self.pages.page(key).map_err(SampleError::Texel)?;if CACHE{self.key=key;self.cached=Some(pixels);}pixels};
   [pixels[(ys[0]&15)*16+(xs[0]&15)],pixels[(ys[0]&15)*16+(xs[1]&15)],pixels[(ys[1]&15)*16+(xs[0]&15)],pixels[(ys[1]&15)*16+(xs[1]&15)]]
  }else{[self.pages.fetch(xs[0],ys[0]).map_err(SampleError::Texel)?,self.pages.fetch(xs[1],ys[0]).map_err(SampleError::Texel)?,self.pages.fetch(xs[0],ys[1]).map_err(SampleError::Texel)?,self.pages.fetch(xs[1],ys[1]).map_err(SampleError::Texel)?]};
  let taps=taps.map(|v|v.map(f32::from));
  Ok(core::array::from_fn(|i|{let a=taps[0][i]+fraction[0]*(taps[1][i]-taps[0][i]);let b=taps[2][i]+fraction[0]*(taps[3][i]-taps[2][i]);(a+fraction[1]*(b-a))*f32::from_bits(0x3b808081)}))
 }
}

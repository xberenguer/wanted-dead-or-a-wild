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

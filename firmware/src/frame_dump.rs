//! Keep screenshot metadata and framing in the same nonblocking USB byte stream.
//! Mixing a blocking raw FIFO header write after formatted USB output can lose
//! framing when the earlier packet still occupies the endpoint.
use core::fmt::{self, Write};
pub struct Header {
    bytes: [u8; 128],
    used: usize,
}
impl Header {
    pub const fn empty() -> Self {
        Self {
            bytes: [0; 128],
            used: 0,
        }
    }
    pub fn new(slot: usize, sequence: u32, crc: u32) -> Self {
        let mut out = Self::empty();
        write!(out, "WANTED snapshot pinned slot={slot} sequence={sequence} crc32={crc:08x}\nWANTED_FRAME 466 466 RGB565LE\n").expect("bounded frame header");
        out
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.used]
    }
}
impl Write for Header {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.used.checked_add(text.len()).ok_or(fmt::Error)?;
        self.bytes
            .get_mut(self.used..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(text.as_bytes());
        self.used = end;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_metadata_and_framing_fit_even_at_integer_limits() {
        assert_eq!(Header::new(1, 42, 0x1234abcd).bytes(), b"WANTED snapshot pinned slot=1 sequence=42 crc32=1234abcd\nWANTED_FRAME 466 466 RGB565LE\n");
        let header = Header::new(usize::MAX, u32::MAX, u32::MAX);
        assert!(header.bytes().len() <= 128);
        assert!(
            header
                .bytes()
                .ends_with(b"crc32=ffffffff\nWANTED_FRAME 466 466 RGB565LE\n")
        );
    }
    #[test]
    fn failed_append_does_not_expose_partial_or_stale_bytes() {
        let mut h = Header::new(0, 0, 0);
        let before = h.bytes().to_vec();
        assert!(h.write_str(&"x".repeat(129)).is_err());
        assert_eq!(h.bytes(), before);
    }
}

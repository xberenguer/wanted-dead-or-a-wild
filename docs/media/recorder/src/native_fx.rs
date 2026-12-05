//! Host I/O support for the unchanged native sticky/VS wrapper modules.
//! No rendering, random outcome or presentation-clock implementation is cloned.
use std::{cell::RefCell, fs, io, marker::PhantomData, path::Path};
use wanted_round::{
    app::App,
    render::{Canvas, PIXELS},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashStorageError {
    OutOfBounds,
    NotSupported,
}
struct Region {
    base: u32,
    bytes: Vec<u8>,
}
pub struct FlashStorage<'a> {
    regions: Vec<Region>,
    pub reads: u64,
    pub bytes_read: u64,
    lifetime: PhantomData<&'a ()>,
}
impl FlashStorage<'static> {
    /// `assets` is wanted-round/assets. No frame bank is generated or retained.
    /// Extra VS files support the native VS adapter if the caller needs it.
    pub fn load(assets: &Path, with_vs: bool) -> io::Result<RefCell<Self>> {
        let mut manifest = vec![
            ("winfx/header.bin", crate::win_assets::HEADER_OFFSET, 4096),
            (
                "winfx/sticky.bin",
                crate::win_assets::STICKY_OFFSET,
                245_864,
            ),
            ("winfx/winline.bin", crate::win_assets::LINE_OFFSET, 28_896),
        ];
        if with_vs {
            manifest.extend([
                ("vs/header.bin", crate::vs_assets::BASE, 4096),
                ("vs/body.bin", crate::vs_assets::BODY_OFFSET, 13_138_568),
                ("vs/metadata.bin", crate::vs_assets::METADATA_OFFSET, 72_932),
                ("vs/glyphs.bin", crate::vs_assets::GLYPHS_OFFSET, 196_916),
            ]);
        }
        let mut regions = Vec::with_capacity(manifest.len());
        for (name, base, expected_bytes) in manifest {
            let bytes = fs::read(assets.join(name))?;
            if bytes.len() != expected_bytes {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "{name}: expected {expected_bytes} bytes, got {}",
                        bytes.len()
                    ),
                ));
            }
            regions.push(Region { base, bytes });
        }
        regions.sort_by_key(|region| region.base);
        for pair in regions.windows(2) {
            if pair[0].base as usize + pair[0].bytes.len() > pair[1].base as usize {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "overlapping asset regions",
                ));
            }
        }
        Ok(RefCell::new(Self {
            regions,
            reads: 0,
            bytes_read: 0,
            lifetime: PhantomData,
        }))
    }
}
impl FlashStorage<'_> {
    /// Native FlashReader supplies bounded SRAM staging. The host copies exact
    /// file bytes; this is not a simulation or measurement of hardware caches.
    pub fn read_cached_4b_sram(
        &mut self,
        offset: u32,
        target: &mut [u8],
    ) -> Result<(), FlashStorageError> {
        if target.len() > 4096 {
            return Err(FlashStorageError::NotSupported);
        }
        let length = u32::try_from(target.len()).map_err(|_| FlashStorageError::OutOfBounds)?;
        let end = offset
            .checked_add(length)
            .ok_or(FlashStorageError::OutOfBounds)?;
        for region in &self.regions {
            let region_end = region
                .base
                .checked_add(region.bytes.len() as u32)
                .ok_or(FlashStorageError::OutOfBounds)?;
            if offset >= region.base && end <= region_end {
                let start = (offset - region.base) as usize;
                target.copy_from_slice(&region.bytes[start..start + target.len()]);
                self.reads = self.reads.saturating_add(1);
                self.bytes_read = self.bytes_read.saturating_add(target.len() as u64);
                return Ok(());
            }
        }
        Err(FlashStorageError::OutOfBounds)
    }
}

pub struct Arena {
    bytes: Vec<u8>,
    start: usize,
    len: usize,
}
impl Arena {
    pub fn new(len: usize) -> Self {
        let bytes = vec![0; len.checked_add(63).expect("arena length overflow")];
        let start = bytes.as_ptr().align_offset(64);
        assert!(start < 64);
        Self { bytes, start, len }
    }
    pub fn data(&mut self) -> &mut [u8] {
        &mut self.bytes[self.start..self.start + self.len]
    }
}

/// Render using the actual source-derived native draw order, mask/fallbacks,
/// staged RGBA cache and per-cell poll opportunities. Never advances App.
/// Native VS overlay rendering, if needed, is a separate call AFTER this draw,
/// exactly as in firmware main. Silence is the recorder's output policy only.
pub fn draw_with_sticky(
    effects: &mut crate::win_assets::DeviceEffects<'_, '_>,
    app: &App,
    now: u32,
    data: &[u8],
    pixels: &mut [u16; PIXELS],
    poll: &mut dyn FnMut(),
) {
    let mut frame = crate::reel_effects::Frame::new(Some(effects), app, data, None).with_poll(poll);
    Canvas {
        pixels,
        data,
        sprites: None,
    }
    .draw_raw_with_effects(app, now, &mut frame);
}

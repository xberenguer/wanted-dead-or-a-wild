//! Exercise the actual high-flash adapter with a bounded SRAM-staging device
//! double. Raster/source-font correctness is independently frozen elsewhere.
extern crate self as esp_println;
extern crate self as esp_storage;
use core::{cell::RefCell, marker::PhantomData};
use wanted_round::{
    body_player::SliceReader,
    countup_assets::{DrawParams, Font, Measure, Player},
};
#[allow(dead_code)]
#[path = "../firmware/src/countup_fonts.rs"]
mod countup_fonts;
#[allow(dead_code, unused_imports)]
#[path = "../firmware/src/vs_assets.rs"]
mod vs_assets;
#[macro_export]
macro_rules! println { ($($arg:tt)*) => {{ let _ = format_args!($($arg)*); }}; }
#[derive(Debug, PartialEq, Eq)]
pub enum FlashStorageError {
    OutOfBounds,
    NotSupported,
}
pub struct FlashStorage<'a> {
    data: Vec<u8>,
    reads: Vec<(u32, usize)>,
    missing: bool,
    lifetime: PhantomData<&'a ()>,
}
const PACK: &[u8] = include_bytes!("../assets/countup/fonts.bin");
fn storage() -> RefCell<FlashStorage<'static>> {
    RefCell::new(FlashStorage {
        data: PACK.to_vec(),
        reads: Vec::new(),
        missing: false,
        lifetime: PhantomData,
    })
}
impl FlashStorage<'_> {
    pub fn read_cached_4b_sram(
        &mut self,
        offset: u32,
        target: &mut [u8],
    ) -> Result<(), FlashStorageError> {
        assert!(target.len() <= 4096);
        assert_eq!(
            target.as_ptr() as usize % 4,
            0,
            "physical destination must be aligned SRAM staging"
        );
        self.reads.push((offset, target.len()));
        if self.missing {
            return Err(FlashStorageError::NotSupported);
        }
        let start = offset
            .checked_sub(countup_fonts::FLASH_OFFSET)
            .ok_or(FlashStorageError::OutOfBounds)? as usize;
        let bytes = self
            .data
            .get(start..start + target.len())
            .ok_or(FlashStorageError::OutOfBounds)?;
        target.copy_from_slice(bytes);
        Ok(())
    }
}

#[test]
fn absent_pack_and_every_changed_header_byte_fail_closed() {
    let flash = storage();
    flash.borrow_mut().missing = true;
    assert!(matches!(
        countup_fonts::open(&flash),
        Err(countup_fonts::OpenError::Read(
            FlashStorageError::NotSupported
        ))
    ));
    flash.borrow_mut().missing = false;
    for i in 0..64 {
        flash.borrow_mut().data[i] ^= 1;
        assert!(
            matches!(
                countup_fonts::open(&flash),
                Err(countup_fonts::OpenError::Header)
            ),
            "byte {i}"
        );
        flash.borrow_mut().data[i] ^= 1;
    }
    assert!(countup_fonts::open(&flash).is_ok());
}

#[test]
fn streaming_from_the_appended_range_preserves_both_original_fonts() {
    let flash = storage();
    let mut device = countup_fonts::open(&flash).unwrap();
    let mut reference = Player::new(SliceReader(PACK)).unwrap();
    let mut scratch = countup_fonts::Scratch::new();
    let mut other = countup_fonts::Scratch::new();
    for font in [Font::Digits, Font::Winline] {
        let mut measure = Measure::default();
        for text in ["1,234.50", "25 x"] {
            let layout = measure.show(font, text, false).unwrap();
            for (sx, sy, opacity) in [(0.3, 0.3, 255), (1.05, 0.7, 127), (-0.6, 0.5, 255)] {
                let p = DrawParams {
                    center_x: 48.5,
                    center_y: 45.25,
                    pixels_per_world: 75.,
                    scale_x: sx,
                    scale_y: sy,
                    opacity,
                };
                let mut a: Vec<u16> = (0..96 * 90).map(|i| (i * 331) as u16).collect();
                let mut b = a.clone();
                let stats = device
                    .draw(text, layout, p, &mut a, 96, 90, &mut scratch.0)
                    .unwrap();
                let expected = reference
                    .draw(text, layout, p, &mut b, 96, 90, &mut other.0)
                    .unwrap();
                assert_eq!(a, b, "{font:?} {text} {sx}");
                assert_eq!(stats.decoded_rows, expected.decoded_rows);
                assert!(stats.blended_pixels > 0);
            }
        }
    }
    let storage = flash.borrow();
    assert!(storage.reads.len() > 100);
    for &(offset, bytes) in &storage.reads {
        assert!(offset >= countup_fonts::FLASH_OFFSET);
        assert!(offset as usize + bytes <= countup_fonts::FLASH_END as usize);
    }
    assert_eq!(countup_fonts::FLASH_OFFSET, 0x1d12000);
    assert_eq!(countup_fonts::ERASE_END, 0x1fc9000);
}

//! Exercise the actual firmware wrapper and SRAM-staging adapter without HAL
//! hardware. FlashStorage here is a bounded pack-backed test double; player,
//! manifest, arena splitting, cache handling and drawing are production code.
extern crate self as esp_println;
extern crate self as esp_storage;
use core::{cell::RefCell, marker::PhantomData};
use wanted_round::{
    render::{PIXELS, W},
    win_assets as fx,
};
#[allow(dead_code, unused_imports)]
#[path = "../firmware/src/vs_assets.rs"]
mod vs_assets;
#[allow(dead_code)]
#[path = "../firmware/src/win_assets.rs"]
mod win_assets;
#[macro_export]
macro_rules! println { ($($arg:tt)*) => {{ let _ = format_args!($($arg)*); }}; }
#[derive(Debug, PartialEq, Eq)]
pub enum FlashStorageError {
    OutOfBounds,
    NotSupported,
}
pub struct FlashStorage<'a> {
    header: Vec<u8>,
    sticky: Vec<u8>,
    line: Vec<u8>,
    reads: Vec<(u32, usize)>,
    missing: bool,
    lifetime: PhantomData<&'a ()>,
}
const HEADER: &[u8; 4096] = include_bytes!("../assets/winfx/header.bin");
const STICKY: &[u8] = include_bytes!("../assets/winfx/sticky.bin");
const LINE: &[u8] = include_bytes!("../assets/winfx/winline.bin");
impl FlashStorage<'static> {
    fn original() -> RefCell<Self> {
        RefCell::new(Self {
            header: HEADER.to_vec(),
            sticky: STICKY.to_vec(),
            line: LINE.to_vec(),
            reads: Vec::new(),
            missing: false,
            lifetime: PhantomData,
        })
    }
}
impl FlashStorage<'_> {
    pub fn read_cached_4b_sram(
        &mut self,
        offset: u32,
        target: &mut [u8],
    ) -> Result<(), FlashStorageError> {
        assert!(
            target.len() <= 4096,
            "physical reads must use SRAM-sized staging"
        );
        self.reads.push((offset, target.len()));
        if self.missing {
            return Err(FlashStorageError::OutOfBounds);
        }
        for (base, bytes) in [
            (win_assets::HEADER_OFFSET, &self.header),
            (win_assets::STICKY_OFFSET, &self.sticky),
            (win_assets::LINE_OFFSET, &self.line),
        ] {
            let Some(start) = offset.checked_sub(base).map(|v| v as usize) else {
                continue;
            };
            let Some(end) = start.checked_add(target.len()) else {
                continue;
            };
            if let Some(source) = bytes.get(start..end) {
                target.copy_from_slice(source);
                return Ok(());
            }
        }
        Err(FlashStorageError::OutOfBounds)
    }
}
struct Arena {
    bytes: Vec<u8>,
    start: usize,
}
impl Arena {
    fn new() -> Self {
        let bytes = vec![0; win_assets::MEMORY_BYTES + 128];
        let start = bytes.as_ptr().align_offset(win_assets::ARENA_ALIGNMENT);
        assert!(start < 64);
        Self { bytes, start }
    }
    fn data(&mut self) -> &mut [u8] {
        &mut self.bytes[self.start..self.start + win_assets::MEMORY_BYTES]
    }
    fn misaligned(&mut self) -> &mut [u8] {
        &mut self.bytes[self.start + 1..self.start + 1 + win_assets::MEMORY_BYTES]
    }
}
fn frame() -> Box<[u16; PIXELS]> {
    vec![0x39e7; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn stamp(h: &mut [u8]) {
    let c = wanted_round::save::crc(&h[..4092]);
    h[4092..].copy_from_slice(&c.to_le_bytes());
}

#[test]
fn checked_header_rejects_every_changed_identity_byte_even_with_valid_new_crc() {
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    assert!(win_assets::try_open(&flash, arena.data()).is_ok());
    for at in 0..4092 {
        let mut h = *HEADER;
        h[at] ^= 1;
        stamp(&mut h);
        flash.borrow_mut().header.copy_from_slice(&h);
        assert!(
            win_assets::try_open(&flash, arena.data()).is_err(),
            "headerbyte{at}"
        );
    }
    for at in 4092..4096 {
        let mut h = *HEADER;
        h[at] ^= 1;
        flash.borrow_mut().header.copy_from_slice(&h);
        assert!(matches!(
            win_assets::try_open(&flash, arena.data()),
            Err(win_assets::OpenError::HeaderCrc)
        ));
    }
}
#[test]
fn missing_or_bad_inner_packs_disable_the_optional_effects_without_panicking() {
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    flash.borrow_mut().missing = true;
    assert!(win_assets::open(&flash, arena.data()).is_none());
    flash.borrow_mut().missing = false;
    flash.borrow_mut().sticky[0] ^= 1;
    assert!(matches!(
        win_assets::try_open(&flash, arena.data()),
        Err(win_assets::OpenError::StickyPack)
    ));
    flash.borrow_mut().sticky[0] ^= 1;
    flash.borrow_mut().line[0] ^= 1;
    assert!(matches!(
        win_assets::try_open(&flash, arena.data()),
        Err(win_assets::OpenError::LinePack)
    ));
}
#[test]
fn short_and_misaligned_arenas_are_rejected_before_reading_flash() {
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    assert!(matches!(
        win_assets::try_open(&flash, &mut arena.data()[..win_assets::MEMORY_BYTES - 1]),
        Err(win_assets::OpenError::ArenaSize)
    ));
    assert!(matches!(
        win_assets::try_open(&flash, arena.misaligned()),
        Err(win_assets::OpenError::ArenaAlignment)
    ));
    assert!(flash.borrow().reads.is_empty());
    assert_eq!(win_assets::MEMORY_BYTES, 41798);
    let effects = win_assets::try_open(&flash, arena.data()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(effects.line_row_slots(), 2);
}
#[test]
fn sticky_draws_match_the_player_and_reuse_only_the_encountered_decoded_frame() {
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    let mut effects =
        win_assets::try_open(&flash, arena.data()).unwrap_or_else(|e| panic!("{e:?}"));
    let mut actual = frame();
    let mut expected = frame();
    let mut dictionary = vec![0; fx::STICKY_DICTIONARY_BYTES];
    let mut compressed = vec![0; fx::COMPRESSED_BYTES];
    let mut decoded = vec![0; fx::STICKY_DECODED_BYTES];
    let mut direct = fx::Player::open(fx::SliceReader(STICKY), &mut dictionary).unwrap();
    for (index, column, row, opacity) in [
        (0, 0, 0, 255),
        (0, 1, 0, 255),
        (1, 2, 3, 127),
        (1, 3, 3, 255),
        (0, 4, 4, 255),
    ] {
        assert!(effects.draw_sticky(index, column, row, opacity, &mut actual));
        let view = direct.decode(index, &mut compressed, &mut decoded).unwrap();
        assert!(view.draw(
            &mut expected[..],
            W,
            W,
            fx::sticky_origin(column, row).unwrap(),
            fx::GRID,
            opacity
        ));
    }
    assert_eq!(actual, expected);
    assert_eq!(effects.sticky_decodes, 3);
    assert_eq!(effects.sticky_draws, 5);
    assert_eq!(effects.errors, 0);
    assert!(
        flash
            .borrow()
            .reads
            .iter()
            .all(|&(offset, bytes)| bytes <= 4096
                && u64::from(offset) + bytes as u64 <= u64::from(win_assets::FLASH_END))
    );
}
#[test]
fn line_row_miss_counter_matches_actual_payload_reads_and_preserves_sticky_cache() {
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    let mut effects =
        win_assets::try_open(&flash, arena.data()).unwrap_or_else(|e| panic!("{e:?}"));
    let mut pixels = frame();
    assert!(effects.draw_sticky(0, 1, 1, 255, &mut pixels));
    for segment in fx::payline_segments([0, 4, 0, 4, 0]).unwrap() {
        assert!(effects.draw_line_segment(
            segment[0],
            segment[1],
            fx::LinePose {
                progress: 1.,
                direction: 1
            },
            &mut pixels
        ));
    }
    assert!(effects.line_row_reads > 0);
    assert!(effects.line_pixels > 0);
    assert_eq!(effects.line_segments, 4);
    let observed = flash
        .borrow()
        .reads
        .iter()
        .filter(|&&(at, n)| {
            n > 0
                && at >= win_assets::LINE_OFFSET + 472
                && at < win_assets::LINE_OFFSET + win_assets::LINE_BYTES
        })
        .count();
    assert_eq!(effects.line_row_reads as usize, observed);
    assert!(effects.draw_sticky(0, 2, 1, 255, &mut pixels));
    assert_eq!(effects.sticky_decodes, 1);
    assert_eq!(effects.errors, 0);
}
#[test]
fn damaged_payload_and_bad_draw_arguments_are_observable_failures() {
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    let mut effects =
        win_assets::try_open(&flash, arena.data()).unwrap_or_else(|e| panic!("{e:?}"));
    let offset = u32::from_le_bytes(STICKY[64..68].try_into().unwrap()) as usize;
    let length = u32::from_le_bytes(STICKY[68..72].try_into().unwrap()) as usize;
    flash.borrow_mut().sticky[offset..offset + length].fill(0);
    let mut pixels = frame();
    let before = pixels.clone();
    assert!(!effects.draw_sticky(0, 0, 0, 255, &mut pixels));
    assert_eq!(pixels, before);
    assert_eq!(effects.errors, 1);
    assert!(!effects.draw_sticky(0, 5, 0, 255, &mut pixels));
    assert!(!effects.draw_line_segment(
        [80., 103.],
        [141., 103.],
        fx::LinePose {
            progress: f32::NAN,
            direction: 1
        },
        &mut pixels
    ));
    assert_eq!(effects.errors, 3);
}

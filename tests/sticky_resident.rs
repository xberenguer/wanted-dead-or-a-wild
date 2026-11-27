//! Host tests of the actual native resident cache. Physical flash is replaced only
//! by a bounded borrowed original-bank map, usable without allocation/std.
extern crate self as esp_println;
extern crate self as esp_storage;
use core::{cell::RefCell, marker::PhantomData};
#[macro_export]
macro_rules! println { ($($arg:tt)*) => {{ let _ = core::format_args!($($arg)*); }}; }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashStorageError {
    OutOfBounds,
    NotSupported,
}
pub struct Region<'a> {
    pub base: u32,
    pub bytes: &'a [u8],
}
pub struct FlashStorage<'a> {
    regions: &'a [Region<'a>],
    pub reads: u32,
    pub bytes: u64,
    pub fail_read: Option<u32>,
    lifetime: PhantomData<&'a ()>,
}
impl<'a> FlashStorage<'a> {
    pub fn new(regions: &'a [Region<'a>]) -> RefCell<Self> {
        RefCell::new(Self {
            regions,
            reads: 0,
            bytes: 0,
            fail_read: None,
            lifetime: PhantomData,
        })
    }
    pub fn read_cached_4b_sram(
        &mut self,
        offset: u32,
        target: &mut [u8],
    ) -> Result<(), FlashStorageError> {
        if target.len() > 4096 {
            return Err(FlashStorageError::NotSupported);
        }
        if self.fail_read == Some(self.reads) {
            return Err(FlashStorageError::OutOfBounds);
        }
        let end = offset
            .checked_add(target.len() as u32)
            .ok_or(FlashStorageError::OutOfBounds)?;
        for region in self.regions {
            let rend = region
                .base
                .checked_add(region.bytes.len() as u32)
                .ok_or(FlashStorageError::OutOfBounds)?;
            if offset >= region.base && end <= rend {
                let start = (offset - region.base) as usize;
                target.copy_from_slice(&region.bytes[start..start + target.len()]);
                self.reads += 1;
                self.bytes += target.len() as u64;
                return Ok(());
            }
        }
        Err(FlashStorageError::OutOfBounds)
    }
}
#[allow(dead_code)]
#[path = "../firmware/src/reel_effects.rs"]
mod reel_effects;
#[allow(dead_code, unused_imports)]
#[path = "../firmware/src/vs_assets.rs"]
mod vs_assets;
#[allow(dead_code)]
#[path = "../firmware/src/win_assets.rs"]
mod win_assets;
const RESIDENT_LAYOUT_WORDS: [u32; 6] = [
    core::mem::size_of::<wanted_round::sticky_cache::Cache<'static>>() as u32,
    core::mem::size_of::<Option<[wanted_round::sticky_cache::Cache<'static>; 24]>>() as u32,
    core::mem::size_of::<win_assets::DeviceEffects<'static, 'static>>() as u32,
    win_assets::RESIDENT_MEMORY_BYTES as u32,
    win_assets::RESIDENT_EXTRA_BYTES as u32,
    core::mem::align_of::<win_assets::DeviceEffects<'static, 'static>>() as u32,
];
use crate::win_assets as native;
use wanted_round::{
    app::App,
    game::{Mode, Phase},
    render::{Canvas, PIXELS, W},
    save, sticky_cache,
    sticky_presentation::{StickyClocks, StickySnapshot},
    win_assets as fx,
    win_presentation::TileClock,
};
const HEADER: &[u8] = include_bytes!("../assets/winfx/header.bin");
const STICKY: &[u8] = include_bytes!("../assets/winfx/sticky.bin");
const LINE: &[u8] = include_bytes!("../assets/winfx/winline.bin");
const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const GOLDEN: &[u8] = include_bytes!("fixtures/winfx/sticky-render-crc.u32le");
const RAW: &[u8] = include_bytes!("fixtures/winfx/decoded-crc.u32le");
fn regions(sticky: &[u8]) -> [Region<'_>; 3] {
    [
        Region {
            base: native::HEADER_OFFSET,
            bytes: HEADER,
        },
        Region {
            base: native::STICKY_OFFSET,
            bytes: sticky,
        },
        Region {
            base: native::LINE_OFFSET,
            bytes: LINE,
        },
    ]
}
struct Arena {
    bytes: Vec<u8>,
    start: usize,
    len: usize,
}
impl Arena {
    fn new(len: usize) -> Self {
        let bytes = vec![0xa7; len + 128];
        let start = bytes.as_ptr().align_offset(64);
        Self { bytes, start, len }
    }
    fn data(&mut self) -> &mut [u8] {
        &mut self.bytes[self.start..self.start + self.len]
    }
    fn guards(&self) {
        assert!(self.bytes[..self.start].iter().all(|&b| b == 0xa7));
        assert!(
            self.bytes[self.start + self.len..]
                .iter()
                .all(|&b| b == 0xa7)
        );
    }
}
fn output() -> Box<[u16; PIXELS]> {
    vec![0; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn bg(pattern: u32) -> Box<[u16; PIXELS]> {
    (0..PIXELS)
        .map(|i| {
            let x = (i % W) as u32;
            let y = (i / W) as u32;
            if pattern == 0 {
                ((((x * 7 + y * 3) & 31) << 11)
                    | (((x * 5 + y * 11) & 63) << 5)
                    | ((x * 13 + y * 17) & 31)) as u16
            } else {
                (((x * 131 + y * 73 + 0x4e19) ^ ((x + y) * 917)) & 65535) as u16
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .try_into()
        .unwrap()
}
const fn table() -> [u32; 256] {
    let mut a = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            c = (c >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(c & 1));
            j += 1
        }
        a[i] = c;
        i += 1
    }
    a
}
const CRC: [u32; 256] = table();
fn crc(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let mut c = !0u32;
    for b in bytes {
        c = (c >> 8) ^ CRC[((c ^ u32::from(b)) & 255) as usize]
    }
    !c
}
fn golden(i: usize) -> u32 {
    u32::from_le_bytes(GOLDEN[i * 4..i * 4 + 4].try_into().unwrap())
}
fn source_app(stagger: bool) -> App {
    let mut app = App::new(911);
    app.game.mode = Mode::Train;
    app.game.phase = Phase::Ready;
    app.game.sticky = (1 << 25) - 1;
    app.sticky_clocks = StickyClocks::restore(StickySnapshot {
        mode: Mode::Train,
        mask: app.game.sticky,
        cells: core::array::from_fn(|i| {
            let mut c = TileClock::new(25, 30, true, 0.).unwrap();
            c.advance(if stagger { (i as f64 + 0.5) / 30. } else { 0.4 })
                .unwrap();
            Some(c.snapshot())
        }),
    })
    .unwrap();
    app
}
#[test]
fn warmup_is_bounded_polls_outside_flash_borrows_and_records_all_frame_sizes() {
    let r = regions(STICKY);
    let flash = FlashStorage::new(&r);
    let mut arena = Arena::new(native::RESIDENT_MEMORY_BYTES);
    let mut polls = 0;
    let effects = native::try_open_resident(&flash, arena.data(), || {
        assert!(flash.try_borrow_mut().is_ok());
        polls += 1
    })
    .unwrap();
    assert!(effects.resident_ready());
    assert_eq!(effects.sticky_decodes, 25);
    assert_eq!(effects.resident_lookups, 0);
    assert_eq!(polls, 2477);
    let sizes: Vec<_> = (0..25)
        .map(|i| effects.resident_frame_words(i).unwrap())
        .collect();
    assert_eq!(*sizes.iter().max().unwrap(), sticky_cache::MAX_WORDS);
    assert!(sizes.iter().all(|&n| n > 0));
    assert_eq!(effects.resident_frame_words(25), None);
    eprintln!(
        "resident sizes words={sizes:?} used_bytes={} slot_bytes={} expanded_FX={} extra={} polls={polls} host_layout={:?}",
        sizes.iter().sum::<usize>() * 4,
        25 * sticky_cache::MEMORY_BYTES,
        native::RESIDENT_MEMORY_BYTES,
        native::RESIDENT_EXTRA_BYTES,
        RESIDENT_LAYOUT_WORDS
    );
    drop(effects);
    arena.guards();
}
#[test]
fn all25_frames_and_source_alpha_cases_match_frozen_independent_png_crcs_in_shuffled_order() {
    let r = regions(STICKY);
    let flash = FlashStorage::new(&r);
    let mut arena = Arena::new(native::RESIDENT_MEMORY_BYTES);
    let mut effects = native::try_open_resident(&flash, arena.data(), || {}).unwrap();
    let reads = flash.borrow().reads;
    let backgrounds = [bg(0), bg(1)];
    let mut out = output();
    // Deliberately finish on frame24, revisit0, then cover every other slot.
    for frame in [
        24, 0, 12, 1, 23, 2, 22, 3, 21, 4, 20, 5, 19, 6, 18, 7, 17, 8, 16, 9, 15, 10, 14, 11, 13,
    ] {
        for (pattern, background) in backgrounds.iter().enumerate() {
            out.copy_from_slice(&**background);
            assert!(effects.draw_sticky(frame, 2, 2, 255, &mut out));
            assert_eq!(
                crc(out.iter().flat_map(|p| p.to_le_bytes())),
                golden(frame * 50 + 24 + pattern),
                "frame{frame} bg{pattern}"
            );
        }
    }
    for (fi, frame) in [0, 12, 24].into_iter().enumerate() {
        for (oi, opacity) in [0, 1, 33, 100, 199, 255].into_iter().enumerate() {
            for (pattern, background) in backgrounds.iter().enumerate() {
                out.copy_from_slice(&**background);
                assert!(effects.draw_sticky(frame, 2, 2, opacity, &mut out));
                assert_eq!(
                    crc(out.iter().flat_map(|p| p.to_le_bytes())),
                    golden(1250 + fi * 12 + oi * 2 + pattern)
                );
            }
        }
    }
    assert_eq!(flash.borrow().reads, reads);
    assert_eq!(effects.sticky_decodes, 25);
    assert_eq!(effects.errors, 0);
}
#[test]
fn repeated_native_sync_staggered_reentry_and_pending_fallback_match_streaming_without_hot_reads() {
    let r = regions(STICKY);
    let resident_flash = FlashStorage::new(&r);
    let streaming_flash = FlashStorage::new(&r);
    let mut ra = Arena::new(native::RESIDENT_MEMORY_BYTES);
    let mut sa = Arena::new(native::MEMORY_BYTES);
    let mut resident = native::try_open_resident(&resident_flash, ra.data(), || {}).unwrap();
    let mut stream = native::try_open(&streaming_flash, sa.data()).unwrap();
    let reads = resident_flash.borrow().reads;
    let decodes = resident.sticky_decodes;
    let (mut actual, mut expected) = (output(), output());
    let mut polls = 0;
    for stagger in [false, true] {
        let mut app = source_app(stagger);
        for frame in 0..12u32 {
            let before = save::encode(&app);
            let clock = app.effect_timer.snapshot();
            Canvas {
                pixels: &mut actual,
                data: DATA,
                sprites: None,
            }
            .draw_with_effects(
                &app,
                frame * 33,
                &mut reel_effects::Frame::new(Some(&mut resident), &app, DATA, None)
                    .with_poll(&mut || polls += 1),
            );
            Canvas {
                pixels: &mut expected,
                data: DATA,
                sprites: None,
            }
            .draw_with_effects(
                &app,
                frame * 33,
                &mut reel_effects::Frame::new(Some(&mut stream), &app, DATA, None),
            );
            assert_eq!(&*actual, &*expected, "stagger={stagger} frame={frame}");
            assert_eq!(save::encode(&app), before);
            assert_eq!(app.effect_timer.snapshot(), clock);
            app.advance_effects(0.033).unwrap();
        }
        // Real feature-clock removal/re-entry invalidates presentation state only,
        // never the immutable original bank or its frame0 identity.
        app.game.sticky = 0;
        app.game.mode = Mode::Base;
        app.advance_effects(0.033).unwrap();
        app.game.mode = Mode::Train;
        app.game.sticky = 1;
        app.advance_effects(0.).unwrap();
        assert!(app.sticky_clocks.frame(0, 0).is_none());
        for time in [0., 0.033, 0.1, 0.033] {
            app.advance_effects(time).unwrap();
            Canvas {
                pixels: &mut actual,
                data: DATA,
                sprites: None,
            }
            .draw_with_effects(
                &app,
                1000,
                &mut reel_effects::Frame::new(Some(&mut resident), &app, DATA, None),
            );
            Canvas {
                pixels: &mut expected,
                data: DATA,
                sprites: None,
            }
            .draw_with_effects(
                &app,
                1000,
                &mut reel_effects::Frame::new(Some(&mut stream), &app, DATA, None),
            );
            assert_eq!(&*actual, &*expected);
        }
    }
    assert_eq!(resident_flash.borrow().reads, reads);
    assert_eq!(resident.sticky_decodes, decodes);
    assert!(stream.sticky_decodes > 25);
    assert!(resident.resident_lookups > 100);
    assert_eq!(resident.errors, 0);
    assert!(polls >= 24 * 25);
    eprintln!(
        "hot resident extra_reads=0 extra_decodes=0 draws={} lookups={} streaming_decodes={} polls={polls}",
        resident.sticky_draws, resident.resident_lookups, stream.sticky_decodes
    );
}
#[test]
fn short_misaligned_and_guarded_arenas_fail_before_any_flash_read() {
    let r = regions(STICKY);
    for variant in 0..2 {
        let flash = FlashStorage::new(&r);
        let mut a = Arena::new(native::RESIDENT_MEMORY_BYTES + 64);
        let bytes = if variant == 0 {
            &mut a.data()[..native::RESIDENT_MEMORY_BYTES - 1]
        } else {
            &mut a.data()[1..]
        };
        assert!(native::try_open_resident(&flash, bytes, || {}).is_err());
        assert_eq!(flash.borrow().reads, 0);
        a.guards();
    }
}
#[test]
fn each_warmup_io_failure_rejects_the_whole_bank_and_preserves_static_face_fallback() {
    let r = regions(STICKY);
    let flash = FlashStorage::new(&r);
    let mut a = Arena::new(native::RESIDENT_MEMORY_BYTES);
    let effects = native::try_open_resident(&flash, a.data(), || {}).unwrap();
    let reads = flash.borrow().reads;
    drop(effects);
    for failure in 0..reads {
        let flash = FlashStorage::new(&r);
        flash.borrow_mut().fail_read = Some(failure);
        let mut arena = Arena::new(native::RESIDENT_MEMORY_BYTES);
        assert!(
            native::try_open_resident(&flash, arena.data(), || {}).is_err(),
            "I/O boundary{failure}"
        );
        arena.guards();
    }
    let mut app = source_app(true);
    app.game.sticky = 1;
    app.sticky_clocks.sync(1, Mode::Train).unwrap();
    let (mut actual, mut expected) = (output(), output());
    Canvas {
        pixels: &mut actual,
        data: DATA,
        sprites: None,
    }
    .draw_with_effects(
        &app,
        0,
        &mut reel_effects::Frame::new(None, &app, DATA, None),
    );
    Canvas {
        pixels: &mut expected,
        data: DATA,
        sprites: None,
    }
    .draw(&app, 0);
    assert_eq!(
        &*actual, &*expected,
        "unavailable bank must show native static face, not hidden blank"
    );
    eprintln!("all warmup read failure boundaries checked={reads}");
}
#[test]
fn valid_rle_payload_color_corruption_is_detected_by_frozen_frame_crc() {
    let doff = u32::from_le_bytes(STICKY[28..32].try_into().unwrap()) as usize;
    let mut found = None;
    for offset in doff..doff + 256 {
        let mut bytes = STICKY.to_vec();
        bytes[offset] ^= 1;
        let mut dictionary = vec![0; native::DICTIONARY_BYTES];
        let changed = {
            let mut p = fx::Player::open(fx::SliceReader(&bytes), &mut dictionary).unwrap();
            let mut packed = vec![0; native::COMPRESSED_BYTES];
            let mut decoded = vec![0; native::DECODED_BYTES];
            let mut raw = vec![0; 96 * 96 * 3];
            let mut altered = false;
            for frame in 0..25 {
                let Ok(v) = p.decode(frame, &mut packed, &mut decoded) else {
                    break;
                };
                assert!(v.copy_rgb565a8(&mut raw));
                let expected =
                    u32::from_le_bytes(RAW[frame * 4..frame * 4 + 4].try_into().unwrap());
                if crc(raw.iter().copied()) != expected {
                    altered = true;
                    break;
                }
            }
            altered
        };
        if changed {
            found = Some(bytes);
            break;
        }
    }
    let bytes = found.expect("need a valid color-changing input mutation");
    let r = regions(&bytes);
    let flash = FlashStorage::new(&r);
    let mut a = Arena::new(native::RESIDENT_MEMORY_BYTES);
    assert!(matches!(
        native::try_open_resident(&flash, a.data(), || {}),
        Err(native::OpenError::ResidentCrc)
    ));
    a.guards();
}
#[test]
fn late_warmup_failure_then_streaming_fallback_and_fresh_resident_open_have_no_stale_keys() {
    let r = regions(STICKY);
    let flash = FlashStorage::new(&r);
    let mut sizing = Arena::new(native::RESIDENT_MEMORY_BYTES);
    let complete = native::try_open_resident(&flash, sizing.data(), || {}).unwrap();
    let final_read = flash.borrow().reads - 1;
    drop(complete);
    let flash = FlashStorage::new(&r);
    flash.borrow_mut().fail_read = Some(final_read);
    let mut arena = Arena::new(native::RESIDENT_MEMORY_BYTES);
    assert!(native::try_open_resident(&flash, arena.data(), || {}).is_err());
    flash.borrow_mut().fail_read = None;
    let mut legacy = native::try_open(&flash, &mut arena.data()[..native::MEMORY_BYTES]).unwrap();
    assert!(!legacy.resident_ready());
    let background = bg(0);
    let mut pixels = output();
    for index in [24, 0, 1, 24, 0] {
        pixels.copy_from_slice(&*background);
        assert!(legacy.draw_sticky(index, 2, 2, 255, &mut pixels));
        assert_eq!(
            crc(pixels.iter().flat_map(|p| p.to_le_bytes())),
            golden(index * 50 + 24)
        );
    }
    drop(legacy);
    let mut resident = native::try_open_resident(&flash, arena.data(), || {}).unwrap();
    let reads = flash.borrow().reads;
    for index in [24, 0, 24, 0] {
        pixels.copy_from_slice(&*background);
        assert!(resident.draw_sticky(index, 2, 2, 255, &mut pixels));
        assert_eq!(
            crc(pixels.iter().flat_map(|p| p.to_le_bytes())),
            golden(index * 50 + 24)
        );
    }
    assert_eq!(flash.borrow().reads, reads);
    assert_eq!(resident.sticky_decodes, 25);
    drop(resident);
    arena.guards();
}
#[test]
fn invalid_draw_requests_do_not_invalidate_or_replace_immutable_frame_zero() {
    let r = regions(STICKY);
    let flash = FlashStorage::new(&r);
    let mut arena = Arena::new(native::RESIDENT_MEMORY_BYTES);
    let mut effects = native::try_open_resident(&flash, arena.data(), || {}).unwrap();
    let reads = flash.borrow().reads;
    let original = bg(1);
    let mut pixels = original.clone();
    assert!(!effects.draw_sticky(25, 2, 2, 255, &mut pixels));
    assert!(!effects.draw_sticky(0, 5, 2, 255, &mut pixels));
    assert_eq!(&*pixels, &*original);
    assert!(effects.resident_ready());
    assert!(effects.draw_sticky(0, 2, 2, 255, &mut pixels));
    assert_eq!(crc(pixels.iter().flat_map(|p| p.to_le_bytes())), golden(25));
    assert_eq!(flash.borrow().reads, reads);
    assert_eq!(effects.sticky_decodes, 25);
    assert_eq!(effects.errors, 2);
}

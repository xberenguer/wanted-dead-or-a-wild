mod support;
use wanted_round::{asset_bank::BackgroundMode, asset_view::Status};
// Exercise the actual firmware wrapper and SRAM-staging adapter without HAL
// hardware. FlashStorage here is a bounded pack-backed test double; player,
// manifest, arena splitting, cache handling and drawing are production code.
extern crate self as esp_println;
extern crate self as esp_storage;
use core::{cell::RefCell, marker::PhantomData};
use wanted_round::{
    render::{PIXELS, W},
    win_assets as fx,
};
#[allow(dead_code)]
#[path = "../firmware/src/reel_effects.rs"]
mod reel_effects;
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
    assert_eq!(win_assets::MEMORY_BYTES, 59740);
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

const BASE_DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
fn sticky_app() -> wanted_round::app::App {
    use wanted_round::game::{Mode, Phase, WILD};
    let mut app = wanted_round::app::App::new(377);
    app.game.mode = Mode::Train;
    app.game.phase = Phase::Ready;
    app.game.grid = [[6; 5]; 5];
    app.game.sticky = 0b1100011;
    for _ in 0..11 {
        app.advance_effects(0.032).unwrap();
    }
    app.game.sticky |= (3 << 12) | (1 << 24);
    for _ in 0..14 {
        app.advance_effects(0.037).unwrap();
    }
    for r in 0..5 {
        for c in 0..5 {
            if app.game.sticky & (1 << (r * 5 + c)) != 0 {
                app.game.grid[r][c] = WILD;
            }
        }
    }
    app
}

#[test]
fn compact_resident_train_frames_match_legacy_streaming_without_hot_reads_or_model_updates() {
    // Constructed mixed/pending clocks exercise the two storage changes
    // together; this is a diagnostic, not a recorded natural outcome.
    use wanted_round::render::Canvas;
    let status = Status::new();
    let compact = support::compact(BackgroundMode::Train, &status);
    let resident_flash = FlashStorage::original();
    let streaming_flash = FlashStorage::original();
    let mut resident_memory = vec![0; win_assets::RESIDENT_MEMORY_BYTES + 128];
    let start = resident_memory.as_ptr().align_offset(64);
    let mut resident = win_assets::try_open_resident(
        &resident_flash,
        &mut resident_memory[start..start + win_assets::RESIDENT_MEMORY_BYTES],
        || {},
    )
    .unwrap();
    let reads = resident_flash.borrow().reads.len();
    let mut streaming_memory = Arena::new();
    let mut streaming = win_assets::try_open(&streaming_flash, streaming_memory.data()).unwrap();
    let mut app = sticky_app();
    app.game.sticky |= 1 << 23;
    app.game.grid[4][3] = wanted_round::game::WILD;
    app.sticky_clocks
        .sync(app.game.sticky, wanted_round::game::Mode::Train)
        .unwrap();
    let (mut actual, mut expected) = (frame(), frame());
    for index in 0..12 {
        status.begin_frame();
        let before = wanted_round::save::encode(&app);
        Canvas {
            pixels: &mut actual,
            data: compact,
            sprites: None,
        }
        .draw_with_effects(
            &app,
            index * 33,
            &mut reel_effects::Frame::new(Some(&mut resident), &app, compact, None),
        );
        Canvas {
            pixels: &mut expected,
            data: BASE_DATA,
            sprites: None,
        }
        .draw_with_effects(
            &app,
            index * 33,
            &mut reel_effects::Frame::new(Some(&mut streaming), &app, BASE_DATA, None),
        );
        assert_eq!(&*actual, &*expected, "diagnostic frame {index}");
        assert!(status.good(), "{:?}", status.error());
        assert_eq!(wanted_round::save::encode(&app), before);
        app.advance_effects(0.033).unwrap();
    }
    assert_eq!(resident_flash.borrow().reads.len(), reads);
    assert_eq!(resident.sticky_decodes, 25);
    assert!(resident.resident_lookups > 0);
    assert_eq!(resident.errors, 0);
}

#[test]
fn train_composition_keeps_backings_uses_literal_depth_order_and_never_double_ticks() {
    let compact_status = Status::new();
    let compact = support::compact(BackgroundMode::Train, &compact_status);
    use wanted_round::render::{self, Canvas};
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    let mut assets = win_assets::try_open(&flash, arena.data()).unwrap();
    let mut app = sticky_app();
    app.game.sticky |= 1 << 23;
    app.game.grid[4][3] = wanted_round::game::WILD;
    app.sticky_clocks
        .sync(app.game.sticky, wanted_round::game::Mode::Train)
        .unwrap();
    assert!(
        app.sticky_clocks.frame(4, 3).is_none(),
        "fixture includes a pending static face"
    );
    let clocks = app.sticky_clocks.compact_snapshot();
    let mut first = frame();
    let mut second = frame();
    let mut expected = frame();
    for pixels in [&mut first, &mut second] {
        let mut view = reel_effects::Frame::new(Some(&mut assets), &app, compact, None);
        Canvas {
            pixels,
            data: compact,
            sprites: None,
        }
        .draw_reels_layers_with_effects(&app, 700, 0, None, &mut view);
    }
    assert_eq!(
        first, second,
        "exchange buffers must sample the same engine state"
    );
    assert_eq!(app.sticky_clocks.compact_snapshot(), clocks);
    // Frozen order comes from the literal original camera/emit/alpha sort,
    // independently of either native grid/foreground traversal. Every visible
    // backing is present; pending static and looping faces share the FG tier.
    const ORDER: &[u8] = include_bytes!("fixtures/scene_order/native-render.bin");
    let (fx, fy, fw, fh) = render::REEL_EFFECTS_RECT;
    Canvas {
        pixels: &mut expected,
        data: BASE_DATA,
        sprites: None,
    }
    .image_clipped(1, 0, 0, W, W, fx, fy, fw, fh);
    let mut dictionary = vec![0; fx::STICKY_DICTIONARY_BYTES];
    let mut packed = vec![0; fx::COMPRESSED_BYTES];
    let mut decoded = vec![0; fx::STICKY_DECODED_BYTES];
    let mut player = fx::Player::open(fx::SliceReader(STICKY), &mut dictionary).unwrap();
    for &tag in ORDER {
        let cell = usize::from(if tag < 32 { tag } else { tag - 32 });
        let (r, c) = (cell / 5, cell % 5);
        if tag >= 32 {
            if let Some(frame) = app.sticky_clocks.frame(r, c) {
                player
                    .decode(frame as usize, &mut packed, &mut decoded)
                    .unwrap()
                    .draw(
                        &mut expected[..],
                        W,
                        W,
                        fx::runtime_sticky_origin(c as u8, r as u8).unwrap(),
                        fx::Rect {
                            left: 0,
                            top: 0,
                            right: W as i32,
                            bottom: W as i32,
                        },
                        255,
                    );
                continue;
            }
        }
        let symbol = if tag < 32 {
            app.game.grid[r][c]
        } else {
            wanted_round::game::WILD
        };
        Canvas {
            pixels: &mut expected,
            data: BASE_DATA,
            sprites: None,
        }
        .image(
            5 + symbol as usize,
            render::REEL_X + c as i32 * render::REEL_PITCH_X + render::STATIC_DX,
            render::REEL_Y + r as i32 * render::REEL_PITCH_Y + render::STATIC_DY,
            64,
            64,
        );
    }
    for y in fy..fy + fh {
        for x in fx..fx + fw {
            if (x - 233) * (x - 233) + (y - 233) * (y - 233) > 233 * 233 {
                expected[y as usize * W + x as usize] = 0;
            }
        }
    }

    assert_eq!(first, expected);
    assert_eq!(assets.errors, 0);
    assert!(compact_status.good(), "{:?}", compact_status.error());
}
#[test]
fn audio_polling_between_staggered_and_pending_cells_preserves_pixels_and_clocks() {
    let compact_status = Status::new();
    let compact = support::compact(BackgroundMode::Train, &compact_status);
    use wanted_round::{
        game::Mode,
        render::Canvas,
        sticky_presentation::{StickyClocks, StickySnapshot},
        win_presentation::TileClock,
    };
    let mut app = sticky_app();
    app.game.sticky = (1 << 25) - 1;
    let cells = core::array::from_fn(|i| {
        let mut clock = TileClock::new(25, 30, true, 0.).unwrap();
        clock.advance((i as f64 + 0.5) / 30.).unwrap();
        Some(clock.snapshot())
    });
    app.sticky_clocks = StickyClocks::restore(StickySnapshot {
        mode: Mode::Train,
        mask: app.game.sticky,
        cells,
    })
    .unwrap();
    // Add a source-delay cell alongside the independently staggered playback.
    let mut snapshot = app.sticky_clocks.snapshot();
    snapshot.cells[23] = Some(TileClock::new(25, 30, true, 0.1).unwrap().snapshot());
    app.sticky_clocks = StickyClocks::restore(snapshot).unwrap();
    assert!(app.sticky_clocks.frame(4, 3).is_none());
    let saved = wanted_round::save::encode(&app);
    for optional_pack in [true, false] {
        let flash = FlashStorage::original();
        let mut arena = Arena::new();
        let mut assets = win_assets::try_open(&flash, arena.data()).unwrap();
        let mut expected = frame();
        let mut actual = frame();
        for (pixels, polled) in [(&mut expected, false), (&mut actual, true)] {
            let mut polls = 0;
            let mut poll = || polls += 1;
            {
                let mut view = reel_effects::Frame::new(
                    optional_pack.then_some(&mut assets),
                    &app,
                    compact,
                    None,
                );
                if polled {
                    view = view.with_poll(&mut poll);
                }
                Canvas {
                    pixels,
                    data: compact,
                    sprites: None,
                }
                .draw_reels_layers_with_effects(&app, 700, 0, None, &mut view);
            }
            assert_eq!(polls, if polled { 25 } else { 0 });
            assert_eq!(wanted_round::save::encode(&app), saved);
        }
        assert_eq!(actual, expected, "pack available={optional_pack}");
        assert_eq!(assets.errors, 0);
    }
    assert!(compact_status.good(), "{:?}", compact_status.error());
}
#[test]
fn missing_and_corrupt_optional_effects_preserve_the_static_wild_in_the_complete_grid() {
    let compact_status = Status::new();
    let compact = support::compact(BackgroundMode::Train, &compact_status);
    use wanted_round::render::Canvas;
    let mut app = sticky_app();
    app.game.sticky = 1;
    app.sticky_clocks
        .sync(1, wanted_round::game::Mode::Train)
        .unwrap();
    let mut expected = frame();
    Canvas {
        pixels: &mut expected,
        data: BASE_DATA,
        sprites: None,
    }
    .draw_reels(&app, 700);
    let mut missing = frame();
    let mut view = reel_effects::Frame::new(None, &app, compact, None);
    Canvas {
        pixels: &mut missing,
        data: compact,
        sprites: None,
    }
    .draw_reels_layers_with_effects(&app, 700, 0, None, &mut view);
    assert_eq!(missing, expected);
    let flash = FlashStorage::original();
    let mut arena = Arena::new();
    let mut assets = win_assets::try_open(&flash, arena.data()).unwrap();
    let index = app.sticky_clocks.frame(0, 0).unwrap() as usize;
    let at = 64 + index * 12;
    let start = u32::from_le_bytes(STICKY[at..at + 4].try_into().unwrap()) as usize;
    let len = u32::from_le_bytes(STICKY[at + 4..at + 8].try_into().unwrap()) as usize;
    flash.borrow_mut().sticky[start..start + len].fill(0);
    let mut corrupt = frame();
    let mut view = reel_effects::Frame::new(Some(&mut assets), &app, compact, None);
    Canvas {
        pixels: &mut corrupt,
        data: compact,
        sprites: None,
    }
    .draw_reels_layers_with_effects(&app, 700, 0, None, &mut view);
    assert_eq!(corrupt, expected);
    assert_eq!(assets.errors, 1);
    assert!(compact_status.good(), "{:?}", compact_status.error());
}

#[test]
fn result_fade_keeps_native_sticky_foreground_opacity_order_and_engine_clocks(){
 use wanted_round::{game::Phase,render::{self,Canvas,ReelEffects}};
 let flash=FlashStorage::original();let mut arena=Arena::new();let mut native=win_assets::try_open(&flash,arena.data()).unwrap();
 let mut app=sticky_app();app.game.phase=Phase::Summary;app.game.since=0;
 let before=wanted_round::save::encode(&app);let clocks=app.sticky_clocks.compact_snapshot();
 let mut dictionary=vec![0;fx::STICKY_DICTIONARY_BYTES];let mut packed=vec![0;fx::COMPRESSED_BYTES];let mut decoded=vec![0;fx::STICKY_DECODED_BYTES];let mut player=fx::Player::open(fx::SliceReader(STICKY),&mut dictionary).unwrap();
 for opacity in[255,128,1,0]{
  let mut actual=frame();actual.fill(0x39e7);let mut expected=actual.clone();
  reel_effects::Frame::new(Some(&mut native),&app,BASE_DATA,None).after_symbols(&mut actual,&app.game,opacity);
  for cell in(0..25).rev(){if app.sticky_clocks.mask()&(1<<cell)==0{continue}let(r,c)=(cell/5,cell%5);
   if let Some(f)=app.sticky_clocks.frame(r,c){player.decode(f as usize,&mut packed,&mut decoded).unwrap().draw(&mut expected[..],W,W,fx::runtime_sticky_origin(c as u8,r as u8).unwrap(),fx::Rect{left:0,top:0,right:W as i32,bottom:W as i32},opacity);}
   else{Canvas{pixels:&mut expected,data:BASE_DATA,sprites:None}.sprite_clipped_alpha(5+wanted_round::game::WILD as usize,render::REEL_X+c as i32*render::REEL_PITCH_X+render::STATIC_DX,render::REEL_Y+r as i32*render::REEL_PITCH_Y+render::STATIC_DY,64,64,(0,0,W as i32,W as i32),opacity);}
  }
  assert_eq!(actual,expected,"sticky result opacity{opacity}");assert_eq!(wanted_round::save::encode(&app),before);assert_eq!(app.sticky_clocks.compact_snapshot(),clocks);
 }
 assert_eq!(native.errors,0);
}

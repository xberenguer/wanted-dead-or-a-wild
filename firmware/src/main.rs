#![no_std]
#![no_main]
mod buttons;
mod extra_audio;
mod pack_strip;
mod panel;
mod panel_worker;
mod power;
mod round_panel_layout;
mod speaker;
mod store;
mod te_probe;
mod vs_assets;
// Source-preparation for v0.2.5. Playback is enabled only after choreography,
// upper-flash installation and device performance checks are integrated.
#[allow(dead_code)]
mod win_assets;
use core::cell::RefCell;
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    dma_rx_buffer, dma_tx_buffer,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    i2c::master::{Config as I2cConfig, I2c},
    i2s::master::{BitOrder, Channels, DataFormat, Endianness, I2s, Polarity, TdmConfig, WsWidth},
    psram::{Psram, PsramConfig, PsramMode, PsramSize, SpiRamFreq},
    spi::{
        self,
        master::{Config as SpiConfig, Spi},
    },
    system::{CpuControl, Stack},
    time::{Instant, Rate},
    usb::usb_serial_jtag::UsbSerialJtag,
};
use esp_storage::FlashStorage;
use wanted_round::{
    app::App,
    assets::ASSET_BYTES,
    render::{Canvas, PIXELS},
};
esp_bootloader_esp_idf::esp_app_desc!();
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    esp_println::println!("WANTED PANIC {info}");
    loop {
        core::hint::spin_loop()
    }
}
fn ms() -> u32 {
    Instant::now().duration_since_epoch().as_millis() as u32
}
#[repr(align(4))]
struct Scratch([u8; 4096]);
#[repr(align(4))]
struct SpriteBytes([u8; 17 * 64 * 64 * 2]);
static mut SPRITES: SpriteBytes = SpriteBytes([0; 17 * 64 * 64 * 2]);
static mut PANEL_STACK: Stack<16384> = Stack::new();
#[esp_hal::main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_println::println!("WANTED Rust boot {}", env!("CARGO_PKG_VERSION"));
    let left = Input::new(p.GPIO3, InputConfig::default());
    let right = Input::new(p.GPIO0, InputConfig::default().with_pull(Pull::Up));
    let _touch = Output::new(p.GPIO2, Level::Low, OutputConfig::default());
    let amp = Output::new(p.GPIO46, Level::Low, OutputConfig::default());
    let bus = I2c::new(
        p.I2C0,
        I2cConfig::default().with_frequency(Rate::from_khz(100)),
    )
    .unwrap()
    .with_sda(p.GPIO15)
    .with_scl(p.GPIO14);
    let mut power = power::Power::new(bus, amp);
    let memory = Psram::new(
        p.PSRAM,
        PsramConfig {
            mode: PsramMode::OctalSpi,
            size: PsramSize::Size(8 * 1024 * 1024),
            ram_frequency: SpiRamFreq::Freq80m,
            ..PsramConfig::default()
        },
    );
    let (ptr, len) = memory.raw_parts();
    assert!(len > ASSET_BYTES + PIXELS * 6 + 63);
    let mut flash = FlashStorage::new(p.FLASH).multicore_auto_park();
    let mut scratch = Scratch([0; 4096]);
    // Only owned, disjoint PSRAM ranges are exposed as slices. Flash reads use
    // internal SRAM staging because ROM operations temporarily disable caches.
    let assets = unsafe { core::slice::from_raw_parts_mut(ptr, ASSET_BYTES) };
    for (i, chunk) in assets.chunks_mut(4096).enumerate() {
        let n = chunk.len();
        flash
            .read_nor(0x800000 + (i * 4096) as u32, &mut scratch.0[..n])
            .expect("asset flash read");
        chunk.copy_from_slice(&scratch.0[..n]);
    }
    assert_eq!(&assets[..8], b"WANTED01");
    let assets: &'static [u8] = assets;
    // A single owner initializes this internal-SRAM cache before rendering.
    // The cached reference is immutable for the rest of the program lifetime.
    let sprites = unsafe { &mut (*core::ptr::addr_of_mut!(SPRITES)).0 };
    let start = wanted_round::assets::IMAGES[5].offset;
    assert_eq!(
        wanted_round::assets::IMAGES[21].offset + 64 * 64 * 2 - start,
        sprites.len()
    );
    let sprite_len = sprites.len();
    sprites.copy_from_slice(&assets[start..start + sprite_len]);
    let sprites: &'static [u8] = sprites;
    let offset = (ASSET_BYTES + 63) & !63;
    // Three disjoint aligned PSRAM arrays: two zero-copy exchange slots and
    // a separate USB snapshot. No framebuffer reference escapes its ownership
    // guard, and the snapshot is never consumed by the panel worker.
    let mut frames_pool = unsafe {
        let first = ptr.add(offset).cast::<[u16; PIXELS]>();
        let second = ptr.add(offset + PIXELS * 2).cast::<[u16; PIXELS]>();
        core::ptr::write_bytes(first, 0, 1);
        core::ptr::write_bytes(second, 0, 1);
        panel_worker::FramePool::new(first, second)
    };
    let snapshot = unsafe {
        let f = ptr.add(offset + PIXELS * 4).cast::<[u16; PIXELS]>();
        core::ptr::write_bytes(f, 0, 1);
        &mut *f
    };
    let spi = Spi::new(
        p.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_mhz(80))
            .with_mode(spi::Mode::_0),
    )
    .unwrap()
    .with_sck(p.GPIO38)
    .with_sio0(p.GPIO4)
    .with_sio1(p.GPIO5)
    .with_sio2(p.GPIO6)
    .with_sio3(p.GPIO7)
    .with_cs(p.GPIO12)
    .with_dma(p.DMA_CH0)
    .with_buffers(dma_rx_buffer!(4).unwrap(), dma_tx_buffer!(64).unwrap());
    let mut reset = Output::new(p.GPIO1, Level::High, OutputConfig::default());
    let mut panel = panel::Panel::new(
        spi,
        dma_tx_buffer!(4096).unwrap(),
        dma_tx_buffer!(4096).unwrap(),
        &mut reset,
    );
    panel.set_brightness(150);
    // One bounded startup diagnostic, before I2S and core1 exist. The hardware
    // amplifier stays low; no saved state, gain, refresh, or transfer sync changes.
    power.amplifier(false);
    let te_report = {
        let te = Input::new(p.GPIO13, InputConfig::default().with_pull(Pull::None));
        panel.set_brightness(0);
        // Snapshot is a separate zero-initialized PSRAM canvas. This completes
        // GRAM initialization and DISPON while the screen remains black.
        panel.present(snapshot, false, || {});
        // Measure under the original startup brightness profile; GRAM is all
        // black, so the diagnostic still has no visible image or light flash.
        panel.set_brightness(150);
        esp_println::println!(
            "WANTED TE begin gpio=13 target_periods={} warmup_cycles={} timeout_us={} amp_muted=true",
            te_probe::TARGET_PERIODS,
            te_probe::WARMUP_CYCLES,
            te_probe::TIMEOUT_US
        );
        panel.set_tear_output(true);
        let report = te_probe::measure(
            || te.is_high(),
            || Instant::now().duration_since_epoch().as_micros(),
        );
        // Cleanup applies on successful capture AND timeout. No TE wait or
        // changed scan direction/refresh profile survives into the game.
        panel.set_tear_output(false);
        panel.set_brightness(150);
        report
    };
    let te_period = te_report.period_stats();
    let te_high = te_report.high_stats();
    let te_low = te_report.low_stats();
    esp_println::println!(
        "WANTED TE samples={} timeout={} elapsed_us={} initial_high={} final_high={} rises={} falls={} warmup={} rejected={} max_poll_gap_us={} period_min_us={} period_avg_us={} period_max_us={} high_min_us={} high_avg_us={} high_max_us={} low_min_us={} low_avg_us={} low_max_us={} te_hz_milli={} amp_muted=true te_off_sent=true",
        te_report.samples,
        te_report.timed_out,
        te_report.elapsed_us,
        te_report.initial_high,
        te_report.final_high,
        te_report.rising_edges,
        te_report.falling_edges,
        te_report.discarded_warmup,
        te_report.rejected_cycles,
        te_report.max_poll_gap_us,
        te_period.min,
        te_period.average,
        te_period.max,
        te_high.min,
        te_high.average,
        te_high.max,
        te_low.min,
        te_low.average,
        te_low.max,
        if te_period.average > 0 {
            1_000_000_000u64 / u64::from(te_period.average)
        } else {
            0
        }
    );
    esp_println::println!(
        "WANTED TE periods_us={:?}",
        &te_report.period_us[..te_report.samples]
    );
    esp_println::println!(
        "WANTED TE highs_us={:?}",
        &te_report.high_us[..te_report.samples]
    );
    let config = TdmConfig::new_tdm_philips()
        .with_sample_rate(Rate::from_hz(22050))
        .with_data_format(DataFormat::Data16Channel16)
        .with_channels(Channels::new(2, 0b11, None))
        .with_ws_width(WsWidth::Bits(16))
        .with_ws_polarity(Polarity::ActiveLow)
        .with_msb_shift(true)
        .with_endianness(Endianness::LittleEndian)
        .with_bit_order(BitOrder::MsbFirst);
    let i2s = I2s::new(p.I2S0, p.DMA_CH1, config)
        .unwrap()
        .with_mclk(p.GPIO16);
    let tx = i2s
        .i2s_tx
        .with_bclk(p.GPIO9)
        .with_ws(p.GPIO45)
        .with_dout(p.GPIO8)
        .build();
    let mut sound = speaker::Speaker::new(tx, assets);
    sound.set_extra_clips(extra_audio::EXTRA_CLIPS);
    power.amplifier(true);
    let mut usb = UsbSerialJtag::new(p.USB_DEVICE);
    let rng = esp_hal::rng::Rng::new();
    let mut app = App::new(((rng.random() as u64) << 32) | rng.random() as u64);
    let (mut store, saved) = store::Store::new(&mut flash, ms());
    if let Some(saved) = saved {
        app = saved;
    }
    let flash = RefCell::new(flash);
    let vs_offset = (offset + PIXELS * 6 + 63) & !63;
    assert!(vs_offset + vs_assets::MEMORY_BYTES <= len);
    let vs_arena =
        unsafe { core::slice::from_raw_parts_mut(ptr.add(vs_offset), vs_assets::MEMORY_BYTES) };
    let mut vs = vs_assets::open(&flash, vs_arena).expect("VS assets/header/decoder");
    // Loading/validating streamed assets is startup work, not authored playback.
    // Resume the saved progress only once its renderer is available.
    let resume_now = ms();
    app.game.since = resume_now;
    app.game.duels.clock_ms = resume_now;
    esp_println::println!(
        "WANTED VS ready body_bytes={} psram_arena={} spare_psram={} source_frames=164 clips=10",
        vs_assets::BODY_BYTES,
        vs_assets::MEMORY_BYTES,
        len - vs_offset - vs_assets::MEMORY_BYTES
    );
    app.volume = app.volume.min(10);
    let mut buttons = buttons::Buttons::new();
    let mut dirty = true;
    let mut lastframe = 0;
    let mut frames = 0u32;
    let mut frame_at = None;
    let mut next_status = 0;
    let mut last_scene: [Option<(
        wanted_round::app::Screen,
        wanted_round::game::Mode,
        wanted_round::game::Phase,
        u32,
    )>; 2] = [None, None];
    let mut message_visible = [false; 2];
    let mut last_saved = [0u8; wanted_round::save::SIZE];
    let mut save_pending = false;
    let mut save_retry_at = 0u32;
    // The blocking SPI2/DMA0 driver is moved exclusively to core1. Main keeps
    // I2S/DMA1, rendering, controls and USB on core0. The guard remains alive
    // for the lifetime of this non-returning function.
    let mut cpu_control = CpuControl::new(p.CPU_CTRL);
    let _panel_core = cpu_control
        .start_app_core(
            unsafe { &mut *core::ptr::addr_of_mut!(PANEL_STACK) },
            move || panel_worker::run(panel),
        )
        .expect("panel core1 start");
    let mut render_us = 0;
    let mut previous_frame_us = 0u64;
    let mut motion_sum_us = 0u64;
    let mut motion_intervals = 0u32;
    let mut motion_worst_us = 0u64;
    esp_println::println!(
        "WANTED ready codec={} assets={} Rust=bare-metal controls=right-menu,left-spin,hold-left-auto",
        power.codec,
        ASSET_BYTES
    );
    loop {
        let now = ms();
        let down = [left.is_high(), right.is_low()];
        for event in buttons.update(down, now).into_iter().flatten() {
            match event {
                buttons::Event::LeftTap => app.large_button(false, now),
                buttons::Event::LeftHold => app.large_button(true, now),
                buttons::Event::RightTap => app.small_button(false, now),
                buttons::Event::RightHold => app.small_button(true, now),
                buttons::Event::Reset => esp_hal::system::software_reset(),
            }
            dirty = true;
        }
        if frame_at.is_none() {
            for _ in 0..16 {
                let Ok(c) = usb.read_byte() else { break };
                match c {
                    b's' | b' ' => {
                        app.large_button(false, now);
                        dirty = true
                    }
                    b'l' => {
                        app.small_button(false, now);
                        dirty = true
                    }
                    b'L' | b'h' => {
                        app.small_button(true, now);
                        dirty = true
                    }
                    b'R' | b'b' => {
                        app.large_button(true, now);
                        dirty = true
                    }
                    b'a' => {
                        app.screen = wanted_round::app::Screen::Game;
                        app.start_autoplay(6);
                        dirty = true;
                    }
                    b'z' => {
                        app.stop_autoplay();
                        dirty = true;
                    }
                    b'4' => {
                        // Read-only diagnostic: compare a low page and the known
                        // WANTED01 payload left above16MB by the first install.
                        frames_pool.wait_idle(|| sound.pump());
                        let mut low = [0u8; 16];
                        let mut high = [0u8; 16];
                        let lo = flash.borrow_mut().read_encrypted(0x290000, &mut low);
                        let hi = flash.borrow_mut().read_encrypted(0x1290000, &mut high);
                        esp_println::println!(
                            "WANTED FLASH32 low_result={:?} low={:02x?} high_result={:?} high={:02x?}",
                            lo,
                            low,
                            hi,
                            high
                        );
                    }
                    b'm' => {
                        app.volume = 0;
                        app.sound = false;
                        app.music = false;
                        dirty = true;
                    }
                    b'v' => {
                        app.volume = 10;
                        dirty = true;
                    }
                    b'-' => {
                        app.volume = app.volume.saturating_sub(2);
                        dirty = true;
                    }
                    b'+' => {
                        app.volume = app.volume.saturating_add(2).min(100);
                        dirty = true;
                    }
                    b'?' => next_status = 0,
                    b'J' | b'K' => {
                        // USB-only deterministic QA result. Never used by the
                        // outcome generator, physical controls or autoplay.
                        app.stop_autoplay();
                        if app.game.phase == wanted_round::game::Phase::Ready
                            && app.screen == wanted_round::app::Screen::Game
                            && app.game.spin(now)
                        {
                            app.game.grid = [[1, 2, 3, 4, 5]; 5];
                            app.game.grid[0] = [1; 5];
                            if c == b'K' {
                                for column in 0..5 {
                                    app.game.grid[(column + 1) % 5][column] =
                                        wanted_round::game::VS;
                                }
                            } else {
                                app.game.grid[2][2] = wanted_round::game::VS;
                            }
                            dirty = true;
                        }
                    }
                    b'f' => {
                        frames_pool.snapshot(snapshot);
                        let _ = usb.write(b"WANTED_FRAME 466 466 RGB565LE\n");
                        frame_at = Some(0usize);
                    }
                    _ => {}
                }
            }
        }
        dirty |= app.tick(now);
        if dirty || (save_pending && now.wrapping_sub(save_retry_at) >= 2000) {
            let saved = wanted_round::save::encode(&app);
            if !wanted_round::save::same_checkpoint(&saved, &last_saved)
                && (!save_pending || now.wrapping_sub(save_retry_at) >= 2000)
            {
                // Never park core1 in the middle of an SDK lock. Drain panel
                // jobs first; documented auto-park keeps the idle core from
                // fetching flash/PSRAM while ROM erases/programs the journal.
                frames_pool.wait_idle(|| sound.pump());
                sound.pump();
                let stored = store.update(&mut flash.borrow_mut(), &app);
                sound.pump();
                if stored {
                    last_saved = saved;
                    save_pending = false;
                } else {
                    save_pending = true;
                    save_retry_at = now;
                }
            }
        }
        sound.mode(app.game.mode);
        sound.phase(app.game.phase);
        sound.sound = app.sound;
        sound.music_on = app.music;
        sound.volume = app.volume;
        while let Some(c) = app.game.take_cue() {
            sound.cue(c)
        }
        sound.pump();
        let animated = app.screen == wanted_round::app::Screen::Game
            && matches!(
                app.game.phase,
                wanted_round::game::Phase::Spin
                    | wanted_round::game::Phase::Duel
                    | wanted_round::game::Phase::Award
            );
        let scene = (app.screen, app.game.mode, app.game.phase, app.game.since);
        let visible = now < app.message_until;
        dirty |= message_visible.iter().any(|&v| v != visible);
        // Each canvas retains its own caps. Prime both buffers on a scene
        // transition, even when the app becomes idle after the first frame.
        let needs_prime = last_scene.iter().any(|&p| p != Some(scene));
        if (dirty || animated || needs_prime) && now.wrapping_sub(lastframe) >= 25 {
            if let Some(mut frame) = frames_pool.acquire() {
                let index = frame.index();
                let start = Instant::now();
                let frame_us = start.duration_since_epoch().as_micros();
                let partial = animated
                    && last_scene[index] == Some(scene)
                    && !visible
                    && !message_visible[index];
                if partial && previous_frame_us != 0 {
                    let gap = frame_us - previous_frame_us;
                    motion_sum_us += gap;
                    motion_intervals += 1;
                    motion_worst_us = motion_worst_us.max(gap);
                }
                previous_frame_us = frame_us;
                let same_game = scene.0 == wanted_round::app::Screen::Game
                    && last_scene[index].is_some_and(|p| p.0 == scene.0 && p.1 == scene.1)
                    && !visible
                    && !message_visible[index];
                let occluded = if partial {
                    vs.occluded_symbols(&app.game, sprites)
                } else {
                    0
                };
                let uncovered = if partial {
                    vs.background_rows(&app.game)
                } else {
                    None
                };
                {
                    let mut canvas = Canvas {
                        pixels: frame.pixels(),
                        data: assets,
                        sprites: Some(sprites),
                    };
                    if partial {
                        canvas.draw_reels_layers(&app, now, occluded, uncovered)
                    } else if same_game {
                        canvas.draw_game(&app, now)
                    } else {
                        canvas.draw(&app, now)
                    }
                }
                if app.screen == wanted_round::app::Screen::Game {
                    let _ = vs.draw_profiled(&app.game, now, frame.pixels(), || {
                        Instant::now().duration_since_epoch().as_micros()
                    });
                }
                render_us = start.elapsed().as_micros();
                sound.pump();
                let update = if partial {
                    if app.game.phase == wanted_round::game::Phase::Duel {
                        panel_worker::Update::ReelsVs
                    } else {
                        panel_worker::Update::Reels
                    }
                } else if same_game {
                    panel_worker::Update::Game {
                        bonus_header: matches!(
                            app.game.mode,
                            wanted_round::game::Mode::Collect | wanted_round::game::Mode::Showdown
                        ),
                    }
                } else {
                    panel_worker::Update::Full
                };
                // Release transfers ownership of this exact completed canvas;
                // core0 can immediately render into the other free slot.
                frame.submit(update, app.brightness);
                lastframe = now;
                frames += 1;
                dirty = false;
                last_scene[index] = Some(scene);
                message_visible[index] = visible;
                let elapsed = start.elapsed().as_millis();
                if elapsed > 100 && frame_at.is_none() {
                    esp_println::println!("WANTED slow render {elapsed}ms");
                }
            }
        }
        let (panel_frames, panel_push_us) = panel_worker::metrics();
        let push_us = panel_push_us as u64;
        let (panel_motion_count, panel_motion_avg_us, panel_motion_worst_us) =
            panel_worker::cadence();
        let (vs_count, vs_avg_us, vs_worst_us) = panel_worker::vs_cadence();
        if let Some(at) = frame_at {
            let mut at = at;
            for _ in 0..1024 {
                if at >= PIXELS * 2 {
                    frame_at = None;
                    break;
                }
                let p = snapshot[at / 2];
                let b = if at % 2 == 0 { p as u8 } else { (p >> 8) as u8 };
                if usb.write_byte_nb(b).is_err() {
                    break;
                }
                at += 1;
                frame_at = Some(at);
            }
            sound.pump();
        }
        if now.wrapping_sub(next_status) > 3000 && frame_at.is_none() {
            esp_println::println!(
                "WANTED ms={} frames={} mode={:?} phase={:?} credits={} bet={} win={} remaining={} wilds={} mult={} audio_samples={} underruns={} codec={} volume={} sound={} music={} screen={:?} selected={} auto={} render_us={} push_us={} motion_frames={} motion_avg_us={} motion_worst_us={} panel_frames={} panel_motion_count={} panel_motion_avg_us={} panel_motion_worst_us={} vs_count={} vs_completed={} vs_source_us={} vs_rate={} vs_frames={} vs_errors={} store_writes={} vs_panel_count={} vs_panel_avg_us={} vs_panel_worst_us={} turbo={} vs_body_us={} vs_numeric_us={} vs_select_us={} vs_numeric_pixels={} pipeline=dual-core Rust",
                now,
                frames,
                app.game.mode,
                app.game.phase,
                app.game.credits,
                app.game.bet(),
                app.game.last_win,
                app.game.remaining,
                app.game.collected,
                app.game.multiplier,
                sound.samples,
                sound.underruns,
                power.codec,
                app.volume,
                app.sound,
                app.music,
                app.screen,
                app.selected,
                app.auto,
                render_us,
                push_us,
                motion_intervals,
                if motion_intervals > 0 {
                    motion_sum_us / motion_intervals as u64
                } else {
                    0
                },
                motion_worst_us,
                panel_frames,
                panel_motion_count,
                panel_motion_avg_us,
                panel_motion_worst_us,
                app.game.duels.count,
                app.game.duels.completed,
                app.game.duels.source_us,
                app.game.duels.rate,
                vs.frames,
                vs.errors,
                store.writes,
                vs_count,
                vs_avg_us,
                vs_worst_us,
                app.game.turbo,
                vs.body_us,
                vs.numeric_us,
                vs.select_us,
                vs.numeric_pixels
            );
            next_status = now;
        }
        Delay::new().delay_millis(1);
    }
}

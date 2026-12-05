#![no_std]
#![cfg_attr(target_arch = "xtensa", feature(optimize_attribute))]
#![no_main]
mod asset_source;
mod boot_capture;
mod boot_identity;
mod buttons;
#[allow(dead_code)]
mod countup_fonts;
mod extra_audio;
mod frame_dump;
mod outcome_entropy;
mod pack_strip;
mod panel;
mod panel_worker;
mod power;
mod reel_effects;
mod reel_owner;
mod round_panel_layout;
mod runtime_metrics;
mod speaker;
mod store;
mod te_probe;
mod vs_assets;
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
    asset_bank::{self, ResidentBank, SourceOffset},
    asset_view::{
        AudioAssets, AudioSettings, BuyAssets, CompactAssets, IntroAssets, Status, scene_background,
    },
    assets::ASSET_BYTES,
    background::{ACTIVE_565_BYTES, Original565Cache},
    crypto_outcomes::{ContextStorage, EntropySlot, controller::Controller},
    preferences::{DurablePreferences, Error as PreferenceError, Update as PreferenceUpdate},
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
    // Capture mapped identity before PSRAM or temporary cache mappings.
    let mut flash = FlashStorage::new(p.FLASH).multicore_auto_park();
    let boot_facts = boot_capture::capture_flash_xip_before_psram(&mut flash);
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
    let resident_bytes = asset_bank::LOAD_BYTES
        + wanted_round::feature_art::PACK_BYTES
        + wanted_round::feature_intro::PACK_BYTES;
    assert!(len > resident_bytes + PIXELS * 4 + 63);
    let (mut store, saved) = store::Store::new(&mut flash, ms());
    let offset = (resident_bytes + 63) & !63;
    // Two disjoint zero-copy exchange slots. USB pins one completed immutable
    // slot while the other continues rendering; no third framebuffer is needed.
    let first = unsafe { ptr.add(offset).cast::<[u16; PIXELS]>() };
    let second = unsafe { ptr.add(offset + PIXELS * 2).cast::<[u16; PIXELS]>() };
    unsafe {
        core::ptr::write_bytes(first, 0, 1);
        core::ptr::write_bytes(second, 0, 1);
    }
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
        // This temporary read occurs BEFORE the pool claims either allocation.
        // It completes GRAM initialization/DISPON while the screen stays black.
        panel.present(unsafe { &*first }, false, || {});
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
    // Early exclusive ownership: no pool, core1, I2S or amplifier exists yet.
    // Both complete framebuffer transfers finish before the next ROM read.
    let loading_frame = unsafe { &mut *first };
    wanted_round::startup::draw_loader(loading_frame, || {}).expect("embedded original loader");
    panel.set_brightness(saved.as_ref().map_or(150, |a| a.brightness));
    let loader_wait = wanted_round::startup::SHOW_AFTER_MS.saturating_sub(ms());
    if loader_wait != 0 {
        Delay::new().delay_millis(loader_wait);
    }
    panel.present(loading_frame, false, || {});
    let loading_started = ms();
    let loading_total = asset_bank::FILE_BYTES
        + wanted_round::feature_art::PACK_BYTES
        + wanted_round::feature_intro::PACK_BYTES;
    let mut loading_last = 0;
    let mut loading_progress = |complete: usize| {
        // At most 32 source-bar updates over the real bulk asset copy.
        if complete < loading_total && complete.saturating_sub(loading_last) < loading_total / 32 {
            return;
        }
        wanted_round::startup::progress(loading_frame, complete, loading_total);
        let (x, y, w, h) = wanted_round::startup::PROGRESS_RECT;
        panel.present_logical_rect(loading_frame, false, x, y, w, h, || {});
        loading_last = complete;
    };
    let mut scratch = Scratch([0; 4096]);
    // Only owned, disjoint PSRAM ranges are exposed as slices. Flash reads use
    // internal SRAM staging because ROM operations temporarily disable caches.
    let resident = unsafe { core::slice::from_raw_parts_mut(ptr, resident_bytes) };
    let (base_memory, art_memory) = resident.split_at_mut(asset_bank::LOAD_BYTES);
    let mut base_complete = 0;
    let bank: ResidentBank<'static> = ResidentBank::load(
        &mut asset_source::BootSource { flash: &mut flash },
        base_memory,
        &mut scratch.0,
        || {
            base_complete = (base_complete + 4096).min(asset_bank::FILE_BYTES);
            loading_progress(base_complete);
        },
    )
    .expect("unchanged WANTED01 full-file/header/CRC");
    let (buy_data, intro_data) = art_memory.split_at_mut(wanted_round::feature_art::PACK_BYTES);
    let mut buy_ok = flash
        .read_cached_4b_sram(
            wanted_round::feature_art::FLASH_OFFSET,
            &mut scratch.0[..80],
        )
        .is_ok()
        && scratch.0[..80] == wanted_round::feature_art::EXPECTED_HEADER[..];
    if buy_ok {
        for (i, chunk) in buy_data.chunks_mut(4096).enumerate() {
            let n = chunk.len();
            if flash
                .read_cached_4b_sram(
                    wanted_round::feature_art::FLASH_OFFSET + (i * 4096) as u32,
                    &mut scratch.0[..n],
                )
                .is_err()
            {
                buy_ok = false;
                break;
            }
            chunk.copy_from_slice(&scratch.0[..n]);
            loading_progress(asset_bank::FILE_BYTES + i * 4096 + n);
        }
        buy_ok &= wanted_round::feature_art::Pack::open(buy_data).is_ok();
    }
    if !buy_ok {
        buy_data.fill(0);
    }
    esp_println::println!("WANTED BUY ready={} bytes={}", buy_ok, buy_data.len());

    let mut intro_ok = flash
        .read_cached_4b_sram(
            wanted_round::feature_intro::FLASH_OFFSET,
            &mut scratch.0[..64],
        )
        .is_ok()
        && scratch.0[..64] == wanted_round::feature_intro::EXPECTED_HEADER[..];
    if intro_ok {
        for (i, chunk) in intro_data.chunks_mut(4096).enumerate() {
            let n = chunk.len();
            // The final source block has an unaligned byte length. The
            // reversible cache reader handles that tail without a ROM4-byte
            // read-alignment error or reading into a different allocation.
            if flash
                .read_cached_4b_sram(
                    wanted_round::feature_intro::FLASH_OFFSET + (i * 4096) as u32,
                    &mut scratch.0[..n],
                )
                .is_err()
            {
                intro_ok = false;
                break;
            }
            chunk.copy_from_slice(&scratch.0[..n]);
            loading_progress(
                asset_bank::FILE_BYTES + wanted_round::feature_art::PACK_BYTES + i * 4096 + n,
            );
        }
        intro_ok &= wanted_round::feature_intro::Pack::open(intro_data).is_ok();
    }
    if !intro_ok {
        intro_data.fill(0);
    }
    esp_println::println!("WANTED INTRO ready={} bytes={}", intro_ok, intro_data.len());
    loading_progress(loading_total);
    drop(loading_progress);
    esp_println::println!(
        "WANTED LOADER source=1.75.1 complete_bytes={} total_bytes={} copy_ms={} amp_muted=true",
        loading_last,
        loading_total,
        ms().wrapping_sub(loading_started)
    );
    // Required source art is validated independently. Never expose a compact
    // byte slice to the old absolute-offset/host-length fallback wrappers.
    let buy_art: BuyAssets<'static> =
        BuyAssets::validate(buy_data, &mut || {}).expect("required original buy art");
    let intro_art: IntroAssets<'static> =
        IntroAssets::validate(intro_data, &mut || {}).expect("required original Duel intro");
    let asset_status = Status::new();
    let mut compact_frame_errors = 0u32;
    let mut compact_last_error = None;
    // A single owner initializes this internal-SRAM cache before rendering.
    // The cached reference is immutable for the rest of the program lifetime.
    let sprites = unsafe { &mut (*core::ptr::addr_of_mut!(SPRITES)).0 };
    let start = wanted_round::assets::IMAGES[5].offset;
    assert_eq!(
        wanted_round::assets::IMAGES[21].offset + 64 * 64 * 2 - start,
        sprites.len()
    );
    let sprite_len = sprites.len();
    sprites.copy_from_slice(
        bank.bytes(SourceOffset(start), sprite_len)
            .expect("retained source sprite span"),
    );
    let sprites: &'static [u8] = sprites;
    // All startup raw framebuffer references have expired. From this point on,
    // only pool draw/read/snapshot guards may access either allocation.
    let mut frames_pool = unsafe { panel_worker::FramePool::new(first, second) };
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
    // Cosmetic seed only: every gameplay draw comes from the injected service.
    let game_seed = (u64::from(ms()) << 32) ^ 0x7761_6e74_6564_0001;
    let mut outcome_context = ContextStorage::new();
    let mut outcome_source = EntropySlot::new(outcome_entropy::Source::new(p.RNG, p.ADC1, p.ADC2));
    // User policy: each boot starts a new, unfunded game. The existing journal
    // supplies preferences only; credits, rounds, bonuses and history reset.
    #[cfg(feature = "rng-self-test")]
    let primitive_check = {
        let before = Instant::now().duration_since_epoch().as_micros();
        let result = wanted_round::crypto_outcomes::primitive_self_test();
        esp_println::println!(
            "WANTED RNG primitive_self_test={:?} elapsed_us={}",
            result,
            Instant::now()
                .duration_since_epoch()
                .as_micros()
                .saturating_sub(before)
        );
        result
    };
    #[cfg(not(feature = "rng-self-test"))]
    let primitive_check: Result<(), wanted_round::crypto_outcomes::Fault> = Ok(());
    let (mut outcomes, mut app) = match primitive_check {
        Ok(()) => Controller::boot(
            &mut outcome_context,
            &mut outcome_source,
            game_seed,
            saved.as_ref(),
        ),
        Err(error) => Controller::failed_boot(error, game_seed, saved.as_ref()),
    };
    // Fresh boots use App's 10% default; saved levels, including mute, survive.
    // Apply that same preference before the speaker/amplifier are enabled.
    let audio =
        AudioAssets::compact(bank, extra_audio::EXTRA_CLIPS).expect("retained source audio spans");
    let audio_settings = AudioSettings {
        volume: app.volume,
        sound: app.sound,
        music: app.music,
    };
    let mut sound = speaker::Speaker::with_assets(tx, audio, audio_settings);
    power.amplifier(true);
    let mut usb = UsbSerialJtag::new(p.USB_DEVICE);
    esp_println::println!(
        "WANTED SESSION fresh=true preferences={} credits={} history={}",
        saved.is_some(),
        app.game.credits,
        app.game.history_at
    );
    // Printed before the first engine update for fresh-session restart QA.
    esp_println::println!(
        "WANTED FX restored mask={} active={} pending={} frame_center={} effect_dt_us={} compact={:02x?}",
        app.sticky_clocks.mask(),
        app.sticky_clocks.active_mask(),
        app.sticky_clocks.pending_mask(),
        app.sticky_clocks.frame(2, 2).unwrap_or(u16::MAX),
        (app.effect_timer.dt() * 1_000_000.) as u32,
        app.sticky_clocks.compact_snapshot()
    );
    let flash = RefCell::new(flash);
    let vs_offset = (offset + PIXELS * 4 + 63) & !63;
    assert!(vs_offset + vs_assets::MEMORY_BYTES <= len);
    let vs_arena =
        unsafe { core::slice::from_raw_parts_mut(ptr.add(vs_offset), vs_assets::MEMORY_BYTES) };
    let mut vs = vs_assets::open(&flash, vs_arena).expect("VS assets/header/decoder");
    let fx_offset = (vs_offset + vs_assets::MEMORY_BYTES + win_assets::ARENA_ALIGNMENT - 1)
        & !(win_assets::ARENA_ALIGNMENT - 1);
    assert!(fx_offset + win_assets::RESIDENT_MEMORY_BYTES <= len);
    let fx_arena = unsafe {
        core::slice::from_raw_parts_mut(ptr.add(fx_offset), win_assets::RESIDENT_MEMORY_BYTES)
    };
    let mut fx = win_assets::open_resident(&flash, fx_arena, || sound.pump());
    let bg_offset = (fx_offset + win_assets::RESIDENT_MEMORY_BYTES + 63) & !63;
    assert!(bg_offset + ACTIVE_565_BYTES <= len);
    let bg_arena = unsafe { core::slice::from_raw_parts_mut(ptr.add(bg_offset), ACTIVE_565_BYTES) };
    let reel_offset =
        (bg_offset + ACTIVE_565_BYTES + reel_owner::ALIGNMENT - 1) & !(reel_owner::ALIGNMENT - 1);
    let used_psram = reel_offset + reel_owner::MEMORY_BYTES;
    assert!(used_psram <= len);
    // Exclusive allocation beyond all immutable banks, exchange buffers,
    // VS/FX arenas and the active background. No aggregate is stack-created.
    let reel_memory = unsafe {
        &mut *ptr
            .add(reel_offset)
            .cast::<core::mem::MaybeUninit<reel_owner::Arena>>()
    };
    let mut background = Original565Cache::new(bg_arena).expect("active original background arena");
    let mut bg_reader = vs_assets::FlashReader {
        flash: &flash,
        base: 0x800000,
        bytes: asset_bank::FILE_BYTES as u32,
    };
    let initial_bg_load = Instant::now();
    background
        .load(
            &mut bg_reader,
            scene_background(&app),
            &mut scratch.0,
            || sound.pump(),
        )
        .expect("initial original background CRC");
    let mut bg_load_count = 1u32;
    let mut bg_load_errors = 0u32;
    let mut bg_load_total_us = initial_bg_load.elapsed().as_micros();
    let mut bg_load_worst_us = bg_load_total_us;
    esp_println::println!(
        "WANTED COMPACT file={} load={} background={} spare_psram={}",
        asset_bank::FILE_BYTES,
        asset_bank::LOAD_BYTES,
        ACTIVE_565_BYTES,
        len - used_psram
    );
    let _fonts = countup_fonts::open(&flash).expect("original countup fonts/header");
    esp_println::println!(
        "WANTED FONTS ready bytes={} scratch_sram={} atlas_psram=0",
        countup_fonts::FLASH_BYTES,
        wanted_round::countup_assets::SCRATCH_BYTES
    );
    if let Some(effects) = &fx {
        esp_println::println!(
            "WANTED FX ready arena={} spare_psram={} sticky_frames=25 line_rows={} resident={} warm_decodes={}",
            win_assets::RESIDENT_MEMORY_BYTES,
            len - used_psram,
            win_assets::LINE_ROW_SLOTS,
            effects.resident_ready(),
            effects.sticky_decodes
        );
    }
    // Loading/validating streamed assets is startup work, not authored playback.
    // Start game clocks only once the renderer is available.
    let resume_now = ms();
    app.game.since = resume_now;
    app.game.duels.clock_ms = resume_now;
    let registrations =
        core::array::from_fn::<_, 17, _>(|kind| wanted_round::reel_objects::Registration {
            kind: kind as u8,
            preallocate: 5,
        });
    sound.pump();
    let mut reels = match reel_owner::Owner::initialize(
        reel_memory,
        &app,
        resume_now,
        &registrations,
        wanted_round::reel_objects::Provenance::NativePolicy {
            sha256: reel_owner::POLICY_SHA256,
        },
    ) {
        Ok(owner) => Some(owner),
        Err(error) => {
            esp_println::println!(
                "WANTED REELS init failed {:?}; existing renderer retained",
                error
            );
            None
        }
    };
    sound.pump();
    esp_println::println!(
        "WANTED REELS ready={} arena={} objects={} spare_psram={}",
        reels.as_ref().is_some_and(|owner| owner.usable()),
        reel_owner::MEMORY_BYTES,
        reel_owner::OBJECTS,
        len - used_psram
    );
    if let Some(owner) = &reels {
        esp_println::println!(
            "WANTED TARGETS registered={} resources={} source_actor_consumers=named-update-only",
            owner.targets().registered_count(),
            core::mem::size_of::<reel_owner::Targets>()
        );
    }
    esp_println::println!(
        "WANTED VS ready body_bytes={} psram_arena={} spare_psram={} source_frames=164 clips=10",
        vs_assets::BODY_BYTES,
        vs_assets::MEMORY_BYTES,
        len - used_psram
    );
    let mut durable_preferences = DurablePreferences::new(&app, saved.as_ref())
        .expect("validated loaded/default preferences");
    let mut buttons = buttons::Buttons::new();
    let mut dirty = true;
    let mut lastframe = 0;
    let mut effect_update_at = resume_now;
    let mut frames = 0u32;
    let mut frame_at = None;
    let mut frame_header = frame_dump::Header::empty();
    let mut snapshot: Option<panel_worker::SnapshotGuard> = None;
    let mut qa_sticky_hold = false;
    let mut effect_clock_errors = 0u32;
    let mut next_status = 0;
    let mut last_scene: [Option<(
        wanted_round::app::Screen,
        wanted_round::game::Mode,
        wanted_round::game::Phase,
        u32,
        wanted_round::feature_result::Transition,
    )>; 2] = [None, None];
    let mut message_visible = [false; 2];
    let mut result_elapsed = [None; 2];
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
    let mut producer_cadence = runtime_metrics::CompletionCadence::default();
    let mut save_metrics = runtime_metrics::SaveMetrics::default();
    let mut panel_sample = runtime_metrics::PanelMetrics::default();
    esp_println::println!(
        "WANTED ready codec={} assets={} Rust=bare-metal controls=right-menu,left-spin,hold-left-auto",
        power.codec,
        ASSET_BYTES
    );
    let mut boot_receiver = boot_identity::Receiver::new();
    sound.pump();
    esp_println::println!("WANTED_BOOT_CAP {}", boot_facts.capability());
    sound.pump();
    loop {
        let now = ms();
        boot_receiver.expire(now);
        let down = [left.is_high(), right.is_low()];
        for event in buttons.update(down, now).into_iter().flatten() {
            match event {
                buttons::Event::LeftTap => outcomes.large_button(&mut app, false, now),
                buttons::Event::LeftHold => outcomes.large_button(&mut app, true, now),
                buttons::Event::RightTap => app.small_button(false, now),
                buttons::Event::RightHold => app.small_button(true, now),
                buttons::Event::Reset => esp_hal::system::software_reset(),
            }
            if let Some(owner) = reels.as_mut() {
                owner.observe(&app);
            }
            dirty = true;
        }
        if frame_at.is_none() {
            for _ in 0..16 {
                let Ok(c) = usb.read_byte() else { break };
                let c = match boot_receiver.feed(c, now) {
                    boot_identity::Input::Control(c) => c,
                    boot_identity::Input::Consumed => continue,
                    boot_identity::Input::Nonce(nonce) => {
                        sound.pump();
                        esp_println::println!("WANTED_BOOT_PROOF {}", boot_facts.proof(&nonce));
                        sound.pump();
                        continue;
                    }
                };
                match c {
                    b's' | b' ' => {
                        outcomes.large_button(&mut app, false, now);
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
                        outcomes.large_button(&mut app, true, now);
                        dirty = true
                    }
                    b'a' => {
                        app.screen = wanted_round::app::Screen::Game;
                        app.start_autoplay(wanted_round::app::AUTO_INFINITE);
                        dirty = true;
                    }
                    b'z' => {
                        app.stop_autoplay();
                        qa_sticky_hold = false;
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
                    b'?' => next_status = now.wrapping_sub(3001),
                    b'C' => {
                        // Read-only report of acknowledged preferences. Live
                        // game checkpoints are intentionally no longer saved.
                        esp_println::println!(
                            "WANTED PREFS acknowledged={:?} retry_pending={}",
                            durable_preferences.committed(),
                            durable_preferences.retry_pending()
                        );
                    }
                    #[cfg(feature = "diagnostics")]
                    b'F' => {
                        outcome_entropy::request_diagnostic_failure();
                        esp_println::println!("WANTED RNG simulated_source_failure=armed");
                    }
                    #[cfg(feature = "diagnostics")]
                    b'T' | b'Y' => {
                        // USB-only visual load cases. A normal feature buy is
                        // charged; forced sticky masks and two remaining rounds
                        // never enter physical input or generated outcomes.
                        if app.screen == wanted_round::app::Screen::Game
                            && app.game.phase == wanted_round::game::Phase::Ready
                        {
                            app.stop_autoplay();
                            let can_test = if app.game.mode == wanted_round::game::Mode::Base {
                                outcomes
                                    .with_action(&mut app, now, |app, words| {
                                        let mut draft = app.clone();
                                        let bought = draft.game.buy_with_words(
                                            wanted_round::game::Mode::Train,
                                            now,
                                            words,
                                        )?;
                                        if bought {
                                            draft.game.activate_with_words(now, words)?;
                                            *app = draft;
                                        }
                                        Ok(bought)
                                    })
                                    .unwrap_or(false)
                            } else {
                                qa_sticky_hold && app.game.mode == wanted_round::game::Mode::Train
                            };
                            if can_test {
                                if let Some(owner) = reels.as_mut() {
                                    owner.invalidate();
                                }
                                app.game.sticky = if c == b'T' { 1 << 12 } else { (1 << 25) - 1 };
                                app.game.grid = [[1, 2, 3, 4, 5]; 5];
                                for row in 0..5 {
                                    for column in 0..5 {
                                        if app.game.sticky & (1 << (row * 5 + column)) != 0 {
                                            app.game.grid[row][column] = wanted_round::game::WILD;
                                        }
                                    }
                                }
                                app.game.previous_grid = app.game.grid;
                                app.game.remaining = 2;
                                app.sticky_clocks =
                                    wanted_round::sticky_presentation::StickyClocks::new();
                                app.sticky_clocks
                                    .sync(app.game.sticky, app.game.mode)
                                    .unwrap();
                                app.game.emit_cue(wanted_round::game::Cue::StickyWild);
                                qa_sticky_hold = true;
                                dirty = true;
                            }
                        }
                    }
                    #[cfg(feature = "diagnostics")]
                    b'J' | b'K' => {
                        // USB-only deterministic QA result. Never used by the
                        // outcome generator, physical controls or autoplay.
                        app.stop_autoplay();
                        if app.game.phase == wanted_round::game::Phase::Ready
                            && app.screen == wanted_round::app::Screen::Game
                            && outcomes
                                .with_action(&mut app, now, |app, words| {
                                    app.game.spin_with_words(now, words)
                                })
                                .unwrap_or(false)
                        {
                            if let Some(owner) = reels.as_mut() {
                                owner.invalidate();
                            }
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
                        if let Some(pinned) = frames_pool.snapshot() {
                            let crc = pinned.crc32_le(|| sound.pump());
                            frame_header =
                                frame_dump::Header::new(pinned.index(), pinned.sequence(), crc);
                            snapshot = Some(pinned);
                            frame_at = Some(0usize);
                        }
                    }
                    _ => {}
                }
                if let Some(owner) = reels.as_mut() {
                    owner.observe(&app);
                }
            }
        }
        if !qa_sticky_hold || app.game.phase != wanted_round::game::Phase::Ready || app.auto != 0 {
            qa_sticky_hold = false;
            dirty |= outcomes.tick(&mut app, now);
        }
        if let Some(owner) = reels.as_mut() {
            owner.observe(&app);
        }
        let elapsed = now.wrapping_sub(effect_update_at);
        if elapsed >= 25 {
            let update = app.advance_effects(f64::from(elapsed) / 1000.);
            effect_update_at = now;
            if let Ok(update) = update {
                dirty |= app.screen == wanted_round::app::Screen::Game && update.frame_changed != 0;
            } else {
                effect_clock_errors = effect_clock_errors.saturating_add(1);
            }
            if let Some(owner) = reels.as_mut() {
                sound.pump();
                owner.update(&app, now);
                sound.pump();
            }
        }
        if dirty || durable_preferences.retry_due(now) {
            let save_start = Instant::now();
            let mut save_commit = None;
            let result = durable_preferences.update(&app, now, |canonical| {
                // Never park core1 in the middle of an SDK lock. Drain panel
                // jobs first; documented auto-park keeps the idle core from
                // fetching flash/PSRAM while ROM erases/programs the journal.
                let drain_start = Instant::now();
                frames_pool.wait_idle(|| sound.pump());
                let drain_us = drain_start.elapsed().as_micros();
                let pump_start = Instant::now();
                sound.pump();
                let before_pump_us = pump_start.elapsed().as_micros();
                let store_start = Instant::now();
                let stored = store.update(&mut flash.borrow_mut(), canonical);
                let store_us = store_start.elapsed().as_micros();
                let pump_start = Instant::now();
                sound.pump();
                save_commit = Some(runtime_metrics::SaveCommit {
                    drain_us,
                    store_us,
                    pump_us: before_pump_us + pump_start.elapsed().as_micros(),
                });
                stored
            });
            let outcome = match result {
                Ok(PreferenceUpdate::Unchanged) => runtime_metrics::SaveOutcome::Unchanged,
                Ok(PreferenceUpdate::Deferred) => runtime_metrics::SaveOutcome::Deferred,
                Ok(PreferenceUpdate::Stored) => runtime_metrics::SaveOutcome::Stored,
                Ok(PreferenceUpdate::Failed) => runtime_metrics::SaveOutcome::Failed,
                Err(error) => runtime_metrics::SaveOutcome::Invalid(match error {
                    PreferenceError::Stake => 1,
                    PreferenceError::Volume => 2,
                    PreferenceError::Brightness => 3,
                    PreferenceError::AutoplayOption => 4,
                }),
            };
            save_metrics.record(save_start.elapsed().as_micros(), save_commit, outcome);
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
            && (matches!(
                app.game.phase,
                wanted_round::game::Phase::Spin
                    | wanted_round::game::Phase::Duel
                    | wanted_round::game::Phase::Award
                    | wanted_round::game::Phase::Summary
            ) || (app.game.mode == wanted_round::game::Mode::Train && app.game.sticky != 0)
                || app.result_transition.active());
        let scene = (
            app.screen,
            app.game.mode,
            app.game.phase,
            app.game.since,
            app.result_transition,
        );
        let visible = now < app.message_until;
        dirty |= message_visible.iter().any(|&v| v != visible);
        // Each canvas retains its own caps. Prime both buffers on a scene
        // transition, even when the app becomes idle after the first frame.
        let needs_prime = last_scene.iter().any(|&p| p != Some(scene));
        if (dirty || animated || needs_prime) && now.wrapping_sub(lastframe) >= 25 {
            let requested = scene_background(&app);
            if background.ready_mode() != Some(requested) {
                let bg_load_start = Instant::now();
                let result =
                    background.load(&mut bg_reader, requested, &mut scratch.0, || sound.pump());
                let bg_load_us = bg_load_start.elapsed().as_micros();
                bg_load_total_us = bg_load_total_us.saturating_add(bg_load_us);
                bg_load_worst_us = bg_load_worst_us.max(bg_load_us);
                bg_load_count = bg_load_count.saturating_add(1);
                if result.is_err() {
                    bg_load_errors = bg_load_errors.saturating_add(1);
                    esp_println::println!(
                        "WANTED COMPACT background failed; reset required loads={} errors={} total_us={} worst_us={}",
                        bg_load_count,
                        bg_load_errors,
                        bg_load_total_us,
                        bg_load_worst_us
                    );
                    sound.sound = false;
                    sound.music_on = false;
                    loop {
                        sound.pump();
                    }
                }
                last_scene = [None; 2];
            }
            let bg = background.view().expect("validated active background");
            asset_status.begin_frame();
            let assets = CompactAssets::new(bank, &bg, buy_art, intro_art, &asset_status);
            if let Some(mut frame) = frames_pool.acquire() {
                let index = frame.index();
                let start = Instant::now();
                let frame_us = start.duration_since_epoch().as_micros();
                let result_retained = app.screen == wanted_round::app::Screen::Game
                    && !app.result_transition.active()
                    && app.game.phase == wanted_round::game::Phase::Summary
                    && last_scene[index] == Some(scene)
                    && !visible
                    && !message_visible[index];
                let result_update = wanted_round::feature_result::update_for(
                    now.wrapping_sub(app.game.since),
                    if result_retained {
                        result_elapsed[index]
                    } else {
                        None
                    },
                );
                let result_partial =
                    result_retained && result_update != wanted_round::feature_result::Update::Full;
                let partial = animated
                    && !app.result_transition.active()
                    && !matches!(
                        app.game.phase,
                        wanted_round::game::Phase::Intro | wanted_round::game::Phase::Summary
                    )
                    && last_scene[index] == Some(scene)
                    && !visible
                    && !message_visible[index];
                // Match the worker's consecutive-motion admission rule.
                // The first partial frame after a scene prime is not an interval.
                // Admission is recorded only after the typed asset routes
                // succeed; rejected buffers are never producer frames.
                let same_game = scene.0 == wanted_round::app::Screen::Game
                    && !scene.4.active()
                    && last_scene[index].is_some_and(|p| {
                        p.0 == scene.0
                            && p.1 == scene.1
                            && p.2 != wanted_round::game::Phase::Intro
                            && !p.4.active()
                    })
                    && scene.2 != wanted_round::game::Phase::Intro
                    && scene.2 != wanted_round::game::Phase::Summary
                    && last_scene[index].is_some_and(|p| p.2 != wanted_round::game::Phase::Summary)
                    && !visible
                    && !message_visible[index];
                let retained_vs = reels
                    .as_ref()
                    .is_some_and(|owner| owner.retained_vs(&app.game));
                let occluded = if partial && !retained_vs {
                    vs.occluded_symbols(&app.game, sprites)
                } else {
                    0
                };
                let uncovered = if partial && !retained_vs {
                    vs.background_rows(&app.game)
                } else {
                    None
                };
                {
                    let mut poll_audio = || sound.pump();
                    let mut native_effects =
                        reel_effects::Frame::new(fx.as_mut(), &app, assets, Some(sprites))
                            .with_poll(&mut poll_audio);
                    let mut canvas = Canvas {
                        pixels: frame.pixels(),
                        data: assets,
                        sprites: Some(sprites),
                    };
                    let mut draw = |effects: &mut dyn wanted_round::render::ReelEffects| {
                        if result_partial {
                            canvas.draw_feature_result_update(&app, now, result_update, || {
                                effects.poll()
                            });
                        } else if partial {
                            canvas.draw_reels_layers_with_effects(
                                &app, now, occluded, uncovered, effects,
                            );
                            // Restore footer labels over source effect overflow.
                            canvas.draw_hud(&app);
                        } else if same_game {
                            canvas.draw_game_raw_with_effects(&app, now, effects)
                        } else {
                            canvas.draw_raw_with_effects(&app, now, effects)
                        }
                    };
                    if let Some(owner) = reels.as_mut() {
                        let mut effects = owner.frame(assets, Some(sprites), &mut native_effects);
                        draw(&mut effects);
                    } else {
                        draw(&mut native_effects);
                    }
                }
                if asset_status.good() {
                    producer_cadence.record(frame_us, partial);
                    let result_fade = wanted_round::feature_result::preparing(&app, now);
                    if app.screen == wanted_round::app::Screen::Game
                        && (app.game.phase != wanted_round::game::Phase::Summary || result_fade)
                    {
                        let opacity = wanted_round::feature_result::reel_alpha(
                            now.wrapping_sub(app.game.since),
                        );
                        if let Some(owner) = reels.as_ref() {
                            let mut placements = owner.bodies(&app.game);
                            let (sequence, outgoing) = owner.sequences(&app.game);
                            if result_fade {
                                let _ = vs.draw_result_fade_sequences(
                                    sequence,
                                    now,
                                    frame.pixels(),
                                    opacity,
                                    || Instant::now().duration_since_epoch().as_micros(),
                                    &mut placements,
                                );
                            } else {
                                let _ = vs.draw_profiled_sequences(
                                    app.game.phase,
                                    sequence,
                                    outgoing,
                                    now,
                                    frame.pixels(),
                                    || Instant::now().duration_since_epoch().as_micros(),
                                    &mut placements,
                                );
                            }
                        } else if result_fade {
                            let _ = vs.draw_result_fade(
                                &app.game,
                                now,
                                frame.pixels(),
                                opacity,
                                || Instant::now().duration_since_epoch().as_micros(),
                            );
                        } else {
                            let _ = vs.draw_profiled(&app.game, now, frame.pixels(), || {
                                Instant::now().duration_since_epoch().as_micros()
                            });
                        }
                    }
                    Canvas {
                        pixels: frame.pixels(),
                        data: assets,
                        sprites: Some(sprites),
                    }
                    .finish_scene_transition(&app, now, || sound.pump());
                    render_us = start.elapsed().as_micros();
                    sound.pump();
                    let update = if result_partial {
                        if result_update == wanted_round::feature_result::Update::Entry {
                            panel_worker::Update::FeatureResultEntry
                        } else {
                            panel_worker::Update::FeatureResultNumbers
                        }
                    } else if partial {
                        if app.game.phase == wanted_round::game::Phase::Duel {
                            panel_worker::Update::ReelsVs
                        } else {
                            panel_worker::Update::Reels
                        }
                    } else if same_game {
                        panel_worker::Update::Game {
                            bonus_header: matches!(
                                app.game.mode,
                                wanted_round::game::Mode::Collect
                                    | wanted_round::game::Mode::Showdown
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
                    result_elapsed[index] = if app.screen == wanted_round::app::Screen::Game
                        && app.game.phase == wanted_round::game::Phase::Summary
                    {
                        Some(now.wrapping_sub(app.game.since))
                    } else {
                        None
                    };
                    let elapsed = start.elapsed().as_millis();
                    if elapsed > 100 && frame_at.is_none() {
                        esp_println::println!("WANTED slow render {elapsed}ms");
                    }
                } else {
                    compact_frame_errors = compact_frame_errors.saturating_add(1);
                    compact_last_error = asset_status.error();
                    drop(frame); // release without submitting partial pixels
                    dirty = true;
                    last_scene = [None; 2];
                    lastframe = now;
                    // Continue the common loop: input/audio/clocks and periodic
                    // bounded diagnostics remain live; retry at the25ms gate.
                }
            }
        }
        if let Some(at) = frame_at {
            let mut at = at;
            // Keep draining while the host services USB, instead of sending a
            // single FIFO then waiting for another entire animated frame.
            // The budget is bounded and audio continues to be pumped.
            let usb_budget = Instant::now();
            let mut sent = 0;
            while sent < 2048 && usb_budget.elapsed().as_micros() < 4000 {
                if at >= frame_header.bytes().len() + PIXELS * 2 {
                    frame_at = None;
                    snapshot = None;
                    let _ = usb.flush_tx_nb();
                    break;
                }
                let b = if at < frame_header.bytes().len() {
                    frame_header.bytes()[at]
                } else {
                    let pixel_at = at - frame_header.bytes().len();
                    let p = snapshot.as_ref().expect("USB frame guard").pixels()[pixel_at / 2];
                    if pixel_at % 2 == 0 {
                        p as u8
                    } else {
                        (p >> 8) as u8
                    }
                };
                if usb.write_byte_nb(b).is_err() {
                    sound.pump();
                    continue;
                }
                at += 1;
                sent += 1;
                frame_at = Some(at);
            }
            let _ = usb.flush_tx_nb();
            sound.pump();
        }
        if now.wrapping_sub(next_status) > 3000 && frame_at.is_none() {
            // A bounded read cannot wait on the other core. Retain the last
            // coherent sample and mark it stale if publication races this read.
            let panel_stats_stale = if let Some(sample) = panel_worker::try_metrics() {
                panel_sample = sample;
                false
            } else {
                true
            };
            let panel_frames = panel_sample.frames;
            let push_us = panel_sample.last_push_us;
            let panel_motion_count = panel_sample.motion_count;
            let panel_motion_avg_us = panel_sample.motion_average_us();
            let panel_motion_worst_us = panel_sample.motion_worst_us;
            let vs_count = panel_sample.vs_count;
            let vs_avg_us = panel_sample.vs_average_us();
            let vs_worst_us = panel_sample.vs_worst_us;

            esp_println::println!(
                "WANTED ms={} frames={} mode={:?} phase={:?} credits={} bet={} win={} remaining={} wilds={} mult={} audio_samples={} underruns={} codec={} volume={} sound={} music={} screen={:?} selected={} auto={} render_us={} push_us={} motion_frames={} motion_avg_us={} motion_worst_us={} panel_frames={} panel_motion_count={} panel_motion_avg_us={} panel_motion_worst_us={} vs_count={} vs_completed={} vs_source_us={} vs_rate={} vs_frames={} vs_errors={} store_writes={} vs_panel_count={} vs_panel_avg_us={} vs_panel_worst_us={} turbo={} vs_body_us={} vs_numeric_us={} vs_select_us={} vs_numeric_pixels={} fx_errors={} fx_decodes={} fx_draws={} fx_rows={} fx_mask={} fx_frame={} fx_clock_errors={} effect_dt_us={} qa_sticky_hold={} credit_focus={} credit_amount={} panel_last_seq={} panel_stats_stale={} panel_motion_total_us={} vs_panel_total_us={} store_errors={} pref_checks={} pref_attempts={} pref_stored={} pref_failed={} pref_deferred={} pref_invalid={} pref_last_invalid={} pref_gate_total_us={} pref_gate_worst_us={} pref_drain_total_us={} pref_store_total_us={} pref_pump_total_us={} pref_accounting_errors={} bg_loads={} bg_load_errors={} bg_load_total_us={} bg_load_worst_us={} compact_frame_errors={} compact_last_error={:?} fx_resident={} fx_resident_lookups={} pipeline=dual-core Rust",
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
                producer_cadence.count,
                if producer_cadence.count > 0 {
                    producer_cadence.sum / u64::from(producer_cadence.count)
                } else {
                    0
                },
                producer_cadence.worst,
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
                vs.numeric_pixels,
                fx.as_ref().map_or(0, |fx| fx.errors),
                fx.as_ref().map_or(0, |fx| fx.sticky_decodes),
                fx.as_ref().map_or(0, |fx| fx.sticky_draws),
                fx.as_ref().map_or(0, |fx| fx.line_row_reads),
                app.sticky_clocks.draw_mask(),
                app.sticky_clocks
                    .draws()
                    .next()
                    .map_or(65535, |draw| draw.frame),
                effect_clock_errors,
                (app.effect_timer.dt() * 1_000_000.) as u32,
                qa_sticky_hold,
                app.credit_editor.focus(),
                app.credit_editor.amount_minor(),
                panel_sample.last_sequence,
                u8::from(panel_stats_stale),
                panel_sample.motion_total_us,
                panel_sample.vs_total_us,
                store.errors,
                save_metrics.checks,
                save_metrics.attempts,
                save_metrics.stored,
                save_metrics.failed,
                save_metrics.deferred,
                save_metrics.invalid,
                save_metrics.last_invalid,
                save_metrics.total_us,
                save_metrics.worst_us,
                save_metrics.drain_us,
                save_metrics.store_us,
                save_metrics.pump_us,
                save_metrics.accounting_errors,
                bg_load_count,
                bg_load_errors,
                bg_load_total_us,
                bg_load_worst_us,
                compact_frame_errors,
                compact_last_error,
                fx.as_ref().is_some_and(|fx| fx.resident_ready()),
                fx.as_ref().map_or(0, |fx| fx.resident_lookups)
            );
            esp_println::println!(
                "WANTED REELS usable={} faults={} last_error={:?}",
                reels.as_ref().is_some_and(|owner| owner.usable()),
                reels.as_ref().map_or(0, |owner| owner.faults),
                reels.as_ref().and_then(|owner| owner.last_error)
            );
            esp_println::println!(
                "WANTED RNG algorithm=AES256-CTR-DRBG entropy_captures={} fault={:?} diagnostics={}",
                outcomes.entropy_captures(),
                outcomes.fault(),
                cfg!(feature = "diagnostics")
            );
            next_status = now;
        }
        Delay::new().delay_millis(1);
    }
}

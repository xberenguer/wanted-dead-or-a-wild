mod support;
use wanted_round::{
    app::{App, Screen},
    asset_bank::*,
    asset_view::*,
    background::*,
    body_player::SliceReader,
    game::Mode,
    render::Canvas,
};
#[path = "../firmware/src/extra_audio.rs"]
mod extra_audio;
#[test]
fn every_retained_raster_cache_fallback_rescale_and_clip_matches_frozen_full_renderer() {
    let bank = support::bank();
    let status = Status::new();
    let view = support::compact(BackgroundMode::Base, &status);
    let at = wanted_round::assets::IMAGES[5].offset;
    let sprites = &support::BASE[at..at + 17 * 64 * 64 * 2];
    let mut old = support::frame();
    let mut new = support::frame();
    let mut cases = 0;
    for id in 4..wanted_round::assets::IMAGES.len() {
        let im = wanted_round::assets::IMAGES[id];
        for cache in [None, Some(&sprites[..8]), Some(sprites)] {
            for (x, y, w, h, clip) in [
                (-17, 23, im.w, im.h, (0, 0, 466, 466)),
                (
                    80,
                    111,
                    (im.w / 2).max(1),
                    (im.h * 2).max(1),
                    (81, 111, 305, 275),
                ),
                (435, 435, (im.w * 2).min(466), im.h, (430, 430, 36, 36)),
            ] {
                old.fill(0x17ad);
                new.fill(0x17ad);
                status.begin_frame();
                wanted_round::render::Canvas {
                    pixels: &mut old,
                    data: support::BASE,
                    sprites: cache,
                }
                .image_clipped(id, x, y, w, h, clip.0, clip.1, clip.2, clip.3);
                Canvas {
                    pixels: &mut new,
                    data: view,
                    sprites: cache,
                }
                .image_clipped(id, x, y, w, h, clip.0, clip.1, clip.2, clip.3);
                assert_eq!(old, new, "raster{id} pos{x},{y} size{w},{h}");
                assert!(status.good());
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 403 * 9);
    // Deliberately odd resident source address exercises every local glyph
    // and static image view without unsafe aligned-load assumptions.
    let mut odd = vec![0; LOAD_BYTES + 1];
    let oddbank = ResidentBank::load(
        &mut SliceReader(support::BASE),
        &mut odd[1..],
        &mut [0; 4096],
        || {},
    )
    .unwrap();
    for id in 4..wanted_round::assets::IMAGES.len() {
        let im = wanted_round::assets::IMAGES[id];
        let ImageSource::Resident(expected) = bank.image(id).unwrap() else {
            unreachable!()
        };
        let ImageSource::Resident(actual) = oddbank.image(id).unwrap() else {
            unreachable!()
        };
        assert_eq!(expected.pixels, actual.pixels);
        assert_eq!(actual.pixels.len(), im.w * im.h * 2);
    }
}
#[test]
fn all_four_backgrounds_match_shifted_scaled_scissored_and_odd_cache_paths() {
    let mut arena = vec![0; ACTIVE_565_BYTES + 1];
    let status = Status::new();
    for id in 0..4 {
        let mode = BackgroundMode::from_index(id).unwrap();
        let bg = Original565::load(
            &mut SliceReader(support::BASE),
            mode,
            &mut arena[1..],
            &mut [0; 4096],
            || {},
        )
        .unwrap();
        let art = BuyAssets::validate(support::BUY, &mut || {}).unwrap();
        let intro = IntroAssets::validate(support::INTRO, &mut || {}).unwrap();
        let view = CompactAssets::new(support::bank(), &bg, art, intro, &status);
        for (x, y, cx, cy, cw, ch) in [
            (0, 0, 80, 103, 305, 275),
            (-17, 23, 0, 0, 466, 466),
            (0, 0, -10, -10, 25, 25),
            (0, 0, 435, 435, 50, 50),
            (13, -19, 112, 398, 251, 68),
        ] {
            for (w, h) in [(466, 466), (233, 352), (352, 233)] {
                let mut a = support::frame();
                let mut b = support::frame();
                wanted_round::render::Canvas {
                    pixels: &mut a,
                    data: support::BASE,
                    sprites: None,
                }
                .image_clipped(id, x, y, w, h, cx, cy, cw, ch);
                Canvas {
                    pixels: &mut b,
                    data: view,
                    sprites: None,
                }
                .image_clipped(id, x, y, w, h, cx, cy, cw, ch);
                assert_eq!(a, b, "bg{id} shifted/scaled{w},{h}");
                assert!(status.good());
            }
        }
    }
}
#[test]
fn synthetic_native_background_keeps_opaque_key_at_every_origin_and_scale_matches_legacy() {
    struct Opaque {
        pixels: Vec<u16>,
    }
    impl BackgroundProvider for Opaque {
        fn mode(&self) -> BackgroundMode {
            BackgroundMode::Base
        }
        fn render_rect(
            &self,
            dst: &mut [u16],
            stride: usize,
            r: Rect,
        ) -> Result<(), wanted_round::background::FormatError> {
            if r.x + r.width > 466
                || r.y + r.height > 466
                || stride < r.width
                || stride * r.height > dst.len()
            {
                return Err(wanted_round::background::FormatError::Bounds);
            }
            for y in 0..r.height {
                dst[y * stride..y * stride + r.width].copy_from_slice(
                    &self.pixels[(r.y + y) * 466 + r.x..(r.y + y) * 466 + r.x + r.width],
                );
            }
            Ok(())
        }
    }
    let opaque = Opaque {
        pixels: (0..466 * 466)
            .map(|i| (i as u16).wrapping_mul(73))
            .collect(),
    };
    let mut source = vec![0; 64 + 466 * 466 * 2];
    for (p, b) in opaque.pixels.iter().zip(source[64..].chunks_exact_mut(2)) {
        b.copy_from_slice(&p.to_le_bytes());
    }
    assert!(opaque.pixels.contains(&0xf81f));
    let status = Status::new();
    let view = CompactAssets::new(
        support::bank(),
        &opaque,
        BuyAssets::validate(support::BUY, &mut || {}).unwrap(),
        IntroAssets::validate(support::INTRO, &mut || {}).unwrap(),
        &status,
    );
    for (x, y, clip) in [
        (0, 0, (0, 0, 466, 466)),
        (-17, 23, (0, 0, 466, 466)),
        (13, -19, (112, 398, 251, 68)),
        (-12, -9, (-10, -10, 25, 25)),
        (0, 0, (435, 435, 50, 50)),
    ] {
        for (w, h) in [(466, 466), (352, 233)] {
            let mut a = support::frame();
            let mut b = support::frame();
            wanted_round::render::Canvas {
                pixels: &mut a,
                data: &source,
                sprites: None,
            }
            .image_clipped(0, x, y, w, h, clip.0, clip.1, clip.2, clip.3);
            Canvas {
                pixels: &mut b,
                data: view,
                sprites: None,
            }
            .image_clipped(0, x, y, w, h, clip.0, clip.1, clip.2, clip.3);
            assert_eq!(a, b, "opaque key origin{x},{y} size{w},{h}");
            assert!(status.good());
        }
    }
}
#[test]
fn actual_screen_requests_choose_base_for_credit_utilities_and_reopen_bonus_menus() {
    let full = support::resident();
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        for screen in [
            Screen::Game,
            Screen::Startup,
            Screen::Credits,
            Screen::Menu,
            Screen::Confirm,
            Screen::Info,
            Screen::History,
            Screen::Volume,
        ] {
            for confirm in [Mode::Train, Mode::Duel, Mode::Collect] {
                let mut app = App::new(17);
                app.game.mode = mode;
                app.screen = screen;
                app.confirm = confirm;
                let status = Status::new();
                let selected = scene_background(&app);
                let mut a = support::frame();
                let mut b = support::frame();
                Canvas {
                    pixels: &mut a,
                    data: &full,
                    sprites: None,
                }
                .draw(&app, 700);
                Canvas {
                    pixels: &mut b,
                    data: support::compact(selected, &status),
                    sprites: None,
                }
                .draw(&app, 700);
                assert!(
                    status.good(),
                    "{mode:?}/{screen:?}/{confirm:?}: {:?}",
                    status.error()
                );
                assert_eq!(a, b);
                if matches!(screen, Screen::Startup | Screen::Credits) {
                    assert_eq!(selected, BackgroundMode::Base)
                } else {
                    assert_eq!(selected, mode_background(mode))
                }
            }
        }
    }
    // Deliberately wrong selection flags a non-publishable frame. Selecting
    // the actual requested provider next frame recovers; no sticky UI failure.
    let mut app = App::new(7);
    app.game.mode = Mode::Duel;
    app.screen = Screen::Credits;
    let status = Status::new();
    let mut out = support::frame();
    Canvas {
        pixels: &mut out,
        data: support::compact(BackgroundMode::Duel, &status),
        sprites: None,
    }
    .draw(&app, 0);
    assert_eq!(
        status.error(),
        Some(wanted_round::asset_view::Error::BackgroundMode)
    );
    status.begin_frame();
    Canvas {
        pixels: &mut out,
        data: support::compact(scene_background(&app), &status),
        sprites: None,
    }
    .draw(&app, 0);
    assert!(status.good());
}
#[test]
fn invalid_required_art_never_constructs_a_compact_view_and_reload_never_exposes_mixed_modes() {
    for n in [0, 64, support::BUY.len() - 1] {
        assert!(BuyAssets::validate(&support::BUY[..n], &mut || {}).is_err())
    }
    for n in [0, 64, support::INTRO.len() - 1] {
        assert!(IntroAssets::validate(&support::INTRO[..n], &mut || {}).is_err())
    }
    let mut buy = support::BUY.to_vec();
    *buy.last_mut().unwrap() ^= 1;
    assert!(BuyAssets::validate(&buy, &mut || {}).is_err());
    let mut intro = support::INTRO.to_vec();
    *intro.last_mut().unwrap() ^= 1;
    assert!(IntroAssets::validate(&intro, &mut || {}).is_err());
    let mut storage = vec![0; ACTIVE_565_BYTES];
    let mut cache = Original565Cache::new(&mut storage).unwrap();
    assert!(cache.view().is_none());
    for mode in [
        BackgroundMode::Base,
        BackgroundMode::Train,
        BackgroundMode::Duel,
        BackgroundMode::Dead,
        BackgroundMode::Base,
    ] {
        cache
            .load(&mut SliceReader(support::BASE), mode, &mut [0; 4096], || {})
            .unwrap();
        assert_eq!(cache.ready_mode(), Some(mode));
        assert_eq!(cache.view().unwrap().mode(), mode);
    }
    let mut broken = support::BASE.to_vec();
    broken[64 + 434312 + 15] ^= 1;
    assert!(
        cache
            .load(
                &mut SliceReader(&broken),
                BackgroundMode::Train,
                &mut [0; 4096],
                || {}
            )
            .is_err()
    );
    assert!(cache.view().is_none());
    assert_eq!(cache.ready_mode(), None);
    cache
        .load(
            &mut SliceReader(support::BASE),
            BackgroundMode::Base,
            &mut [0; 4096],
            || {},
        )
        .unwrap();
    assert!(cache.view().is_some());
}
#[test]
fn first_background_audio_polls_use_explicit_quiet_preferences_never_speaker_defaults() {
    for (volume, sound) in [(0, true), (1, true), (1, false)] {
        let settings = AudioSettings {
            volume,
            sound,
            music: false,
        };
        let assets = AudioAssets::compact(support::bank(), extra_audio::EXTRA_CLIPS).unwrap();
        let mut mixer = assets.configured_mixer(settings);
        assert_eq!(mixer.volume, volume);
        assert_eq!(mixer.sound, sound);
        assert!(!mixer.music_on);
        let mut cache_bytes = vec![0; ACTIVE_565_BYTES];
        let mut cache = Original565Cache::new(&mut cache_bytes).unwrap();
        let mut pumped = 0;
        cache
            .load(
                &mut SliceReader(support::BASE),
                BackgroundMode::Base,
                &mut [0; 4096],
                || {
                    for _ in 0..320 {
                        assert_eq!(
                            mixer.next_sample(),
                            0,
                            "unexpected initial music/default gain"
                        );
                        pumped += 1;
                    }
                },
            )
            .unwrap();
        assert!(pumped > 30_000);
        let mut reference =
            AudioAssets::full(support::BASE, extra_audio::EXTRA_CLIPS).configured_mixer(settings);
        // Align sample time before the same first explicit effect; compare the
        // unchanged mixer on original bytes, including quiet-level rounding.
        for _ in 0..pumped {
            reference.next_sample();
        }
        mixer.cue(wanted_round::game::Cue::Button);
        reference.cue(wanted_round::game::Cue::Button);
        for _ in 0..10_000 {
            assert_eq!(mixer.next_sample(), reference.next_sample());
        }
    }
}

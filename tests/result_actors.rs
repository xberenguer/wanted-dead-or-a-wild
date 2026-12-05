mod support;
use wanted_round::{
    app::{App, Screen},
    asset_view::{self, Status},
    assets,
    feature_result::{self, Transition},
    game::{Mode, Phase},
    render::{Canvas, HUD_RECT, NoReelEffects, W},
    result_layers::Layers,
};
fn mode(s: &str) -> Mode {
    match s {
        "train" => Mode::Train,
        "duel" => Mode::Duel,
        _ => Mode::Showdown,
    }
}
#[test]
fn original_object_alpha_and_separate_scene_rgb_match_all_observed_callbacks() {
    let mut n = 0;
    for row in include_str!("fixtures/result_actors/expected.tsv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = row.split('\t').collect();
        let age: u32 = f[2].parse().unwrap();
        match f[3] {
            "alpha" => {
                let a: f64 = f[4].parse().unwrap();
                assert_eq!(feature_result::reel_alpha(age), (a * 255. + 0.5) as u8);
                n += 1
            }
            "scene-rgb" => {
                let a: f64 = f[4].parse().unwrap();
                assert!(
                    (f64::from(feature_result::scene_dim_25k(age)) / 25_000. - a).abs() < 1e-12
                );
                n += 1
            }
            _ => {}
        }
    }
    assert_eq!(n, 96);
    for origin in [0, u32::MAX - 100] {
        let mut a = App::new(1);
        a.game.phase = Phase::Summary;
        a.game.since = origin;
        for age in [0, 1, 249] {
            assert!(feature_result::preparing(&a, origin.wrapping_add(age)));
        }
        assert!(!feature_result::preparing(&a, origin.wrapping_add(250)));
        a.result_transition = Transition::Exiting { since: origin };
        assert!(!feature_result::preparing(&a, origin));
        a.screen = Screen::Menu;
        assert!(!feature_result::preparing(&a, origin));
    }
}
#[test]
fn lossless_palette_reconstructs_all_three_old_composites_without_quantizing_translucent_cabinets()
{
    for (id, m) in [(1, Mode::Train), (2, Mode::Duel), (3, Mode::Showdown)] {
        let l = Layers::for_mode(m);
        let offset = assets::IMAGES[id].offset;
        for y in 0..W {
            for x in 0..W {
                let at = offset + 2 * (y * W + x);
                let old = u16::from_le_bytes(support::BASE[at..at + 2].try_into().unwrap());
                assert_eq!(l.pixel(x, y, 255), old, "{m:?} {x},{y}");
            }
        }
    }
}
#[test]
fn all24_complete_layer_frames_match_independent_pillow_composition_and_rects_preserve_padding() {
    let mut pixels = support::frame();
    let mut count = 0;
    for row in include_str!("fixtures/result_actors/pixels.tsv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = row.split('\t').collect();
        let l = Layers::for_mode(mode(f[0]));
        let opacity = f[1].parse().unwrap();
        let mut polls = 0;
        l.draw(&mut pixels, opacity, (0, 0, W as i32, W as i32), || {
            polls += 1
        });
        assert_eq!(
            support::crc(&pixels[..]),
            u32::from_str_radix(f[2], 16).unwrap(),
            "{row}"
        );
        assert!(polls >= 58);
        let mut clipped = support::frame();
        let before = clipped.clone();
        l.draw(&mut clipped, opacity, (20, 112, 426, 312), || {});
        for y in 0..W {
            for x in 0..W {
                assert_eq!(
                    clipped[y * W + x],
                    if (20..446).contains(&x) && (112..424).contains(&y) {
                        pixels[y * W + x]
                    } else {
                        before[y * W + x]
                    }
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 24);
}
#[test]
fn compact_and_full_entry_keep_the_ledger_and_dim_only_after_external_layers() {
    let data = include_bytes!("../assets/wanted-assets.bin");
    let mut full = support::frame();
    let mut compact = support::frame();
    for m in [Mode::Train, Mode::Duel, Mode::Showdown] {
        let mut a = App::new(17);
        a.game.mode = m;
        a.game.phase = Phase::Summary;
        a.game.grid = [[6; 5]; 5];
        a.game.round_win = 5080;
        let ledger = wanted_round::save::encode(&a);
        for now in [0, 1, 25, 50, 125, 200, 249, 250, 275, 500, 750, 2250] {
            Canvas {
                pixels: &mut full,
                data,
                sprites: None,
            }
            .draw(&a, now);
            let status = Status::new();
            Canvas {
                pixels: &mut compact,
                data: support::compact(asset_view::scene_background(&a), &status),
                sprites: None,
            }
            .draw(&a, now);
            assert!(status.good());
            assert_eq!(full, compact, "{m:?} {now}");
            assert_eq!(wanted_round::save::encode(&a), ledger);
        }
        Canvas {
            pixels: &mut compact,
            data,
            sprites: None,
        }
        .draw_raw_with_effects(&a, 125, &mut NoReelEffects);
        let at = 233 * W + 233;
        compact[at] = 0xffff;
        let hud = compact[HUD_RECT.1 as usize * W + HUD_RECT.0 as usize];
        Canvas {
            pixels: &mut compact,
            data,
            sprites: None,
        }
        .finish_scene_transition(&a, 125, || {});
        let dim = feature_result::scene_dim_25k(125);
        assert_eq!(
            compact[at],
            (((31 * dim / 25000) << 11) | ((63 * dim / 25000) << 5) | (31 * dim / 25000)) as u16
        );
        assert_eq!(compact[HUD_RECT.1 as usize * W + HUD_RECT.0 as usize], hud);
        // At the exact dialog boundary, visible scenery replaces the old cabinet.
        Canvas {
            pixels: &mut compact,
            data,
            sprites: None,
        }
        .draw(&a, 250);
        let old = assets::IMAGES[match m {
            Mode::Train => 1,
            Mode::Duel => 2,
            _ => 3,
        }]
        .offset;
        let different = (100..380)
            .flat_map(|y| (90..376).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let at = old + 2 * (y * W + x);
                let p = u16::from_le_bytes(data[at..at + 2].try_into().unwrap());
                let q = (((u32::from(p >> 11) * 65 / 100) << 11)
                    | ((u32::from((p >> 5) & 63) * 65 / 100) << 5)
                    | (u32::from(p & 31) * 65 / 100)) as u16;
                compact[y * W + x] != q
            })
            .count();
        assert!(different > 10000);
    }
}

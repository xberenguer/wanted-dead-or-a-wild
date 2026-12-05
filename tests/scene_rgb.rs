//! Equivalence to the preserved v0.2.21 arithmetic, not a new color policy.
mod support;
use std::collections::BTreeSet;
use wanted_round::{
    app::App,
    feature_result::Transition,
    game::{Mode, Phase},
    render::{Canvas, FREE_SPINS_RECT, HUD_RECT, NoReelEffects, PIXELS, W},
    scene_rgb::Dim,
};
fn prior(pixel: u16, n: u32, d: u32) -> u16 {
    let p = u32::from(pixel);
    (((p >> 11) * n / d) << 11 | (((p >> 5) & 63) * n / d) << 5 | (p & 31) * n / d) as u16
}
#[test]
fn every_rgb565_color_matches_prior_arithmetic_at_every_reachable_scene_coefficient() {
    let mut factors = BTreeSet::new();
    for age in 0..=250 {
        factors.insert((50000 - 70 * age, 50000));
    }
    for age in 0..=500 {
        factors.insert((65 * (500 - age), 50000));
        factors.insert((100 * age, 50000));
    }
    factors.insert((16250, 25000));
    for (n, d) in factors {
        let dim = Dim::new(n, d).unwrap();
        for p in 0..=u16::MAX {
            assert_eq!(dim.pixel(p), prior(p, n, d), "color{p:04x} {n}/{d}");
        }
    }
    assert!(Dim::new(1, 0).is_none());
    assert!(Dim::new(2, 1).is_none());
    assert!(Dim::new(u32::MAX, u32::MAX).is_none());
}
fn old_finish(p: &mut [u16; PIXELS], app: &App, now: u32) -> usize {
    use wanted_round::feature_result as f;
    let n = if f::preparing(app, now) {
        2 * f::scene_dim_25k(now.wrapping_sub(app.game.since))
    } else if app.result_transition.active() {
        app.result_transition.opacity_50k(now)
    } else {
        return 0;
    };
    let mut polls = 0;
    if n < 50000 {
        for (y, row) in p.chunks_exact_mut(W).enumerate() {
            if y % 8 == 0 {
                polls += 1
            }
            for (x, p) in row.iter_mut().enumerate() {
                let inside = |r: (i32, i32, i32, i32)| {
                    x as i32 >= r.0
                        && (x as i32) < r.0 + r.2
                        && y as i32 >= r.1
                        && (y as i32) < r.1 + r.3
                };
                if inside(HUD_RECT) || (app.game.mode != Mode::Base && inside(FREE_SPINS_RECT)) {
                    continue;
                }
                *p = prior(*p, n, 50000);
            }
        }
    }
    for y in 0..W {
        for x in 0..W {
            if (x as i32 - 233).pow(2) + (y as i32 - 233).pow(2) > 233 * 233 {
                p[y * W + x] = 0;
            }
        }
    }
    polls
}
#[test]
fn full_frames_match_old_arithmetic_mask_hud_and_polling_across_all_transition_boundaries() {
    let mut seed = 0x345123ab_u32;
    let mut original = support::frame();
    for p in original.iter_mut() {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        *p = seed as u16;
    }
    let mut expected = support::frame();
    let mut actual = support::frame();
    for mode in [Mode::Train, Mode::Duel, Mode::Showdown, Mode::Base] {
        for origin in [0, u32::MAX - 100] {
            let mut app = App::new(5);
            app.game.mode = mode;
            app.game.phase = if mode == Mode::Base {
                Phase::Ready
            } else {
                Phase::Summary
            };
            app.game.since = origin;
            let ledger = wanted_round::save::encode(&app);
            for kind in 0..3 {
                app.result_transition = match kind {
                    0 => Transition::Idle,
                    1 => Transition::Exiting { since: origin },
                    _ => Transition::Restoring { since: origin },
                };
                for age in [0, 1, 25, 125, 249, 250, 251, 499, 500, 501] {
                    if kind == 0 && age >= 250 {
                        continue;
                    }
                    let now = origin.wrapping_add(age);
                    expected.copy_from_slice(&original[..]);
                    actual.copy_from_slice(&original[..]);
                    let polls = old_finish(&mut expected, &app, now);
                    let mut actual_polls = 0;
                    Canvas {
                        pixels: &mut actual,
                        data: support::BASE,
                        sprites: None,
                    }
                    .finish_scene_transition(&app, now, || actual_polls += 1);
                    assert_eq!(
                        actual, expected,
                        "{mode:?} origin{origin} kind{kind} age{age}"
                    );
                    assert_eq!(actual_polls, polls);
                    assert_eq!(wanted_round::save::encode(&app), ledger);
                }
            }
        }
    }
}
#[test]
fn span_fast_paths_and_lookup_agree_with_the_exhaustive_pixel_contract() {
    for (n, d) in [(0, 50000), (50000, 50000), (32500, 50000), (16250, 25000)] {
        let dim = Dim::new(n, d).unwrap();
        let mut p: Vec<_> = (0..=u16::MAX).collect();
        let expected: Vec<_> = p.iter().map(|&p| prior(p, n, d)).collect();
        dim.apply(&mut p);
        assert_eq!(p, expected);
    }
    // Every row/partial result restoration still uses the public whole-frame
    // admission checks covered by result_entry/feature_exit, not this helper.
    let mut app = App::new(9);
    app.screen = wanted_round::app::Screen::MainMenu;
    app.result_transition = Transition::Exiting { since: 0 };
    let mut p = support::frame();
    let old = p.clone();
    Canvas {
        pixels: &mut p,
        data: support::BASE,
        sprites: None,
    }
    .finish_scene_transition(&app, 500, || panic!("menu must not service a fade"));
    assert_eq!(p, old);
    let _ = NoReelEffects;
}

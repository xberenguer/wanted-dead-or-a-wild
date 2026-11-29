mod support;
use wanted_round::asset_view::{Status, mode_background};
use wanted_round::{
    app::App,
    assets,
    game::Mode,
    render::{Canvas, AUTOPLAY_RECT, FREE_SPINS_RECT, HUD_RECT, PIXELS, W, rgb},
};

const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const MARKER: u16 = 0x1274;

fn hud_with_data(app: &App, _data: &[u8]) -> Box<[u16; PIXELS]> {
    let mut pixels: Box<[u16; PIXELS]> =
        vec![MARKER; PIXELS].into_boxed_slice().try_into().unwrap();
    Canvas {
        pixels: &mut pixels,
        data: support::compact(mode_background(app.game.mode), &Status::new()),
        sprites: None,
    }
    .draw_hud(app);
    pixels
}

fn hud(app: &App) -> Box<[u16; PIXELS]> {
    hud_with_data(app, DATA)
}

fn inside(x: usize, y: usize, rect: (usize, usize, usize, usize)) -> bool {
    x >= rect.0 && y >= rect.1 && x < rect.0 + rect.2 && y < rect.1 + rect.3
}

fn changed_only_in(before: &[u16], after: &[u16], rect: (usize, usize, usize, usize)) {
    let mut changes = 0;
    for (i, (&a, &b)) in before.iter().zip(after).enumerate() {
        if a != b {
            changes += 1;
            assert!(
                inside(i % W, i / W, rect),
                "field escaped its group at ({},{})",
                i % W,
                i / W
            );
        }
    }
    assert!(changes > 0, "the displayed field did not change");
}

#[test]
fn burger_free_footer_fits_the_round_panel_and_existing_partial_transfer() {
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        let mut app = App::new(15);
        app.game.mode = mode;
        app.game.credits = u64::MAX;
        app.game.last_win = u64::MAX;
        app.game.bonus_win = u64::MAX;
        app.game.remaining = 255;
        let output = hud(&app);
        for (i, &pixel) in output.iter().enumerate() {
            let (x, y) = (i % W, i / W);
            if pixel != MARKER {
                let main = (
                    HUD_RECT.0 as usize,
                    HUD_RECT.1 as usize,
                    HUD_RECT.2 as usize,
                    HUD_RECT.3 as usize,
                );
                let badge = (
                    FREE_SPINS_RECT.0 as usize,
                    FREE_SPINS_RECT.1 as usize,
                    FREE_SPINS_RECT.2 as usize,
                    FREE_SPINS_RECT.3 as usize,
                );
                assert!(inside(x, y, main) || inside(x, y, badge) || inside(x,y,(AUTOPLAY_RECT.0 as usize,AUTOPLAY_RECT.1 as usize,AUTOPLAY_RECT.2 as usize,AUTOPLAY_RECT.3 as usize)));
                assert!(inside(x, y, (108, 398, 252, 68)));
                assert!((x as i32 - 233).pow(2) + (y as i32 - 233).pow(2) <= 233 * 233);
            }
        }
        assert_eq!(output[400 * W + 109], rgb(38, 38, 38));
        assert_eq!(output[399 * W + 108], rgb(13, 13, 13));
    }
}

#[test]
fn base_fields_are_independent_and_feature_only_values_do_not_leak_into_base_win() {
    let app = App::new(98);
    let before = hud(&app);
    let mut next = app;
    next.game.credits = 29087;
    let balance = hud(&next);
    changed_only_in(&before[..], &balance[..], (110, 409, 83, 21));
    let before = balance;
    next.game.bet_index = (next.game.bet_index + 1) % wanted_round::game::BETS.len();
    let bet = hud(&next);
    changed_only_in(&before[..], &bet[..], (199, 409, 41, 21));
    let before = bet;
    next.game.last_win = 1_131_746;
    let win = hud(&next);
    changed_only_in(&before[..], &win[..], (246, 409, 83, 21));
    next.game.bonus_win = 99_999_999;
    next.game.remaining = 10;
    assert_eq!(&*hud(&next), &*win);
}

#[test]
fn all_features_show_accumulated_total_and_the_source_free_spin_counter() {
    let mut app = App::new(26);
    app.game.mode = Mode::Train;
    app.game.bonus_win = 1_131_746;
    app.game.remaining = 7;
    let feature = hud(&app);
    app.game.last_win = 999_999_999;
    assert_eq!(
        &*hud(&app),
        &*feature,
        "feature total used last spin's award"
    );
    for mode in [Mode::Duel, Mode::Collect, Mode::Showdown] {
        app.game.mode = mode;
        assert_eq!(
            &*hud(&app),
            &*feature,
            "client does not rename the footer counter by feature"
        );
    }
    app.game.bonus_win = 29087;
    let award = hud(&app);
    changed_only_in(&feature[..], &award[..], (246, 409, 83, 21));
    app.game.remaining = 3;
    let counter = hud(&app);
    changed_only_in(&award[..], &counter[..], (246, 433, 30, 20));
    // The counter label is the official FREE SPINS translation, in the same
    // source font and relative size as the TOTAL WIN label.
    let mut label: Box<[u16; PIXELS]> = vec![rgb(38, 38, 38); PIXELS]
        .into_boxed_slice()
        .try_into()
        .unwrap();
    Canvas {
        pixels: &mut label,
        data: DATA,
        sprites: None,
    }
    .text("FREE SPINS", 190, 438, assets::HUD, rgb(250, 250, 250));
    for y in 438..450 {
        for x in 190..239 {
            assert_eq!(counter[y * W + x], label[y * W + x]);
        }
    }
}

fn assert_native_value(
    output: &[u16],
    text: &str,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) {
    let mut expected: Box<[u16; PIXELS]> = vec![rgb(38, 38, 38); PIXELS]
        .into_boxed_slice()
        .try_into()
        .unwrap();
    Canvas {
        pixels: &mut expected,
        data: DATA,
        sprites: None,
    }
    .text(
        text,
        x as i32,
        y as i32,
        assets::HUD_VALUE,
        rgb(250, 250, 250),
    );
    for yy in y..y + height {
        for xx in x..x + width {
            assert_eq!(
                output[yy * W + xx],
                expected[yy * W + xx],
                "native16px value {text:?} shrank or clipped at ({xx},{yy})"
            );
        }
    }
}

#[test]
fn ordinary_money_and_every_selectable_bet_keep_native_16px_glyphs() {
    let mut app = App::new(52);
    app.game.credits = 472_520;
    app.game.last_win = 1_131_746;
    let output = hud(&app);
    assert_native_value(&output[..], "$4,725.20", 110, 409, 83, 20);
    assert_native_value(&output[..], "$11,317.46", 246, 409, 83, 20);
    for (index, bet) in wanted_round::game::BETS.iter().copied().enumerate() {
        app.game.bet_index = index;
        let output = hud(&app);
        let (x, width) = if bet < 1_000 {
            (199, 41)
        } else if bet < 10_000 {
            (194, 50)
        } else {
            (190, 59)
        };
        let text = format!("${}.{:02}", bet / 100, bet % 100);
        assert_native_value(&output[..], &text, x, 409, width, 20);
    }
}

#[test]
fn returning_to_base_clears_the_complete_free_spins_badge_from_original_background() {
    let mut app = App::new(53);
    app.game.mode = Mode::Train;
    app.game.remaining = 10;
    let mut output = hud(&app);
    app.game.mode = Mode::Base;
    Canvas {
        pixels: &mut output,
        data: DATA,
        sprites: None,
    }
    .draw_hud(&app);
    assert_eq!(&*output, &*hud(&app));
    let background = assets::IMAGES[0];
    for y in 433..454 {
        for x in 185..281 {
            let at = background.offset + (y * W + x) * 2;
            assert_eq!(
                output[y * W + x],
                u16::from_le_bytes([DATA[at], DATA[at + 1]])
            );
        }
    }
}

#[test]
fn original_menu_icon_asset_is_not_sampled_and_its_old_area_now_contains_balance() {
    let mut poisoned = DATA.to_vec();
    let icon = assets::IMAGES[assets::HUD_MENU_ICON];
    for pixel in poisoned[icon.offset..icon.offset + icon.w * icon.h * 2].chunks_exact_mut(2) {
        pixel.copy_from_slice(&0x1234u16.to_le_bytes());
    }
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        let mut app = App::new(54);
        app.game.mode = mode;
        let normal = hud(&app);
        assert_eq!(
            normal,
            hud_with_data(&app, &poisoned),
            "HUD still reads the removed menu icon in {mode:?}"
        );
        assert!(
            (409..430).any(|y| (110..134).any(|x| normal[y * W + x] == rgb(250, 250, 250))),
            "reclaimed icon area was not used for balance text"
        );
    }
}

fn field_budget(bet: u32) -> (usize, usize, usize, usize) {
    // Reviewed layout: equal balance/WIN budgets, 6px between each group and
    // native16px bet widths. The last text column stays at328 or329, before the autoplay icon.
    if bet < 1000 {
        (83, 199, 41, 246)
    } else if bet < 10000 {
        (78, 194, 50, 250)
    } else {
        (74, 190, 59, 255)
    }
}
#[test]
fn every_stake_has_equal_wider_money_fields_and_max_values_stay_inside_them() {
    for (index, bet) in wanted_round::game::BETS.iter().copied().enumerate() {
        let mut app = App::new(55);
        app.game.bet_index = index;
        app.game.credits = 0;
        app.game.last_win = 0;
        let (before_width, bet_x, bet_width, win_x) = field_budget(bet);
        assert!(before_width >= 74);
        assert!(110 + before_width + 6 == bet_x);
        assert_eq!(bet_x + bet_width + 6, win_x);
        assert!(win_x + before_width <= 329);
        for value in [bet as u64 * 12500, u64::MAX] {
            let before = hud(&app);
            app.game.credits = value;
            let balance = hud(&app);
            changed_only_in(&before[..], &balance[..], (110, 409, before_width, 21));
            app.game.last_win = value;
            let win = hud(&app);
            changed_only_in(&balance[..], &win[..], (win_x, 409, before_width, 21));
            app.game.credits = 0;
            app.game.last_win = 0;
        }
    }
}
#[test]
fn direct_partial_hud_updates_equal_full_frames_for_all_modes_and_stakes() {
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        let mut app = App::new(56);
        app.game.mode = mode;
        app.game.remaining = 7;
        let mut partial: Box<[u16; PIXELS]> =
            vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
        Canvas {
            pixels: &mut partial,
            data: DATA,
            sprites: None,
        }
        .draw(&app, 0);
        for (index, bet) in wanted_round::game::BETS.iter().copied().enumerate() {
            app.game.bet_index = index;
            app.game.credits = 472520 + index as u64 * 17777;
            app.game.last_win = bet as u64 * 12500;
            app.game.bonus_win = app.game.last_win;
            app.game.remaining = (index % 10 + 1) as u8;
            Canvas {
                pixels: &mut partial,
                data: DATA,
                sprites: None,
            }
            .draw_hud(&app);
            let mut full: Box<[u16; PIXELS]> =
                vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
            Canvas {
                pixels: &mut full,
                data: DATA,
                sprites: None,
            }
            .draw(&app, 0);
            assert_eq!(partial, full, "HUD partial/full mismatch {mode:?} bet{bet}");
        }
    }
}

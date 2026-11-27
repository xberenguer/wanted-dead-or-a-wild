use wanted_round::{
    app::App,
    assets,
    game::Mode,
    render::{Canvas, FREE_SPINS_RECT, HUD_RECT, PIXELS, W, rgb},
};

const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const MARKER: u16 = 0x1274;

fn hud(app: &App) -> Box<[u16; PIXELS]> {
    let mut pixels: Box<[u16; PIXELS]> =
        vec![MARKER; PIXELS].into_boxed_slice().try_into().unwrap();
    Canvas {
        pixels: &mut pixels,
        data: DATA,
        sprites: None,
    }
    .draw_hud(app);
    pixels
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
fn footer_including_original_menu_glyph_fits_the_round_panel_and_partial_transfer() {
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
                assert!(inside(x, y, main) || inside(x, y, badge));
                assert!(inside(x, y, (108, 398, 252, 68)));
                assert!((x as i32 - 233).pow(2) + (y as i32 - 233).pow(2) <= 233 * 233);
            }
        }
        // Read the actual U+E907 glyph, rather than accepting a fabricated
        // three-line substitute or replacing it with a text character.
        let icon = assets::IMAGES[assets::HUD_MENU_ICON];
        let mut ink = 0;
        for y in 0..icon.h {
            for x in 0..icon.w {
                let at = icon.offset + (y * icon.w + x) * 2;
                let source = u16::from_le_bytes([DATA[at], DATA[at + 1]]);
                if source != 0xf81f {
                    ink += 1;
                    assert_eq!(output[(408 + y) * W + 112 + x], source);
                }
            }
        }
        assert!(ink > 0);
        assert_eq!(output[400 * W + 134], rgb(38, 38, 38));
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
    changed_only_in(&before[..], &balance[..], (136, 409, 83, 21));
    let before = balance;
    next.game.bet_index = (next.game.bet_index + 1) % wanted_round::game::BETS.len();
    let bet = hud(&next);
    changed_only_in(&before[..], &bet[..], (225, 409, 41, 21));
    let before = bet;
    next.game.last_win = 1_131_746;
    let win = hud(&next);
    changed_only_in(&before[..], &win[..], (272, 409, 83, 21));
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
    changed_only_in(&feature[..], &award[..], (272, 409, 83, 21));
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
    assert_native_value(&output[..], "$4,725.20", 136, 409, 83, 20);
    assert_native_value(&output[..], "$11,317.46", 272, 409, 83, 20);
    for (index, bet) in wanted_round::game::BETS.iter().copied().enumerate() {
        app.game.bet_index = index;
        let output = hud(&app);
        let (x, width) = if bet < 1_000 {
            (225, 41)
        } else if bet < 10_000 {
            (220, 50)
        } else {
            (216, 59)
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

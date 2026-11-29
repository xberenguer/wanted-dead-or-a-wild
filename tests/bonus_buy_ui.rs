use wanted_round::{
    app::{App, BuyAction, Screen},
    game::{BETS, Mode, Phase},
    render::{Canvas, PIXELS, W, rgb},
    save,
};

const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");

fn card(mode: Mode, stake: u32) -> App {
    let mut app = App::new(0x600d);
    app.game.bet_index = BETS.iter().position(|&v| v == stake).unwrap();
    app.game.credits = 10_000_000;
    app.volume = 1;
    app.small_button(false, 1);
    app.selected = match mode {
        Mode::Train => 0,
        Mode::Duel => 1,
        Mode::Collect => 2,
        _ => panic!("not a purchasable feature"),
    };
    app.large_button(false, 2);
    assert_eq!(app.screen, Screen::Confirm);
    app
}

#[test]
fn feature_cards_quote_the_live_stake_and_only_confirmed_purchases_debit_once() {
    for (mode, multiplier, spins) in [
        (Mode::Train, 80, 10),
        (Mode::Duel, 200, 10),
        (Mode::Collect, 400, 3),
    ] {
        for stake in [20, 800, 2500, 10000] {
            let mut app = card(mode, stake);
            let before = app.game.credits;
            let price = u64::from(stake) * multiplier;
            assert_eq!(app.buy_price(), price);
            assert_eq!(app.confirm, mode);
            assert_eq!(app.game.credits, before);
            app.large_button(false, 10); // Original card -> confirmation.
            assert!(app.buy_armed);
            assert_eq!(app.game.credits, before);
            app.large_button(false, 20); // Confirmation -> feature.
            assert_eq!(app.screen, Screen::Game);
            assert_eq!(app.game.credits, before - price);
            assert_eq!(app.game.mode, mode);
            assert_eq!(app.game.phase, Phase::Intro);
            assert_eq!(app.game.remaining, spins);
            app.large_button(false, 21); // Continue the intro, never debit twice.
            assert_eq!(app.game.credits, before - price);
            assert_eq!(app.volume, 1);
        }
    }
}

#[test]
fn physical_navigation_and_holds_cannot_purchase_or_start_autoplay() {
    let mut app = card(Mode::Duel, 200);
    let before = app.game.credits;
    app.large_button(true, 10);
    assert!(!app.buy_armed);
    assert_eq!(app.game.credits, before);
    app.large_button(false, 20);
    assert!(app.buy_armed);
    app.large_button(true, 30);
    assert!(app.buy_armed);
    app.small_button(false, 40); // Cancel only the pending confirmation.
    assert!(!app.buy_armed);
    assert_eq!(app.screen, Screen::Confirm);
    assert_eq!(app.buy_action, BuyAction::Buy);
    for expected in [
        BuyAction::DecreaseBet,
        BuyAction::IncreaseBet,
        BuyAction::Buy,
    ] {
        app.small_button(false, 50);
        assert_eq!(app.buy_action, expected);
    }
    app.large_button(false, 60);
    app.small_button(true, 70); // Back exits the complete card.
    assert_eq!(app.screen, Screen::MainMenu);
    assert!(!app.buy_armed);
    assert_eq!(app.selected, 1);
    assert_eq!(app.game.credits, before);
    assert_eq!(app.game.spins, 0);
    assert_eq!(app.auto, 0);
    assert_eq!(app.volume, 1);
}

#[test]
fn bet_controls_reprice_the_card_without_wrapping_at_either_endpoint() {
    let mut app = card(Mode::Collect, 20);
    let credits = app.game.credits;
    app.small_button(false, 10); // Buy -> decrease.
    app.large_button(false, 11);
    assert_eq!(app.game.bet(), 20);
    app.small_button(false, 12); // Increase.
    app.large_button(false, 13);
    assert_eq!(app.game.bet(), 40);
    assert_eq!(app.buy_price(), 16_000);
    assert_eq!(app.bet_change_since, Some(13));
    app.game.bet_index = BETS.len() - 1;
    app.large_button(false, 14);
    assert_eq!(app.game.bet(), 10000);
    assert_eq!(app.buy_price(), 4_000_000);
    assert_eq!(app.game.credits, credits);
    assert_eq!(app.game.spins, 0);
}

#[test]
fn balance_and_round_gates_are_rechecked_at_final_confirmation() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut app = card(mode, 200);
        let price = app.buy_price();
        app.game.credits = price - 1;
        app.large_button(false, 10);
        assert!(!app.buy_armed);
        assert_eq!(app.message, "LOW BALANCE");
        assert_eq!(app.game.credits, price - 1);
        app.game.credits = price;
        app.large_button(false, 20);
        assert!(app.buy_armed);
        app.game.credits = price - 1;
        app.large_button(false, 30);
        assert_eq!(app.screen, Screen::Confirm);
        assert!(!app.buy_armed);
        assert_eq!(app.game.credits, price - 1);
        app.game.credits = price;
        app.large_button(false, 40);
        app.game.phase = Phase::Award;
        app.large_button(false, 50);
        assert_eq!(app.game.credits, price);
        assert_eq!(app.game.mode, Mode::Base);
        assert_eq!(app.message, "BONUS UNAVAILABLE");
    }
}

#[test]
fn a_changed_quote_requires_new_confirmation_and_never_buys_a_different_stake() {
    let mut app = card(Mode::Duel, 800);
    let before = app.game.credits;
    app.large_button(false, 10);
    app.game.change_bet(1); // A protocol/settings change outside this card.
    app.large_button(false, 20);
    assert_eq!(app.game.bet(), 1000);
    assert_eq!(app.message, "BET CHANGED");
    assert_eq!(app.game.credits, before);
    assert!(!app.buy_armed);
    app.large_button(false, 30);
    app.large_button(false, 40);
    assert_eq!(app.game.credits, before - 200_000);
}

#[test]
fn reopening_and_rebooting_never_restore_purchase_consent() {
    let mut app = card(Mode::Train, 2500);
    let before = app.game.credits;
    app.large_button(false, 10);
    assert!(app.buy_armed);
    let loaded = save::decode(&save::encode(&app), 500).unwrap();
    assert_eq!(loaded.screen, Screen::Game);
    assert!(!loaded.buy_armed);
    assert_eq!(loaded.game.credits, before);
    assert_eq!(loaded.game.bet(), 2500);
    assert_eq!(loaded.volume, 1);
    app.small_button(true, 20);
    app.large_button(false, 30);
    assert_eq!(app.screen, Screen::Confirm);
    assert!(!app.buy_armed);
    assert_eq!(app.game.credits, before);
}

fn render(app: &App, full: bool) -> Box<[u16; PIXELS]> {
    let mut pixels: Box<[u16; PIXELS]> =
        vec![0x1274; PIXELS].into_boxed_slice().try_into().unwrap();
    let mut canvas = Canvas {
        pixels: &mut pixels,
        data: DATA,
        sprites: None,
    };
    if full {
        canvas.draw(app, 100);
    } else {
        canvas.draw_buy_confirm(app, 100);
    }
    pixels
}

#[test]
fn focused_card_preserves_the_original_white_green_palette_and_fits_the_circle() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut app = card(mode, 800);
        for armed in [false, true] {
            app.buy_armed = armed;
            let pixels = render(&app, false);
            assert_eq!(pixels[76 * W + 233], rgb(255, 255, 255));
            assert_eq!(pixels[344 * W + 100], rgb(255, 255, 255));
            assert_eq!(pixels[399 * W + 233], rgb(67, 160, 71));
            assert_eq!(pixels[359 * W + 102], rgb(0, 0, 0)); // Clear button-only focus.
            assert_eq!(pixels[360 * W + 103], rgb(0, 0, 0));
            assert_eq!(pixels[361 * W + 102], rgb(67, 160, 71)); // Original inner fill.
            assert_eq!(pixels[89 * W + 117], rgb(66, 66, 66));
            assert!(
                (370..391).any(|y| pixels[y * W + 190..y * W + 276].contains(&rgb(255, 255, 255)))
            );
            for (i, &pixel) in pixels.iter().enumerate() {
                if pixel != 0x1274 {
                    let (x, y) = ((i % W) as i32, (i / W) as i32);
                    assert!(
                        (x - 233).pow(2) + (y - 233).pow(2) <= 233 * 233,
                        "{mode:?}: card escaped the display at{x},{y}"
                    );
                    assert!(
                        (x >= 97 && x < 369 && y >= 76 && y < 400)
                            || (y >= 408 && y < 448 && x >= 100 && x < 366)
                    );
                }
            }
        }
        app.buy_armed = false;
        app.buy_action = BuyAction::IncreaseBet;
        let pixels = render(&app, false);
        assert_eq!(pixels[399 * W + 233], rgb(76, 175, 80));
        assert_eq!(pixels[89 * W + 315], rgb(0, 0, 0));
        assert_eq!(pixels[90 * W + 316], rgb(242, 233, 199));
    }
}

#[test]
fn changed_bet_updates_both_displayed_stake_and_feature_price() {
    let mut app = card(Mode::Collect, 800);
    let before = render(&app, false);
    app.game.change_bet(1);
    let after = render(&app, false);
    for (top, bottom) in [(100, 123), (320, 344)] {
        assert!(
            (top..bottom)
                .any(|y| before[y * W + 160..y * W + 306] != after[y * W + 160..y * W + 306])
        );
    }
    // Authentic imagery and feature text are stable while the stake changes.
    assert_eq!(&before[130 * W..297 * W], &after[130 * W..297 * W]);
}

#[test]
fn optional_layout_previews() {
    use std::io::Write;
    let Some(dir) = std::env::var_os("BONUS_UI_PREVIEW_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    for (mode, name) in [
        (Mode::Train, "train"),
        (Mode::Duel, "duel"),
        (Mode::Collect, "dead"),
    ] {
        let mut app = card(mode, 800);
        for armed in [false, true] {
            app.buy_armed = armed;
            let pixels = render(&app, true);
            let path = std::path::Path::new(&dir)
                .join(format!("{name}{}.ppm", if armed { "-confirm" } else { "" }));
            let mut out = std::fs::File::create(path).unwrap();
            write!(out, "P6\n{W} {W}\n255\n").unwrap();
            for &p in pixels.iter() {
                out.write_all(&[
                    (((p >> 11) & 31) * 255 / 31) as u8,
                    (((p >> 5) & 63) * 255 / 63) as u8,
                    ((p & 31) * 255 / 31) as u8,
                ])
                .unwrap();
            }
        }
    }
}

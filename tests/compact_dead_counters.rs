mod support;
use wanted_round::{
    app::App,
    assets,
    game::{Game, Mode, Phase},
    render::{Canvas, DEAD_COUNTER_RECT, PIXELS, W},
};
use wanted_round::{asset_bank::BackgroundMode, asset_view::Status};

const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const RECT: (usize, usize, usize, usize) = (80, 50, 320, 53);
const GOLDENS: &[(u8, u16, &[u8])] = &[
    (
        0,
        1,
        include_bytes!("fixtures/dead-counters/wilds-0-multiplier-1.rgb565"),
    ),
    (
        7,
        21,
        include_bytes!("fixtures/dead-counters/wilds-7-multiplier-21.rgb565"),
    ),
    (
        25,
        65535,
        include_bytes!("fixtures/dead-counters/wilds-25-multiplier-65535.rgb565"),
    ),
];

fn pixels(value: u16) -> Box<[u16; PIXELS]> {
    vec![value; PIXELS].into_boxed_slice().try_into().unwrap()
}

fn background_pixel(x: usize, y: usize) -> u16 {
    let at = assets::IMAGES[3].offset + (y * W + x) * 2;
    u16::from_le_bytes([DATA[at], DATA[at + 1]])
}

fn native_background() -> Box<[u16; PIXELS]> {
    let mut output = pixels(0);
    for y in 0..W {
        for x in 0..W {
            output[y * W + x] = background_pixel(x, y);
        }
    }
    output
}

fn assert_golden(output: &[u16], golden: &[u8], wilds: u8, multiplier: u16) {
    let (left, top, width, height) = RECT;
    assert_eq!(golden.len(), width * height * 2);
    for y in 0..height {
        for x in 0..width {
            let at = (y * width + x) * 2;
            let expected = u16::from_le_bytes([golden[at], golden[at + 1]]);
            assert_eq!(
                output[(top + y) * W + left + x],
                expected,
                "source PNG oracle mismatch at ({},{}), wilds{wilds} multiplier{multiplier}",
                left + x,
                top + y
            );
        }
    }
}

#[test]
fn collection_and_showdown_match_independent_raw_source_png_goldens() {
    for mode in [Mode::Collect, Mode::Showdown] {
        for &(wilds, multiplier, golden) in GOLDENS {
            let mut game = Game::new(1);
            game.mode = mode;
            game.collected = wilds;
            game.multiplier = multiplier;
            let mut output = native_background();
            Canvas {
                pixels: &mut output,
                data: support::compact(BackgroundMode::Dead, &Status::new()),
                sprites: None,
            }
            .draw_dead_counters(&game);
            assert_golden(&output[..], golden, wilds, multiplier);
        }
    }
}

#[test]
fn shortening_both_counter_values_erases_old_glyphs_without_a_full_draw() {
    for mode in [Mode::Collect, Mode::Showdown] {
        let mut game = Game::new(2);
        game.mode = mode;
        let mut output = native_background();
        for index in [2, 1, 0] {
            let (wilds, multiplier, golden) = GOLDENS[index];
            game.collected = wilds;
            game.multiplier = multiplier;
            Canvas {
                pixels: &mut output,
                data: support::compact(BackgroundMode::Dead, &Status::new()),
                sprites: None,
            }
            .draw_dead_counters(&game);
            assert_golden(&output[..], golden, wilds, multiplier);
        }
    }
}

#[test]
fn base_train_and_duel_never_draw_dead_counter_art_or_clear_their_cabinet() {
    for mode in [Mode::Base, Mode::Train, Mode::Duel] {
        let mut game = Game::new(3);
        game.mode = mode;
        game.collected = 25;
        game.multiplier = 65535;
        let mut output = pixels(0x4aad);
        Canvas {
            pixels: &mut output,
            data: support::compact(BackgroundMode::Dead, &Status::new()),
            sprites: None,
        }
        .draw_dead_counters(&game);
        assert!(output.iter().all(|&pixel| pixel == 0x4aad));
    }
}

#[test]
fn counter_updates_are_bounded_and_preserve_the_complete_central_logo() {
    let mut game = Game::new(4);
    game.mode = Mode::Collect;
    game.collected = 25;
    game.multiplier = 65535;
    let mut output = pixels(0x4aad);
    Canvas {
        pixels: &mut output,
        data: support::compact(BackgroundMode::Dead, &Status::new()),
        sprites: None,
    }
    .draw_dead_counters(&game);
    let (left, top, width, height) = DEAD_COUNTER_RECT;
    for y in 0..W {
        for x in 0..W {
            if !(left..left + width).contains(&(x as i32))
                || !(top..top + height).contains(&(y as i32))
            {
                assert_eq!(output[y * W + x], 0x4aad);
            }
        }
    }
    // The dirty upload crosses the logo, but may only restore its original
    // pixels. All art/text belongs to the two original side wood panels.
    for y in 70..103 {
        for x in 150..316 {
            assert_eq!(output[y * W + x], background_pixel(x, y));
        }
    }
    let mut app = App::new(5);
    app.game = game;
    for phase in [
        Phase::Ready,
        Phase::Spin,
        Phase::Award,
        Phase::Intro,
        Phase::Summary,
    ] {
        app.game.phase = phase;
        Canvas {
            pixels: &mut output,
            data: support::compact(BackgroundMode::Dead, &Status::new()),
            sprites: None,
        }
        .draw(&app, 702);
        for y in 50..103 {
            for x in 150..316 {
                let source=if phase==Phase::Summary {
                    let bytes=include_bytes!("fixtures/result_actors/header-scenery-only.rgb565");
                    let at=(2*166*83+(y-20)*166+x-150)*2;
                    u16::from_le_bytes([bytes[at],bytes[at+1]])
                }else{background_pixel(x,y)};
                let expected=source;
                assert_eq!(output[y*W+x],expected,"counter integration covered the logo in {phase:?}");
            }
        }
    }
}

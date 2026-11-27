//! Exercise the native appended-PSRAM layout using independent PNG goldens.
use wanted_round::{
    app::App,
    assets, feature_art as buy, feature_intro as intro,
    game::{Mode, Phase},
    render::{Canvas, PIXELS, W},
};
const BASE: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const BUY: &[u8] = include_bytes!("../assets/feature-buy/art.bin");
const INTRO: &[u8] = include_bytes!("../assets/feature-intro/duel.bin");
const GOLDEN: &[u8] = include_bytes!("../assets/feature-intro/duel-golden.rgb565");
fn resident() -> Vec<u8> {
    let mut data = BASE.to_vec();
    data.extend_from_slice(BUY);
    data.extend_from_slice(INTRO);
    data
}
fn frame() -> Box<[u16; PIXELS]> {
    vec![0x55aa; PIXELS].into_boxed_slice().try_into().unwrap()
}
#[test]
fn resident_source_art_matches_independent_plate_and_keeps_base_offsets() {
    let data = resident();
    assert_eq!(buy::RESIDENT_OFFSET, assets::ASSET_BYTES);
    assert_eq!(intro::RESIDENT_OFFSET, BASE.len() + BUY.len());
    assert_eq!(data.len(), intro::RESIDENT_OFFSET + intro::PACK_BYTES);
    assert_eq!(&data[..BASE.len()], BASE);
    assert_eq!(
        intro::Pack::open(INTRO).unwrap().header().frame_crc32,
        0x6d0084e1
    );
    let mut app = App::new(345);
    assert!(app.game.buy(Mode::Duel, 0));
    assert_eq!(app.game.phase, Phase::Intro);
    let before = wanted_round::save::encode(&app);
    for _ in 0..2 {
        let mut pixels = frame();
        Canvas {
            pixels: &mut pixels,
            data: &data,
            sprites: None,
        }
        .draw(&app, 1000);
        for (at, &actual) in pixels.iter().enumerate() {
            let x = at % W;
            let y = at / W;
            let expected = if (x as i32 - 233).pow(2) + (y as i32 - 233).pow(2) <= 233 * 233 {
                u16::from_le_bytes([GOLDEN[at * 2], GOLDEN[at * 2 + 1]])
            } else {
                0
            };
            assert_eq!(actual, expected, "source plate pixel{x},{y}");
        }
    }
    assert_eq!(wanted_round::save::encode(&app), before);
}
#[test]
fn corrupt_or_truncated_native_appendices_fail_before_any_drawing() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        let mut expected = frame();
        assert!(buy::draw_buy_icon(&mut expected, mode, 100, 100));
        let mut actual = frame();
        assert!(buy::draw_buy_icon_with_assets(
            &mut actual,
            &resident(),
            mode,
            100,
            100
        ));
        assert_eq!(actual, expected);
        let mut callbacks = 0;
        let mut polled = frame();
        assert!(buy::draw_buy_icon_with_assets_and_poll(
            &mut polled,
            &resident(),
            mode,
            100,
            100,
            || callbacks += 1
        ));
        assert_eq!(polled, expected);
        assert!(
            callbacks >= 60,
            "audio must be serviced between bounded art blocks"
        );
    }
    for cut in [
        BASE.len() + 1,
        intro::RESIDENT_OFFSET,
        intro::RESIDENT_OFFSET + INTRO.len() - 1,
    ] {
        let mut pixels = frame();
        assert!(!intro::draw_duel_plate(
            &mut pixels,
            &resident()[..cut],
            || {}
        ));
        assert!(pixels.iter().all(|&p| p == 0x55aa));
    }
    for (offset, is_buy) in [
        (buy::RESIDENT_OFFSET + BUY.len() - 1, true),
        (intro::RESIDENT_OFFSET + INTRO.len() - 1, false),
    ] {
        let mut data = resident();
        data[offset] ^= 1;
        let mut pixels = frame();
        if is_buy {
            assert!(!buy::draw_buy_icon_with_assets(
                &mut pixels,
                &data,
                Mode::Train,
                100,
                100
            ));
        } else {
            assert!(!intro::draw_duel_plate(&mut pixels, &data, || {}));
        }
        assert!(pixels.iter().all(|&p| p == 0x55aa));
    }
}

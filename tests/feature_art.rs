//! WFBUY003's production decoder is checked against scalar PNG projections,
//! not images made by the Rust renderer. The frozen goldens come from the
//! genuine source PNGs documented in assets/feature-buy/sources.json.
use wanted_round::{
    app::{App, BuyAction, Screen},
    feature_art::{self, Error, Pack},
    game::{Mode, Phase},
    render::{PIXELS, W},
    save::crc,
};

const DATA: &[u8] = include_bytes!("../assets/feature-buy/art.bin");
const GOLDENS: [&[u8]; 3] = [
    include_bytes!("../assets/feature-buy/train-white.rgb565"),
    include_bytes!("../assets/feature-buy/duel-white.rgb565"),
    include_bytes!("../assets/feature-buy/dead-white.rgb565"),
];
const SHAPES: [(usize, usize); 3] = [(98, 110), (108, 110), (136, 110)];
const CANARY: u16 = 0x6952;

fn canvas(color: u16) -> Box<[u16; PIXELS]> {
    vec![color; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn set16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}
fn set32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}
fn seal(bytes: &mut [u8]) {
    for index in 0..3 {
        let entry = 32 + index * 16;
        let start = u32_at(bytes, entry + 4) as usize;
        let end = start + u32_at(bytes, entry + 8) as usize;
        let checksum = crc(&bytes[start..end]);
        set32(bytes, entry + 12, checksum);
    }
    let len = bytes.len() as u32;
    set32(bytes, 12, len);
    let checksum = crc(&bytes[32..]);
    set32(bytes, 16, checksum);
}
fn seal_table(bytes: &mut [u8]) {
    let checksum = crc(&bytes[32..]);
    set32(bytes, 16, checksum);
}

#[test]
fn every_projected_png_pixel_matches_and_clipping_leaves_canaries_untouched() {
    let pack = Pack::open(DATA).unwrap();
    for index in 0..3 {
        let (width, height) = SHAPES[index];
        assert_eq!(pack.size(index).unwrap(), (width, height));
        assert_eq!(GOLDENS[index].len(), width * height * 2);
        for (x, y) in [
            (37, 53),
            (-1, -1),
            (1 - width as i32, 12),
            (12, 1 - height as i32),
            (W as i32 - 1, W as i32 - 1),
            (-(width as i32), 0),
            (0, -(height as i32)),
            (W as i32, 0),
            (0, W as i32),
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
            (i32::MIN, i32::MAX),
        ] {
            let mut actual = canvas(CANARY);
            let mut expected = canvas(CANARY);
            // Independent source-image crop: prepare white only under the
            // visible source rectangle, retaining colored outside canaries.
            for sy in 0..height {
                for sx in 0..width {
                    let dx = i64::from(x) + sx as i64;
                    let dy = i64::from(y) + sy as i64;
                    if !(0..W as i64).contains(&dx) || !(0..W as i64).contains(&dy) {
                        continue;
                    }
                    let dst = dy as usize * W + dx as usize;
                    let src = (sy * width + sx) * 2;
                    actual[dst] = 0xffff;
                    expected[dst] =
                        u16::from_le_bytes([GOLDENS[index][src], GOLDENS[index][src + 1]]);
                }
            }
            let changed = pack.draw(index, &mut actual, x, y).unwrap();
            assert_eq!(
                actual.as_slice(),
                expected.as_slice(),
                "icon{index}@{x},{y}"
            );
            assert!(changed <= width * height);
            if x <= -(width as i32) || y <= -(height as i32) || x >= W as i32 || y >= W as i32 {
                assert_eq!(changed, 0);
            }
        }
    }
}

#[test]
fn mode_helpers_choose_the_right_original_icon_and_reject_nonbuy_modes() {
    let pack = Pack::open(DATA).unwrap();
    for (index, mode) in [Mode::Train, Mode::Duel, Mode::Collect]
        .into_iter()
        .enumerate()
    {
        assert_eq!(feature_art::buy_icon_size(mode), Some(SHAPES[index]));
        let mut direct = canvas(0x174d);
        let mut helper = canvas(0x174d);
        pack.draw(index, &mut direct, 63, 77).unwrap();
        assert!(feature_art::draw_buy_icon(&mut helper, mode, 63, 77));
        assert_eq!(direct, helper);
    }
    let mut pixels = canvas(CANARY);
    for mode in [Mode::Base, Mode::Showdown] {
        assert_eq!(feature_art::buy_icon_size(mode), None);
        assert!(!feature_art::draw_buy_icon(&mut pixels, mode, 10, 10));
        assert!(pixels.iter().all(|&p| p == CANARY));
    }
    for index in [3, usize::MAX] {
        assert_eq!(pack.size(index), Err(Error::Entry));
        assert_eq!(pack.draw(index, &mut pixels, 0, 0), Err(Error::Entry));
        assert!(pixels.iter().all(|&p| p == CANARY));
    }
}

// A standards-compliant, literal-only LZ4 block keeps malformed shape tests
// independent of the production decompressor and the Python compressor.
fn literals(raw: &[u8]) -> Vec<u8> {
    let mut bytes = vec![(raw.len().min(15) as u8) << 4];
    if raw.len() >= 15 {
        let mut rest = raw.len() - 15;
        while rest >= 255 {
            bytes.push(255);
            rest -= 255;
        }
        bytes.push(rest as u8);
    }
    bytes.extend_from_slice(raw);
    bytes
}
fn fixture(width: u16, height: u16, rows: u16, raw: &[u8]) -> Vec<u8> {
    let packed = literals(raw);
    let mut body = Vec::new();
    body.extend_from_slice(&rows.to_le_bytes());
    body.extend_from_slice(&(raw.len() as u16).to_le_bytes());
    body.extend_from_slice(&(packed.len() as u32).to_le_bytes());
    body.extend_from_slice(&crc(raw).to_le_bytes());
    body.extend_from_slice(&packed);
    let mut bytes = vec![0; 80];
    bytes[..8].copy_from_slice(b"WFBUY003");
    set32(&mut bytes, 8, 3);
    for index in 0..3 {
        let at = 32 + index * 16;
        set16(&mut bytes, at, width);
        set16(&mut bytes, at + 2, height);
        let offset = bytes.len() as u32;
        set32(&mut bytes, at + 4, offset);
        set32(&mut bytes, at + 8, body.len() as u32);
        bytes.extend_from_slice(&body);
    }
    seal(&mut bytes);
    bytes
}
fn row(spans: &[(u16, &[(u16, u8)])]) -> Vec<u8> {
    let mut raw = (spans.len() as u16).to_le_bytes().to_vec();
    for &(x, pixels) in spans {
        raw.extend_from_slice(&x.to_le_bytes());
        raw.extend_from_slice(&(pixels.len() as u16).to_le_bytes());
        raw.extend(pixels.iter().map(|p| p.0 as u8));
        raw.extend(pixels.iter().map(|p| (p.0 >> 8) as u8));
        raw.extend(pixels.iter().map(|p| p.1));
    }
    raw
}

fn scalar_blend(dst: u16, src: u16, alpha: u8) -> u16 {
    let channel = |bits: u16, shift: u16, max: u16| {
        let s = ((src >> shift) & bits) * 255 / max;
        let d = ((dst >> shift) & bits) * 255 / max;
        let fraction = f64::from(alpha) / 255.;
        (f64::from(s) * fraction + f64::from(d) * (1. - fraction)).round() as u16
    };
    ((channel(31, 11, 31) >> 3) << 11)
        | ((channel(63, 5, 63) >> 2) << 5)
        | (channel(31, 0, 31) >> 3)
}

#[test]
fn planar_colors_and_all_alpha_tiers_blend_against_varied_underlays() {
    let mut raw = row(&[(0, &[(0xf800, 1), (0x07e0, 64)]), (3, &[(0x001f, 127)])]);
    raw.extend(row(&[(1, &[(0xffff, 128), (0x9d71, 254), (0x1aa9, 255)])]));
    let data = fixture(4, 2, 2, &raw);
    let pack = Pack::open(&data).unwrap();
    let authored = [
        (0, 0, 0xf800, 1),
        (1, 0, 0x07e0, 64),
        (3, 0, 0x001f, 127),
        (1, 1, 0xffff, 128),
        (2, 1, 0x9d71, 254),
        (3, 1, 0x1aa9, 255),
    ];
    for background in [0, 0xffff, 0x174d, 0xe351] {
        let mut pixels = canvas(background);
        let mut expected = canvas(background);
        for &(x, y, source, alpha) in &authored {
            expected[(y + 20) * W + x + 10] = scalar_blend(background, source, alpha);
        }
        assert_eq!(pack.draw(0, &mut pixels, 10, 20).unwrap(), 6);
        assert_eq!(pixels, expected);
    }
}

fn reject_before_drawing(bytes: &[u8]) {
    let mut pixels = canvas(CANARY);
    let result = Pack::open(bytes).and_then(|pack| pack.draw(0, &mut pixels, 0, 0));
    assert!(result.is_err(), "damaged pack unexpectedly opened");
    assert!(pixels.iter().all(|&p| p == CANARY));
}

#[test]
fn header_and_table_bounds_fail_closed_even_with_valid_outer_crc() {
    for len in [0, 1, 7, 8, 16, 31, 32, 79, DATA.len() - 1] {
        reject_before_drawing(&DATA[..len]);
    }
    for at in 0..32 {
        let mut bad = DATA.to_vec();
        bad[at] ^= 1;
        reject_before_drawing(&bad);
    }
    for (at, value, word) in [
        (32, 0, false),
        (32, 467, false),
        (34, 0, false),
        (34, 467, false),
        (36, 79, true),
        (36, 81, true),
        (36, u32::MAX, true),
        (40, 0, true),
        (40, u32::MAX, true),
        (52, 80, true),
        (68, 80, true),
    ] {
        let mut bad = DATA.to_vec();
        if word {
            set32(&mut bad, at, value);
        } else {
            set16(&mut bad, at, value as u16);
        }
        seal_table(&mut bad);
        reject_before_drawing(&bad);
    }
    let mut trailing = DATA.to_vec();
    trailing.push(0);
    seal(&mut trailing);
    reject_before_drawing(&trailing);
}

#[test]
fn block_bounds_decode_checks_and_late_corruption_are_validated_before_drawing() {
    let first = u32_at(DATA, 36) as usize;
    for (offset, value, word) in [
        (0, 0, false),
        (0, 9, false),
        (2, 0, false),
        (2, 8193, false),
        (4, 0, true),
        (4, u32::MAX, true),
        (8, 0, true),
    ] {
        let mut bad = DATA.to_vec();
        if word {
            set32(&mut bad, first + offset, value);
        } else {
            set16(&mut bad, first + offset, value as u16);
        }
        seal(&mut bad); // Recompute entry+outer CRC, reaching inner validation.
        reject_before_drawing(&bad);
    }
    for at in [first + 12, DATA.len() - 1] {
        let mut bad = DATA.to_vec();
        bad[at] ^= 0xff;
        seal(&mut bad);
        reject_before_drawing(&bad);
    }
    let mut truncated = DATA.to_vec();
    let last_entry = 32 + 2 * 16;
    let n = u32_at(&truncated, last_entry + 8);
    truncated.pop();
    set32(&mut truncated, last_entry + 8, n - 1);
    seal(&mut truncated);
    reject_before_drawing(&truncated);
}

#[test]
fn valid_checksums_do_not_authorize_invalid_row_spans_or_alpha() {
    let valid = row(&[(0, &[(0x1234, 255)])]);
    assert!(Pack::open(&fixture(2, 1, 1, &valid)).is_ok());
    let mut cases = vec![
        vec![],
        vec![1],
        vec![1, 0, 0],
        row(&[(0, &[])]),              // Empty span.
        row(&[(2, &[(0x1234, 255)])]), // Past the right edge.
        row(&[(1, &[(0x1234, 255), (0xabcd, 255)])]),
        row(&[(0, &[(0x1234, 0)])]), // Transparent pixels must be omitted.
        row(&[(1, &[(0x1234, 255)]), (0, &[(0xabcd, 255)])]),
        row(&[(0, &[(0x1234, 255)]), (0, &[(0xabcd, 255)])]),
    ];
    let mut trailing = valid.clone();
    trailing.push(0);
    cases.push(trailing);
    let mut truncated = valid.clone();
    truncated.pop();
    cases.push(truncated);
    for raw in cases {
        reject_before_drawing(&fixture(2, 1, 1, &raw));
    }
    for rows in [0, 2, 9] {
        reject_before_drawing(&fixture(2, 1, rows, &valid));
    }
    // A declared second source row must be present, and a second block cannot
    // be smuggled behind a complete first image.
    reject_before_drawing(&fixture(2, 2, 1, &valid));
}

#[test]
fn neither_the_menu_nor_buy_card_can_change_stake_during_an_unsettled_round() {
    for mode in [
        Mode::Base,
        Mode::Train,
        Mode::Duel,
        Mode::Collect,
        Mode::Showdown,
    ] {
        for phase in [
            Phase::Spin,
            Phase::Duel,
            Phase::Award,
            Phase::Intro,
            Phase::Summary,
        ] {
            let mut app = App::new(0x1250);
            app.game.mode = mode;
            app.game.phase = phase;
            let stake = app.game.bet();
            let credits = app.game.credits;
            app.screen = Screen::Menu;
            app.selected = 1;
            app.large_button(false, 1);
            app.large_button(true, 2);
            app.screen = Screen::Confirm;
            app.confirm = Mode::Train;
            for action in [
                BuyAction::DecreaseBet,
                BuyAction::IncreaseBet,
                BuyAction::Buy,
            ] {
                app.buy_action = action;
                app.large_button(false, 3);
            }
            assert_eq!(app.game.bet(), stake, "{mode:?}/{phase:?}");
            assert_eq!(app.game.credits, credits);
            assert!(!app.buy_armed);
        }
    }
}

//! Independent original-PNG/f32 compositor oracle; not original GPU identity.
use wanted_round::{
    body_player::SliceReader,
    countup_assets::{DrawParams, Font, Measure, Player, SCRATCH_BYTES},
};
const PACK: &[u8] = include_bytes!("../assets/countup/fonts.bin");
#[test]
fn authored_bright_color_and_float_alpha_match_independent_original_png_pixels() {
    let mut player = Player::new(SliceReader(PACK)).unwrap();
    let mut scratch = vec![0; SCRATCH_BYTES];
    for (font, text, color, expected) in [
        (0u8, "1.25", [1.0, 1.0, 1.0, 1.0], 1406010520u32),
        (0u8, "1.25", [2.125, 2.125, 2.125, 1.0], 3053964159u32),
        (0u8, "1.25", [2.5, 2.5, 2.5, 0.5], 3113592626u32),
        (0u8, "1.25", [0.4, 1.3, 0.7, 0.75], 1534885634u32),
        (0u8, "1.25", [1.0, 1.0, 1.0, 0.0], 3583429328u32),
        (0u8, "100.00", [1.0, 1.0, 1.0, 1.0], 1736447405u32),
        (0u8, "100.00", [2.125, 2.125, 2.125, 1.0], 3462132746u32),
        (0u8, "100.00", [2.5, 2.5, 2.5, 0.5], 2410708968u32),
        (0u8, "100.00", [0.4, 1.3, 0.7, 0.75], 3186169768u32),
        (0u8, "100.00", [1.0, 1.0, 1.0, 0.0], 3583429328u32),
        (1u8, "1.25", [1.0, 1.0, 1.0, 1.0], 841383160u32),
        (1u8, "1.25", [2.125, 2.125, 2.125, 1.0], 1345499288u32),
        (1u8, "1.25", [2.5, 2.5, 2.5, 0.5], 1117718838u32),
        (1u8, "1.25", [0.4, 1.3, 0.7, 0.75], 2612839909u32),
        (1u8, "1.25", [1.0, 1.0, 1.0, 0.0], 3583429328u32),
        (1u8, "100.00", [1.0, 1.0, 1.0, 1.0], 3242355026u32),
        (1u8, "100.00", [2.125, 2.125, 2.125, 1.0], 2569868752u32),
        (1u8, "100.00", [2.5, 2.5, 2.5, 0.5], 3613257334u32),
        (1u8, "100.00", [0.4, 1.3, 0.7, 0.75], 2796993764u32),
        (1u8, "100.00", [1.0, 1.0, 1.0, 0.0], 3583429328u32),
    ] {
        let font = if font == 0 {
            Font::Digits
        } else {
            Font::Winline
        };
        let layout = Measure::default().show(font, text, true).unwrap();
        let params = DrawParams {
            center_x: 64.25,
            center_y: 63.75,
            pixels_per_world: 111.,
            scale_x: 1.,
            scale_y: 1.,
            opacity: 211,
        };
        let mut pixels = vec![0x39e7; 128 * 128];
        let mut polls = 0;
        let stats = player
            .draw_with_color_and_poll(
                text,
                layout,
                params,
                color,
                &mut pixels,
                128,
                128,
                &mut scratch,
                || polls += 1,
            )
            .unwrap();
        let mut crc = !0u32;
        for byte in pixels.iter().flat_map(|p| p.to_le_bytes()) {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
            }
        }
        assert_eq!(!crc, expected, "{font:?} {text} {color:?}");
        if color[3] == 0. {
            assert_eq!(polls, 0);
            assert_eq!(stats.read_bytes, 0);
            assert_eq!(stats.blended_pixels, 0);
            assert!(pixels.iter().all(|&v| v == 0x39e7));
        } else {
            assert!(polls > 0);
            assert!(stats.blended_pixels > 0);
        }
    }
}

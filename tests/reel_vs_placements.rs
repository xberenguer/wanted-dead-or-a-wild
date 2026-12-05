//! Diagnostic CPU composition tests; not natural gameplay or GPU captures.
use wanted_round::{
    body_player::{self as body, Player, SliceReader},
    duel::{DURATION_US, Duel, FADE_MS, Fade, Sequence},
    game::{Game, Phase},
    numeric_overlay::{self as numeric, NumericPlayer},
    render::{PIXELS, W},
    vs_renderer::{self, Renderer},
};
const BODY: &[u8] = include_bytes!("../assets/vs/body.bin");
const METADATA: &[u8] = include_bytes!("../assets/vs/metadata.bin");
const GLYPHS: &[u8] = include_bytes!("../assets/vs/glyphs.bin");
const NOW: u32 = 20_000;
fn framebuffer() -> Box<[u16; PIXELS]> {
    vec![0; PIXELS].into_boxed_slice().try_into().unwrap()
}
struct Arenas {
    dictionary: Vec<u8>,
    compressed: Vec<u8>,
    decoded: Vec<u8>,
    glyphs: Vec<u8>,
    finals: Vec<u8>,
    scratch: Box<[u16; PIXELS]>,
}
impl Arenas {
    fn new() -> Self {
        Self {
            dictionary: vec![0; body::DICTIONARY_BYTES],
            compressed: vec![0; body::MAX_COMPRESSED_BYTES],
            decoded: vec![0; body::MAX_RLE_BYTES],
            glyphs: vec![0; vs_renderer::GLYPH_CACHE_BYTES],
            finals: vec![0; vs_renderer::FINAL_CACHE_BYTES],
            scratch: framebuffer(),
        }
    }
}
fn renderer_at(
    a: &mut Arenas,
    _source: bool,
) -> Renderer<'_, SliceReader<'static>, SliceReader<'static>, SliceReader<'static>> {
    let body = Player::open(SliceReader(BODY), &mut a.dictionary).unwrap();
    let numeric =
        NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), body.clips()).unwrap();
    Renderer::new(
        body,
        numeric,
        &mut a.compressed,
        &mut a.decoded,
        &mut a.glyphs,
        &mut a.finals,
        &mut a.scratch,
    )
    .unwrap()
}
fn sequence(actions: &[Duel], completed: u8, source_us: u32) -> Sequence {
    let mut result = Sequence::new(actions, false, NOW);
    result.completed = completed;
    result.source_us = source_us;
    result
}
struct Shift {
    dx: i32,
    dy: i32,
    hide: bool,
}
impl vs_renderer::Placements for Shift {
    fn placement(&mut self, _: bool, _: usize) -> Option<vs_renderer::Placement> {
        if self.hide {
            None
        } else {
            Some(vs_renderer::Placement {
                dx: self.dx,
                dy: self.dy,
            })
        }
    }
}
#[test]
fn shifted_current_and_fading_bodies_match_independent_raw_body_and_numeric_composition() {
    for finished in [false, true] {
        for alpha in [173u8, 255] {
            let mut a = Arenas::new();
            let mut renderer = renderer_at(&mut a, false);
            let action = Duel {
                column: 2,
                row: 2,
                bottom_wins: false,
                winner: 50,
                loser: 2,
            };
            let mut game = Game::new(1);
            let time = if finished { DURATION_US } else { 1_400_000 };
            let seq = sequence(
                &[action],
                u8::from(finished),
                if finished { 0 } else { time },
            );
            game.phase = if alpha == 255 {
                Phase::Duel
            } else {
                Phase::Spin
            };
            game.duels = if alpha == 255 { seq } else { Sequence::EMPTY };
            game.outgoing_duels = Fade {
                sequence: seq,
                since: NOW - (FADE_MS - u32::from(alpha) * FADE_MS / 255),
                duration_ms: FADE_MS,
            };
            // Use the exact existing native alpha integer convention as the expected input.
            let opacity = if alpha == 255 {
                255
            } else {
                game.outgoing_duels.alpha(NOW)
            };
            let mut actual = framebuffer();
            let mut expected = framebuffer();
            for (i, p) in actual.iter_mut().enumerate() {
                *p = if i % 2 == 0 { 0x1357 } else { 0x7bef }
            }
            expected.copy_from_slice(&actual[..]);
            let dx = 7;
            let dy = -13;
            assert!(renderer.draw_profiled_with_placements(
                &game,
                NOW,
                &mut actual,
                || 0,
                &mut Shift {
                    dx,
                    dy,
                    hide: false
                }
            ));
            let mut dictionary = vec![0; body::DICTIONARY_BYTES];
            let mut scratch = vec![0; body::MAX_COMPRESSED_BYTES];
            let mut decoded = vec![0; body::MAX_RLE_BYTES];
            let mut player = Player::open(SliceReader(BODY), &mut dictionary).unwrap();
            let clip = player.clip_for(action.row, body::Winner::Top).unwrap();
            let selection = player
                .at_time(clip, time as u64, body::Rate::NORMAL)
                .unwrap();
            let frame = player
                .decode(selection, &mut scratch, &mut decoded)
                .unwrap();
            let grid = body::RUNTIME_GRID;
            let origin_x =
                grid.left + i32::from(action.column) * wanted_round::render::REEL_PITCH_X + dx;
            let origin_y = grid.top + dy;
            frame
                .blit_rgb565_alpha(
                    &mut expected[..],
                    W,
                    W,
                    origin_x + body::BODY_X_OFFSET,
                    origin_y,
                    grid,
                    opacity,
                )
                .unwrap();
            let mut nums =
                NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), player.clips())
                    .unwrap();
            let mut glyph_data = vec![0; vs_renderer::GLYPH_CACHE_BYTES];
            let mut cache = numeric::GlyphCache::<26>::new(&mut glyph_data).unwrap();
            nums.draw(
                selection,
                numeric::DrawParams {
                    winner_value: action.winner,
                    opponent_value: action.loser,
                    origin_x,
                    origin_y,
                    opacity,
                    clip: grid,
                },
                &mut expected[..],
                W,
                W,
                &mut scratch,
                &mut cache,
            )
            .unwrap();
            assert_eq!(actual, expected, "finished{finished} alpha{opacity}");
        }
    }
}
#[test]
fn hidden_owner_does_not_touch_pixels_and_zero_placement_preserves_cache_baseline() {
    let mut a = Arenas::new();
    let mut r = renderer_at(&mut a, false);
    let action = Duel {
        column: 2,
        row: 1,
        bottom_wins: true,
        winner: 100,
        loser: 2,
    };
    let mut game = Game::new(1);
    game.phase = Phase::Award;
    game.duels = sequence(&[action], 1, 0);
    let mut baseline = framebuffer();
    assert!(r.draw(&game, NOW, &mut baseline));
    let mut hidden = framebuffer();
    hidden.fill(0x2468);
    assert!(r.draw_profiled_with_placements(
        &game,
        NOW,
        &mut hidden,
        || 0,
        &mut Shift {
            dx: 0,
            dy: 0,
            hide: true
        }
    ));
    assert!(hidden.iter().all(|p| *p == 0x2468));
    assert_eq!(r.numeric_pixels, 0);
    let mut shifted = framebuffer();
    assert!(r.draw_profiled_with_placements(
        &game,
        NOW,
        &mut shifted,
        || 0,
        &mut Shift {
            dx: -9,
            dy: 17,
            hide: false
        }
    ));
    let mut repeated = framebuffer();
    assert!(r.draw_profiled_with_placements(
        &game,
        NOW,
        &mut repeated,
        || 0,
        &mut Shift {
            dx: 0,
            dy: 0,
            hide: false
        }
    ));
    assert_eq!(
        baseline, repeated,
        "translated draw must not pollute canonical cache"
    );
}

#[test]
fn result_fade_applies_alpha_to_body_and_numerals_without_reusing_an_opaque_final_cache() {
    let action = Duel {
        column: 2,
        row: 2,
        bottom_wins: false,
        winner: 50,
        loser: 2,
    };
    let seq = sequence(&[action], 1, 0);
    let mut arena = Arenas::new();
    let mut renderer = renderer_at(&mut arena, false);
    // Prime the ordinary finished-frame cache before testing fractional opacity.
    let mut g = Game::new(1);
    g.phase = Phase::Award;
    g.duels = seq;
    let mut warm = framebuffer();
    assert!(renderer.draw(&g, NOW, &mut warm));
    for alpha in [255, 254, 128, 1, 0] {
        let mut actual = framebuffer();
        actual.fill(0x39e7);
        let mut expected = actual.clone();
        assert!(renderer.draw_result_fade_sequences(
            &seq,
            NOW,
            &mut actual,
            alpha,
            || 0,
            &mut Shift {
                dx: 0,
                dy: 0,
                hide: false
            }
        ));
        let mut dict = vec![0; body::DICTIONARY_BYTES];
        let mut scratch = vec![0; body::MAX_COMPRESSED_BYTES];
        let mut decoded = vec![0; body::MAX_RLE_BYTES];
        let mut p = Player::open(SliceReader(BODY), &mut dict).unwrap();
        let clip = p.clip_for(action.row, body::Winner::Top).unwrap();
        let selection = p
            .at_time(clip, DURATION_US as u64, body::Rate::NORMAL)
            .unwrap();
        let frame = p.decode(selection, &mut scratch, &mut decoded).unwrap();
        let grid = body::RUNTIME_GRID;
        let x = grid.left + 2 * wanted_round::render::REEL_PITCH_X;
        frame
            .blit_rgb565_alpha(
                &mut expected[..],
                W,
                W,
                x + body::BODY_X_OFFSET,
                grid.top,
                grid,
                alpha,
            )
            .unwrap();
        let mut numeric =
            NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), p.clips()).unwrap();
        let mut data = vec![0; vs_renderer::GLYPH_CACHE_BYTES];
        let mut cache = numeric::GlyphCache::<26>::new(&mut data).unwrap();
        numeric
            .draw(
                selection,
                numeric::DrawParams {
                    winner_value: 50,
                    opponent_value: 2,
                    origin_x: x,
                    origin_y: grid.top,
                    opacity: alpha,
                    clip: grid,
                },
                &mut expected[..],
                W,
                W,
                &mut scratch,
                &mut cache,
            )
            .unwrap();
        assert_eq!(actual, expected, "result alpha{alpha}");
    }
    assert_eq!(renderer.errors, 0);
}

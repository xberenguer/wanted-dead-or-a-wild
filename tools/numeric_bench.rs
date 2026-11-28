use std::{hint::black_box, time::Instant};
use wanted_round::{
    body_player::{self, Player, SliceReader},
    numeric_overlay::{self, DrawParams, GlyphCache, NumericPlayer},
    render::{PIXELS, W},
    vs_renderer,
};
fn main() {
    let root = std::env::args().nth(1).expect("repo path");
    let body = std::fs::read(format!("{root}/assets/vs/body.bin")).unwrap();
    let meta = std::fs::read(format!("{root}/assets/vs/metadata.bin")).unwrap();
    let glyph = std::fs::read(format!("{root}/assets/vs/glyphs.bin")).unwrap();
    let mut dictionary = vec![0; body_player::DICTIONARY_BYTES];
    let mut body = Player::open(SliceReader(&body), &mut dictionary).unwrap();
    let mut numeric =
        NumericPlayer::open(SliceReader(&meta), SliceReader(&glyph), body.clips()).unwrap();
    let mut arena = vec![0; vs_renderer::GLYPH_CACHE_BYTES];
    let mut cache = GlyphCache::<26>::new(&mut arena).unwrap();
    let mut compressed = vec![0; numeric_overlay::MAX_COMPRESSED_GLYPH_BYTES];
    let mut dst = vec![0x1357; PIXELS];
    for repeat in 0..4 {
        let start = Instant::now();
        let mut blended = 0usize;
        for clip in 0..10 {
            for sample in 0..164 {
                for (winner, loser) in [(25, 100), (2, 7)] {
                    let selection = body.at_index(clip, sample).unwrap();
                    let stats = numeric
                        .draw(
                            black_box(selection),
                            DrawParams {
                                winner_value: winner,
                                opponent_value: loser,
                                origin_x: 81 + i32::from(clip % 5) * 61,
                                origin_y: 111,
                                opacity: 255,
                                clip: body_player::RUNTIME_GRID,
                            },
                            black_box(&mut dst),
                            W,
                            W,
                            &mut compressed,
                            &mut cache,
                        )
                        .unwrap();
                    blended += stats.blended_pixels;
                }
            }
        }
        let elapsed = start.elapsed().as_micros();
        let checksum = dst
            .iter()
            .fold(0u64, |s, &p| s.wrapping_mul(31).wrapping_add(u64::from(p)));
        println!(
            "{{\"repeat\":{repeat},\"us\":{elapsed},\"blended\":{blended},\"checksum\":{checksum}}}"
        );
    }
}

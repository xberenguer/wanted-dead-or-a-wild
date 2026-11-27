//! Pixel regression oracle frozen from the pre-optimization production compositor.
//! This complements independent source body/numeric goldens in vs_assets.rs.
//! Regeneration is deliberate: UPDATE_VS_COMPOSITOR_GOLDENS=1 cargo test
//! --release --test vs_compositor -- --nocapture. CI never sets that variable.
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
const GOLDEN: &[u8] = include_bytes!("fixtures/vs/compositor-crc.u32le");
const NOW: u32 = 20_000;
const FINAL_CASES: usize = 10 * 5 * 13 * 2;
const TOTAL_CASES: usize = FINAL_CASES + 72 + 6 + 12;
type TestRenderer<'a> =
    Renderer<'a, SliceReader<'static>, SliceReader<'static>, SliceReader<'static>>;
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
// Keep allocation/constructor adaptation in this one helper when the production
// cache API adds an arena. The frozen pixels and case ordering must stay fixed.
fn renderer(arenas: &mut Arenas) -> TestRenderer<'_> {
    renderer_at(arenas, true)
}
fn renderer_at(arenas: &mut Arenas, source: bool) -> TestRenderer<'_> {
    let body = Player::open(SliceReader(BODY), &mut arenas.dictionary).unwrap();
    let numeric =
        NumericPlayer::open(SliceReader(METADATA), SliceReader(GLYPHS), body.clips()).unwrap();
    let construct = if source {
        Renderer::new_source
    } else {
        Renderer::new
    };
    construct(
        body,
        numeric,
        &mut arenas.compressed,
        &mut arenas.decoded,
        &mut arenas.glyphs,
        &mut arenas.finals,
        &mut arenas.scratch,
    )
    .unwrap()
}
const fn crc_table() -> [u32; 256] {
    let mut out = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut x = i as u32;
        let mut bit = 0;
        while bit < 8 {
            x = (x >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(x & 1));
            bit += 1;
        }
        out[i] = x;
        i += 1;
    }
    out
}
fn crc(pixels: &[u16]) -> u32 {
    const TABLE: [u32; 256] = crc_table();
    let mut crc = !0u32;
    for &pixel in pixels {
        for byte in pixel.to_le_bytes() {
            crc = (crc >> 8) ^ TABLE[((crc as u8) ^ byte) as usize];
        }
    }
    !crc
}
fn framebuffer() -> Box<[u16; PIXELS]> {
    vec![0; PIXELS].into_boxed_slice().try_into().unwrap()
}
fn fill_underlay(pixels: &mut [u16; PIXELS], pattern: u32) {
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let x = (index % W) as u32;
        let y = (index / W) as u32;
        // Two unrelated full RGB565 patterns ensure transparent/alpha pixels
        // cannot accidentally reuse a background flattened into cached sprites.
        let v = if pattern == 0 {
            ((x * 7 + y * 3) & 31) << 11 | ((x * 5 + y * 11) & 63) << 5 | ((x * 13 + y * 17) & 31)
        } else {
            let hash = (x + pattern * 47).wrapping_mul(0x9e37_79b9)
                ^ (y + pattern * 71).wrapping_mul(0x85eb_ca6b);
            (hash ^ (hash >> 16)) & 65535
        };
        *pixel = v as u16;
    }
}
fn sequence(actions: &[Duel], completed: u8, source_us: u32) -> Sequence {
    let mut sequence = Sequence::new(actions, false, NOW);
    sequence.completed = completed;
    sequence.source_us = source_us;
    sequence
}
fn action(column: u8, row: u8, bottom_wins: bool, value_index: usize) -> Duel {
    Duel {
        column,
        row,
        bottom_wins,
        winner: numeric::VALUES[value_index],
        // Permutation covers all13 opposing values, including both2/3digits.
        loser: numeric::VALUES[(value_index * 5 + 3) % 13],
    }
}
fn record(
    renderer: &mut TestRenderer<'_>,
    game: &Game,
    now: u32,
    underlay: &[u16; PIXELS],
    pixels: &mut [u16; PIXELS],
    checksums: &mut Vec<u32>,
) {
    pixels.copy_from_slice(underlay);
    assert!(
        renderer.draw(game, now, pixels),
        "case{} draw",
        checksums.len()
    );
    assert_eq!(renderer.errors, 0);
    for y in 0..W {
        let row = y * W;
        if !(body::GRID.top as usize..body::GRID.bottom as usize).contains(&y) {
            assert_eq!(&pixels[row..row + W], &underlay[row..row + W]);
        } else {
            let left = row + body::GRID.left as usize;
            let right = row + body::GRID.right as usize;
            assert_eq!(&pixels[row..left], &underlay[row..left]);
            assert_eq!(&pixels[right..row + W], &underlay[right..row + W]);
        }
    }
    checksums.push(crc(pixels));
}
#[test]
fn full_compositor_pixels_match_frozen_preoptimization_baseline() {
    let mut arenas = Arenas::new();
    // Deliberately keep ONE renderer alive across ALL cases: body/numeric keys,
    // eviction, repeated final hits, and draw order are exercised together.
    let mut renderer = renderer(&mut arenas);
    let mut game = Game::new(0x1e57_cafe);
    let mut pixels = framebuffer();
    let mut backgrounds = [framebuffer(), framebuffer()];
    fill_underlay(&mut backgrounds[0], 0);
    fill_underlay(&mut backgrounds[1], 1);
    let mut checksums = Vec::with_capacity(TOTAL_CASES);
    // Order: row0..4, top then bottom, col0..4,13value pairs,underlay0/1.
    game.phase = Phase::Ready;
    for row in 0..5 {
        for bottom in [false, true] {
            for column in 0..5 {
                for pair in 0..13 {
                    game.duels = sequence(&[action(column, row, bottom, pair)], 1, DURATION_US);
                    for underlay in &backgrounds {
                        record(
                            &mut renderer,
                            &game,
                            NOW,
                            underlay,
                            &mut pixels,
                            &mut checksums,
                        );
                    }
                }
            }
        }
    }
    assert_eq!(checksums.len(), FINAL_CASES);
    let actions = [
        action(4, 0, false, 12),
        action(1, 4, true, 1),
        action(3, 1, true, 10),
        action(0, 3, false, 11),
        action(2, 2, true, 8),
    ];
    // Completed prefixes0..4 plus one active pose at7 distinct source times.
    // Overlapping body overscan makes left/right draw order observable.
    game.phase = Phase::Duel;
    for completed in 0..5 {
        for time in [
            0, 150_000, 900_000, 2_750_000, 2_800_000, 4_233_300, 4_600_000,
        ] {
            game.duels = sequence(&actions, completed, time);
            for underlay in &backgrounds {
                record(
                    &mut renderer,
                    &game,
                    NOW,
                    underlay,
                    &mut pixels,
                    &mut checksums,
                );
            }
        }
    }
    game.phase = Phase::Ready;
    game.duels = sequence(&actions, 5, DURATION_US);
    for underlay in &backgrounds {
        record(
            &mut renderer,
            &game,
            NOW,
            underlay,
            &mut pixels,
            &mut checksums,
        );
    }
    // Force the same final key to hit repeatedly as both its fresh underlay and
    // displayed numeric values change. No already-composited framebuffer reused.
    let mut dynamic = framebuffer();
    for frame in 0..6 {
        fill_underlay(&mut dynamic, frame + 2);
        game.duels = sequence(
            &[action(2, 2, false, (frame as usize * 3) % 13)],
            1,
            DURATION_US,
        );
        record(
            &mut renderer,
            &game,
            NOW,
            &dynamic,
            &mut pixels,
            &mut checksums,
        );
    }
    // Outgoing retained layers must blend against the NEW underlay at every
    // opacity, including alpha255/253/212/127/1 and terminal zero.
    game.phase = Phase::Spin;
    game.duels = Sequence::EMPTY;
    game.outgoing_duels = Fade {
        sequence: sequence(&actions, 5, DURATION_US),
        since: NOW,
        duration_ms: FADE_MS,
    };
    for elapsed in [0, 1, 33, 100, 199, 200] {
        for underlay in &backgrounds {
            record(
                &mut renderer,
                &game,
                NOW + elapsed,
                underlay,
                &mut pixels,
                &mut checksums,
            );
            if elapsed == 200 {
                assert_eq!(pixels.as_ref(), underlay.as_ref());
            }
        }
    }
    assert_eq!(checksums.len(), TOTAL_CASES);
    let bytes: Vec<u8> = checksums.iter().flat_map(|crc| crc.to_le_bytes()).collect();
    if std::env::var("UPDATE_VS_COMPOSITOR_GOLDENS").as_deref() == Ok("1") {
        assert!(
            std::env::var_os("CI").is_none() && std::env::var_os("GITHUB_ACTIONS").is_none(),
            "golden updates are disabled in CI"
        );
        std::fs::write(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/vs/compositor-crc.u32le"
            ),
            &bytes,
        )
        .unwrap();
        eprintln!(
            "Wrote{} preoptimization cases /{} CRC bytes",
            checksums.len(),
            bytes.len()
        );
        return;
    }
    assert_eq!(GOLDEN.len(), TOTAL_CASES * 4, "fixture schema/case count");
    for (index, (&got, expected)) in checksums.iter().zip(GOLDEN.chunks_exact(4)).enumerate() {
        assert_eq!(
            got,
            u32::from_le_bytes(expected.try_into().unwrap()),
            "VS compositor case{index}"
        );
    }
}

#[test]
fn skipping_only_provably_covered_static_ink_preserves_the_complete_reel_composition() {
    use wanted_round::{
        app::App,
        assets,
        game::{Mode, VS},
        render::Canvas,
    };
    const DATA: &[u8] = include_bytes!("../assets/wanted-assets.bin");
    let start = assets::IMAGES[5].offset;
    let sprites = &DATA[start..start + 17 * 64 * 64 * 2];
    let mut arenas = Arenas::new();
    let mut renderer = renderer_at(&mut arenas, false);
    let mut app = App::new(123);
    let mut reference = framebuffer();
    let mut optimized = framebuffer();
    let mut skipped = 0;
    let mut cases = 0;
    for variant in 0..10 {
        for mode in [Mode::Base, Mode::Duel] {
            for completed in 0..=5 {
                for phase in [Phase::Duel, Phase::Award, Phase::Ready] {
                    app.game.mode = mode;
                    app.game.phase = phase;
                    app.game.since = NOW;
                    for row in 0..5 {
                        for column in 0..5 {
                            app.game.grid[row][column] = ((row * 5 + column + variant) % 17) as u8;
                        }
                    }
                    let actions: [Duel; 5] = core::array::from_fn(|column| {
                        let d = action(
                            column as u8,
                            ((column + variant) % 5) as u8,
                            variant >= 5,
                            (column * 3 + variant) % 13,
                        );
                        app.game.grid[d.row as usize][column] = VS;
                        d
                    });
                    app.game.duels = sequence(&actions, completed, 900_000);
                    reference.fill(0x7bdf);
                    Canvas {
                        pixels: &mut reference,
                        data: DATA,
                        sprites: Some(sprites),
                    }
                    .draw_reels(&app, NOW);
                    assert!(renderer.draw(&app.game, NOW, &mut reference));
                    let mask = renderer.occluded_symbols(&app.game, sprites);
                    assert_eq!(renderer.occluded_symbols(&app.game, sprites), mask);
                    skipped += mask.count_ones();
                    cases += 1;
                    optimized.fill(0x7bdf);
                    Canvas {
                        pixels: &mut optimized,
                        data: DATA,
                        sprites: Some(sprites),
                    }
                    .draw_reels_layers(
                        &app,
                        NOW,
                        mask,
                        renderer.background_rows(&app.game),
                    );
                    assert!(renderer.draw(&app.game, NOW, &mut optimized));
                    assert_eq!(
                        reference, optimized,
                        "variant{variant} mode{mode:?} completed{completed} phase{phase:?}"
                    );
                }
            }
        }
    }
    assert_eq!(cases, 360);
    assert!(
        skipped > 1000,
        "must exercise real hidden ink, not a no-op mask"
    );
    app.game.phase = Phase::Spin;
    assert_eq!(
        renderer.occluded_symbols(&app.game, sprites),
        0,
        "outgoing fades must retain the moving underlay"
    );
}

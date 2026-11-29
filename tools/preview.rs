use std::{fs, io::Write};
use wanted_round::{
    app::{App, Screen},
    game::{Mode, Phase},
    render::{Canvas, PIXELS},
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let data = fs::read("assets/wanted-assets.bin").unwrap();
    let mut pixels = Box::new([0u16; PIXELS]);
    let mut app = App::new(3747);
    let now = args
        .get(3)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(700);
    if let Some(s) = args.get(1) {
        match s.as_str() {
            "splash" => { app = App::fresh_boot(3747, None); }
            "autoplay" => { app.start_autoplay(wanted_round::app::AUTO_INFINITE); }
            "autoplay-duel" => { app.start_autoplay(wanted_round::app::AUTO_INFINITE); app.game.mode=Mode::Duel; app.game.remaining=10; }
            "duel" => {
                app.game.mode = Mode::Duel;
                app.game.phase = Phase::Duel;
                app.game.vs_reels = 10;
                app.game.mults = [0, 5, 0, 25, 0];
                app.game.opponents = [0, 50, 0, 3, 0];
                app.game.grid[1][1] = wanted_round::game::VS;
                app.game.grid[3][3] = wanted_round::game::VS;
                app.game.duels = wanted_round::duel::Sequence::new(
                    &[
                        wanted_round::duel::Duel {
                            column: 1,
                            row: 1,
                            bottom_wins: true,
                            winner: 5,
                            loser: 50,
                        },
                        wanted_round::duel::Duel {
                            column: 3,
                            row: 3,
                            bottom_wins: false,
                            winner: 25,
                            loser: 3,
                        },
                    ],
                    false,
                    0,
                );
                app.game.duels.tick(now, false);
            }
            "train" => {
                app.game.mode = Mode::Train;
                app.game.sticky = 0x118104;
                app.game.remaining = 7;
            }
            "dead" => {
                app.game.mode = Mode::Collect;
                app.game.collected = 7;
                app.game.multiplier = 14;
                app.game.remaining = 2;
            }
            "win" => {
                app.game.grid = [[1, 2, 3, 4, 5]; 5];
                app.game.grid[2] = [6, 6, 6, 1, 2];
                app.game.phase = Phase::Award;
                app.game.result = wanted_round::game::evaluate(&app.game.grid, &[0; 5], 200, 1);
                app.game.last_win = app.game.result.total;
            }
            "spin" => {
                app.game.spin(0);
                app.game.tick(now);
            }
            "menu" => {
                app.screen = Screen::Menu;
            }
            "volume" => {
                app.screen = Screen::Volume;
                app.volume = 3;
            }
            _ => {}
        }
    }
    Canvas {
        sprites: None,
        pixels: &mut pixels,
        data: &data,
    }
    .draw(&app, now);
    if app.screen == Screen::Game && app.game.duels.count != 0 {
        use wanted_round::{
            body_player::{self, Player, SliceReader},
            numeric_overlay::NumericPlayer,
            vs_renderer::{self, Renderer},
        };
        let body = fs::read("assets/vs/body.bin").unwrap();
        let metadata = fs::read("assets/vs/metadata.bin").unwrap();
        let glyphs = fs::read("assets/vs/glyphs.bin").unwrap();
        let mut dictionary = vec![0u8; body_player::DICTIONARY_BYTES];
        let body = Player::open(SliceReader(&body), &mut dictionary).unwrap();
        let numeric =
            NumericPlayer::open(SliceReader(&metadata), SliceReader(&glyphs), body.clips())
                .unwrap();
        let mut compressed = vec![0; body_player::MAX_COMPRESSED_BYTES];
        let mut decoded = vec![0; body_player::MAX_RLE_BYTES];
        let mut cache = vec![0; vs_renderer::GLYPH_CACHE_BYTES];
        let mut finals = vec![0; vs_renderer::FINAL_CACHE_BYTES];
        let mut composite: Box<[u16; PIXELS]> =
            vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
        let mut vs = Renderer::new(
            body,
            numeric,
            &mut compressed,
            &mut decoded,
            &mut cache,
            &mut finals,
            &mut composite,
        )
        .unwrap();
        assert!(vs.draw(&app.game, now, &mut pixels));
    }
    let mut out =
        fs::File::create(args.get(2).map(String::as_str).unwrap_or("preview.ppm")).unwrap();
    write!(out, "P6\n466 466\n255\n").unwrap();
    for p in pixels.iter() {
        out.write_all(&[
            (((p >> 11) & 31) * 255 / 31) as u8,
            (((p >> 5) & 63) * 255 / 63) as u8,
            ((p & 31) * 255 / 31) as u8,
        ])
        .unwrap();
    }
}

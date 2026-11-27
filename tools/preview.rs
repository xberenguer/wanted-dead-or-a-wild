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
            "duel" => {
                app.game.mode = Mode::Duel;
                app.game.phase = Phase::Duel;
                app.game.vs_reels = 10;
                app.game.mults = [0, 5, 0, 25, 0];
                app.game.opponents = [0, 50, 0, 3, 0];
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

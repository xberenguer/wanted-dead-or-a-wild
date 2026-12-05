//! Diagnostic render fixtures, not alleged natural gameplay or original54
//! screenshots. Source-reference matrix IDs are crosswalked separately.
mod support;
use wanted_round::{
    asset_view::{self, Status},
    render::Canvas,
};
const NAMES: [&str; 54] = [
    "startup-zero",
    "startup-funded",
    "credits-focus0",
    "credits-focus1",
    "credits-focus2",
    "credits-focus3",
    "credits-focus4",
    "credits-focus5",
    "credits-focus6",
    "credits-focus7",
    "credits-focus8",
    "credits-insert",
    "credits-cancel",
    "menu0",
    "menu1",
    "menu2",
    "menu3",
    "menu4",
    "menu5",
    "menu9",
    "menu12",
    "volume0",
    "volume1",
    "volume3",
    "volume10",
    "volume100",
    "info0",
    "info1",
    "info2",
    "history-empty",
    "buy-train-minus",
    "buy-train-plus",
    "buy-train-buy",
    "buy-duel-minus",
    "buy-duel-plus",
    "buy-duel-buy",
    "buy-dead-minus",
    "buy-dead-plus",
    "buy-dead-buy",
    "base-ready",
    "base-spin-early",
    "base-spin-brake",
    "base-spin-turbo",
    "base-award",
    "train-ready",
    "train-spin",
    "train-intro",
    "train-summary",
    "duel-ready",
    "duel-intro",
    "duel-activeVS",
    "dead-ready",
    "dead-intro",
    "showdown-ready",
];
fn now(id: usize) -> u32 {
    match id {
        40 => 75,
        41 => 1300,
        42 => 400,
        50 => 900,
        _ => 700,
    }
}
macro_rules! fixture {
    ($lib:ident,$id:expr) => {{
        use $lib::{
            app::{App, BuyAction, Screen},
            game::{self, Mode, Phase},
        };
        let id = $id;
        let mut app = App::new(3747);
        match id {
            0 | 1 => {
                app.screen = Screen::Startup;
                app.game.credits = if id == 0 { 0 } else { 500000 };
            }
            2..=12 => {
                app.screen = Screen::Credits;
                app.game.credits = if id % 2 == 0 { 0 } else { 500000 };
                let focus = if id <= 10 {
                    (id - 2) as u8
                } else if id == 11 {
                    $lib::credits::INSERT
                } else {
                    $lib::credits::CANCEL
                };
                while app.credit_editor.focus() != focus {
                    app.credit_editor
                        .input($lib::credits::Input::Next, |_| false);
                }
            }
            13..=20 => {
                if id<=16 {app.screen=Screen::MainMenu;app.selected=id-13;}
                else {app.screen=Screen::Menu;app.selected=[11,9,12,15][id-17];}
            }
            21..=25 => {
                app.screen = Screen::Volume;
                app.volume = [0, 1, 3, 10, 100][id - 21];
            }
            26..=28 => {
                app.screen = Screen::Info;
                app.info_page = id - 26;
            }
            29 => app.screen = Screen::History,
            30..=38 => {
                app.screen = Screen::Confirm;
                app.confirm = [Mode::Train, Mode::Duel, Mode::Collect][(id - 30) / 3];
                app.buy_action = [
                    BuyAction::DecreaseBet,
                    BuyAction::IncreaseBet,
                    BuyAction::Buy,
                ][(id - 30) % 3];
                app.buy_armed = id == 38;
            }
            39 => {}
            40..=42 => {
                app.game.turbo = id == 42;
                assert!(app.game.spin(0));
            }
            43 => {
                app.game.phase = Phase::Award;
                app.game.grid = [[1; 5]; 5];
                app.game.result = game::evaluate(&app.game.grid, &[0; 5], app.game.bet(), 1);
                app.game.last_win = app.game.result.total;
            }
            44..=47 => {
                app.game.mode = Mode::Train;
                app.game.remaining = 7;
                app.game.bonus_win = 8900;
                app.game.sticky = 0x118104;
                app.game.phase = match id {
                    45 => Phase::Spin,
                    46 => Phase::Intro,
                    47 => Phase::Summary,
                    _ => Phase::Ready,
                };
            }
            48..=50 => {
                app.game.mode = Mode::Duel;
                app.game.remaining = 10;
                app.game.phase = match id {
                    49 => Phase::Intro,
                    50 => Phase::Duel,
                    _ => Phase::Ready,
                };
                if id == 50 {
                    let action = $lib::duel::Duel {
                        column: 2,
                        row: 1,
                        bottom_wins: true,
                        winner: 25,
                        loser: 5,
                    };
                    app.game.grid[1][2] = game::VS;
                    app.game.duels = $lib::duel::Sequence::new(&[action], false, 0);
                    app.game.duels.tick(now(id), false);
                }
            }
            51..=53 => {
                app.game.mode = if id == 53 {
                    Mode::Showdown
                } else {
                    Mode::Collect
                };
                app.game.phase = if id == 52 { Phase::Intro } else { Phase::Ready };
                app.game.collected = 7;
                app.game.multiplier = 65535;
                app.game.remaining = 2;
            }
            _ => unreachable!(),
        }
        app
    }};
}
macro_rules! vs {
    ($lib:ident,$app:expr,$pixels:expr,$now:expr) => {{
        let app = $app;
        if app.game.duels.count != 0 {
            use $lib::{
                body_player::{self, Player, SliceReader},
                numeric_overlay::NumericPlayer,
                vs_renderer::{self, Renderer},
            };
            let body = include_bytes!("../assets/vs/body.bin");
            let metadata = include_bytes!("../assets/vs/metadata.bin");
            let glyphs = include_bytes!("../assets/vs/glyphs.bin");
            let mut dictionary = vec![0; body_player::DICTIONARY_BYTES];
            let player = Player::open(SliceReader(body), &mut dictionary).unwrap();
            let numeric =
                NumericPlayer::open(SliceReader(metadata), SliceReader(glyphs), player.clips())
                    .unwrap();
            let mut compressed = vec![0; body_player::MAX_COMPRESSED_BYTES];
            let mut decoded = vec![0; body_player::MAX_RLE_BYTES];
            let mut cache = vec![0; vs_renderer::GLYPH_CACHE_BYTES];
            let mut finals = vec![0; vs_renderer::FINAL_CACHE_BYTES];
            let mut composite = support::frame();
            let mut renderer = Renderer::new(
                player,
                numeric,
                &mut compressed,
                &mut decoded,
                &mut cache,
                &mut finals,
                &mut composite,
            )
            .unwrap();
            assert!(renderer.draw(&app.game, $now, $pixels));
        }
    }};
}
#[test]
fn frozen54_diagnostics_full_api_and_compact_are_pixel_identical() {
    const EXPECTED: &str = include_str!("fixtures/compact/surfaces.tsv");
    const FOCUS: &str = include_str!("fixtures/compact/focus-v0.2.8.tsv");
    const STARTUP: &str = include_str!("fixtures/compact/startup-v0.2.10.tsv");
    const HUD_ROW: &str = include_str!("fixtures/compact/hud-v0.2.16.tsv");
    let hud_row: Vec<Vec<_>> = HUD_ROW.lines().skip(1).map(|row|row.split('\t').collect()).collect();
    assert_eq!(hud_row.len(),15);
    let rows: Vec<_> = EXPECTED.lines().skip(1).collect();
    assert_eq!(rows.len(), 54);
    // Preserve the historical manifests. Separate overlays cover 17 focus,
    // two credit-layout and 15 approved same-row HUD diagnostics. These are
    // simulator regression fixtures, never alleged original-game screenshots.
    let focus: Vec<Vec<_>> = FOCUS
        .lines()
        .skip(1)
        .map(|row| row.split('\t').collect())
        .collect();
    assert_eq!(focus.len(), 17);
    let startup: Vec<Vec<_>> = STARTUP.lines().skip(1).map(|row| row.split('\t').collect()).collect();
    assert_eq!(startup.len(), 2);
    for (id, fields) in startup.iter().enumerate() {
        let old: Vec<_> = rows[id].split('\t').collect();
        assert_eq!(fields[..4], old[..4]);
        assert_eq!(fields[5], old[5]);
        assert_ne!(fields[4], old[4]);
    }
    for fields in &hud_row {
        let id=fields[0].parse::<usize>().unwrap();
        assert!((39..54).contains(&id));
        let old:Vec<_>=rows[id].split('\t').collect();
        assert_eq!(fields[..4],old[..4]);assert_eq!(fields[5],old[5]);
    }
    let mut ids = std::collections::BTreeSet::new();
    for fields in &focus {
        let id = fields[0].parse::<usize>().unwrap();
        assert!((13..=20).contains(&id) || (30..=38).contains(&id));
        assert!(ids.insert(id));
        let old: Vec<_> = rows[id].split('\t').collect();
        assert_eq!(fields[..4], old[..4]);
        assert_eq!(fields[5], old[5]);
        assert_ne!(fields[4], old[4]);
    }
    let ui18:Vec<Vec<_>>=include_str!("fixtures/compact/menu-results-v0.2.18.tsv").lines().skip(1).map(|r|r.split('\t').collect()).collect();
    assert_eq!(ui18.len(),9);
    let entry19: Vec<Vec<_>> = include_str!("fixtures/compact/result-entry-v0.2.19.tsv").lines().skip(1).map(|r| r.split('\t').collect()).collect();
    assert_eq!(entry19.len(), 1);
    assert_eq!(entry19[0][0], "47");
    let result21:Vec<Vec<_>>=include_str!("fixtures/compact/cabinet-free-result-v0.2.21.tsv").lines().skip(1).map(|r|r.split('\t').collect()).collect();
    assert_eq!(result21.len(),1);assert_eq!(result21[0][0],"47");
    let data = support::resident();
    for (id, name) in NAMES.iter().enumerate() {
        let old: Vec<_> = rows[id].split('\t').collect();
        let current_ui=ui18.iter().find(|row|row[0].parse::<usize>().unwrap()==id);
        let fields = result21.iter().find(|row|row[0].parse::<usize>().unwrap()==id).or_else(||entry19.iter().find(|row|row[0].parse::<usize>().unwrap()==id)).or(current_ui).or_else(||hud_row.iter().find(|row|row[0].parse::<usize>().unwrap()==id)).or_else(|| startup.iter().find(|row| row[0].parse::<usize>().unwrap() == id).or_else(|| focus
            .iter()
            .find(|row| row[0].parse::<usize>().unwrap() == id)))
            .unwrap_or(&old);
        assert_eq!(fields[0].parse::<usize>().unwrap(), id);
        assert_eq!(fields[1], *name);
        let app = fixture!(wanted_round, id);
        let at = now(id);
        assert_eq!(fields[2].parse::<u32>().unwrap(), at);
        let before = wanted_round::save::encode(&app);
        let mut full = support::frame();
        let mut compact = support::frame();
        Canvas {
            pixels: &mut full,
            data: &data,
            sprites: None,
        }
        .draw(&app, at);
        vs!(wanted_round, &app, &mut full, at);
        let status = Status::new();
        let mode = asset_view::scene_background(&app);
        Canvas {
            pixels: &mut compact,
            data: support::compact(mode, &status),
            sprites: None,
        }
        .draw(&app, at);
        vs!(wanted_round, &app, &mut compact, at);
        assert!(status.good(), "{name}: {:?}", status.error());
        assert_eq!(full, compact, "compact{name}");
        // User-approved utility text changes only. Verify their complete bands
        // against the requested text, then restore the historical band for its
        // frozen CRC. Every pixel outside these bands keeps the old contract;
        // the version can follow Cargo without refreezing eight menu images.
        if current_ui.is_none() && ((13..=20).contains(&id) || (21..=25).contains(&id)) {
            use wanted_round::{assets, render::{W, rgb}};
            let menu = (13..=20).contains(&id);
            let background = if menu { rgb(22, 15, 12) } else { rgb(13, 13, 13) };
            let regions: &[(usize, usize, usize, usize)] = if menu {
                &[(344, 117, 395, 132), (64, 373, 402, 383)]
            } else { &[(64, 260, 402, 333)] };
            let mut band = support::frame();
            band.fill(background);
            {
                let mut canvas = Canvas { pixels: &mut band, data: &data, sprites: None };
                if menu {
                    let version = concat!("v", env!("CARGO_PKG_VERSION"));
                    let x = 394 - Canvas::text_width(version, assets::HUD);
                    canvas.text(version, x, 118, assets::HUD, rgb(173, 181, 189));
                } else {
                    canvas.center("LARGE: LOUDER", 271, assets::UI, rgb(250, 250, 250));
                    canvas.center("SMALL: QUIETER", 298, assets::UI, rgb(250, 250, 250));
                }
            }
            for &(left, top, right, bottom) in regions {
                for y in top..bottom {
                    assert_eq!(&full[y * W + left..y * W + right], &band[y * W + left..y * W + right], "approved text region {name}");
                }
            }
            band.fill(background);
            if !menu {
                let mut canvas = Canvas { pixels: &mut band, data: &data, sprites: None };
                canvas.center("LEFT: QUIETER", 271, assets::UI, rgb(250, 250, 250));
                canvas.center("RIGHT: LOUDER", 298, assets::UI, rgb(250, 250, 250));
            }
            for &(left, top, right, bottom) in regions {
                for y in top..bottom {
                    full[y * W + left..y * W + right].copy_from_slice(&band[y * W + left..y * W + right]);
                }
            }
        }
        if current_ui.is_some() && (13..=20).contains(&id) {
            use wanted_round::{assets,render::{W,rgb}};
            for y in 117..132 {full[y*W+344..y*W+395].fill(rgb(22,15,12));}
            let mut c=Canvas{pixels:&mut full,data:&data,sprites:None};
            c.text("v0.2.18",394-Canvas::text_width("v0.2.18",assets::HUD),118,assets::HUD,rgb(173,181,189));
        }
        assert_eq!(
            support::crc(&full[..]),
            u32::from_str_radix(fields[4], 16).unwrap(),
            "frozen diagnostic snapshot{name}"
        );
        assert_eq!(
            wanted_round::save::encode(&app),
            before,
            "drawchangedmodel{name}"
        );
    }
}

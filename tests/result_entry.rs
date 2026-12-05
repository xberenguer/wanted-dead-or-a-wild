use wanted_round::{
    app::{AUTO_INFINITE, App, autoplay_result_ms},
    feature_result,
    game::{Mode, Phase},
    render::{Canvas, PIXELS},
};

#[test]
fn dialog_curve_and_durations_match_executed_original_source() {
    let mut count = 0;
    for line in include_str!("fixtures/feature_result/expected.tsv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let expected: f64 = fields[3].parse().unwrap();
        match fields[0] {
            "pre-dialog-duration" => {
                assert_eq!(expected, f64::from(feature_result::COUNT_START_MS))
            }
            "enter-duration" => assert_eq!(expected, f64::from(feature_result::TEXT_ENTER_MS)),
            "exit-duration" => assert_eq!(expected, 250.),
            "count-duration" => {
                let amount: u64 = fields[1].parse().unwrap();
                assert_eq!(
                    expected,
                    if amount == 0 {
                        0.
                    } else {
                        f64::from(feature_result::COUNT_DURATION_MS)
                    }
                );
            }
            "enter-alpha" => {
                let elapsed = fields[1].parse().unwrap();
                let sample = (fields[2].parse::<f64>().unwrap() * 65536.) as u16;
                assert!(
                    (feature_result::enter_opacity(elapsed, sample) - expected).abs()
                        <= f64::EPSILON
                );
            }
            kind => panic!("unrecognized original observation {kind}"),
        }
        count += 1;
    }
    assert_eq!(count, 113);
    assert_eq!(feature_result::enter_opacity(u32::MAX, u16::MAX), 1.);
}

#[test]
fn zero_and_positive_results_leave_at_their_own_presentation_deadline() {
    for mode in [Mode::Train, Mode::Duel, Mode::Showdown] {
        for amount in [0, 1, 100, 125_000_000] {
            let mut app = App::new(61);
            app.game.mode = mode;
            app.game.phase = Phase::Summary;
            app.game.round_win = amount;
            app.game.since = u32::MAX - 1000;
            app.start_autoplay(AUTO_INFINITE);
            let deadline = autoplay_result_ms(amount);
            assert_eq!(deadline, if amount == 0 { 1250 } else { 2750 });
            let balance = app.game.credits;
            app.tick(app.game.since.wrapping_add(deadline - 1));
            assert_eq!(app.game.phase, Phase::Summary);
            app.tick(app.game.since.wrapping_add(deadline));
            assert_eq!(
                (app.game.mode, app.game.phase, app.auto),
                (Mode::Base, Phase::Ready, AUTO_INFINITE)
            );
            assert_eq!(app.game.credits, balance);
        }
    }
}

#[test]
fn both_retained_canvases_are_fully_primed_after_the_fade_before_partial_updates() {
    let data = include_bytes!("../assets/wanted-assets.bin");
    let mut app = App::new(93);
    app.game.mode = Mode::Duel;
    app.game.phase = Phase::Summary;
    app.game.round_win = 5080;
    app.feature_rounds = 10;
    let ledger = wanted_round::save::encode(&app);
    let mut canvases: Vec<Box<[u16; PIXELS]>> = (0..2)
        .map(|_| vec![0; PIXELS].into_boxed_slice().try_into().unwrap())
        .collect();
    let mut previous = [None; 2];
    let mut full: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
    for (i, now) in (0..=2500).step_by(25).enumerate() {
        let index = i % 2;
        let update = feature_result::update_for(now, previous[index]);
        if now <= 275 {
            assert_eq!(update, feature_result::Update::Full);
        }
        if (300..=775).contains(&now) {
            assert_eq!(update, feature_result::Update::Entry);
        }
        if now >= 800 {
            assert_eq!(update, feature_result::Update::Numbers);
        }
        Canvas {
            pixels: &mut canvases[index],
            data,
            sprites: None,
        }
        .draw_feature_result_update(&app, now, update, || {});
        Canvas {
            pixels: &mut full,
            data,
            sprites: None,
        }
        .draw(&app, now);
        let mismatch = canvases[index].iter().zip(full.iter()).position(|(a,b)| a != b);
        assert_eq!(mismatch, None, "retained frame {i} at {now}ms");
        previous[index] = Some(now);
        assert_eq!(wanted_round::save::encode(&app), ledger);
    }
}

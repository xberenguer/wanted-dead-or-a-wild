use wanted_round::{
    app::{App, Screen},
    game::*,
};
fn blank() -> Grid {
    [[BLANK; 5]; 5]
}
#[test]
fn verified_paylines_have_expected_routes() {
    assert_eq!(LINES.len(), 15);
    assert_eq!(LINES[5], [0, 1, 2, 3, 4]);
    assert_eq!(LINES[14], [4, 3, 4, 3, 4]);
}
#[test]
fn paytable_uses_total_bet_not_line_bet() {
    let mut g = blank();
    g[0] = [1, 1, 1, BLANK, BLANK];
    assert_eq!(evaluate(&g, &[0; 5], 200, 1).total, 20);
    g[0] = [10; 5];
    assert_eq!(evaluate(&g, &[0; 5], 200, 1).total, 4000);
}
#[test]
fn winning_reel_multipliers_add_per_line() {
    let mut g = blank();
    g[0] = [1, WILD, WILD, 1, 1];
    let e = evaluate(&g, &[0, 5, 25, 0, 0], 200, 1);
    assert_eq!(e.total, 6000);
    assert_eq!(e.count, 1);
}
#[test]
fn multiplier_on_nonwinning_reel_does_not_apply() {
    let mut g = blank();
    g[0] = [1, 1, 1, BLANK, WILD];
    assert_eq!(evaluate(&g, &[0, 0, 0, 0, 100], 200, 1).total, 20);
}
#[test]
fn five_wild_reels_with_42x_meet_max_win_threshold() {
    let e = evaluate(&[[WILD; 5]; 5], &[2, 5, 5, 10, 20], 200, 1);
    assert_eq!(e.total, 2520000);
    assert!(e.total >= 200 * 12500);
}
#[test]
fn leading_wilds_choose_best_single_award() {
    let mut g = blank();
    g[0] = [WILD, WILD, 10, 10, 10];
    let e = evaluate(&g, &[0; 5], 200, 1);
    assert_eq!(e.total, 4000);
    assert_eq!(e.count, 1);
}
#[test]
fn scatters_and_vs_do_not_substitute() {
    let mut g = blank();
    g[0] = [1, VS, 1, 1, 1];
    assert_eq!(evaluate(&g, &[0; 5], 200, 1).total, 0);
    g[0] = [1, TRAIN, 1, 1, 1];
    assert_eq!(evaluate(&g, &[0; 5], 200, 1).total, 0);
}
#[test]
fn cannot_buy_during_spin_or_with_low_balance() {
    let mut g = Game::new(1);
    assert!(g.spin(0));
    assert!(!g.buy(Mode::Duel, 2));
    g.phase = Phase::Ready;
    g.credits = 1;
    assert!(!g.buy(Mode::Train, 2));
}
#[test]
fn bonus_prices_and_lengths_match_reference() {
    for (m, p) in [(Mode::Train, 80), (Mode::Duel, 200), (Mode::Collect, 400)] {
        let mut g = Game::new(42);
        let old = g.credits;
        assert!(g.buy(m, 0));
        assert_eq!(g.credits, old - g.bet() as u64 * p);
        assert_eq!(g.remaining, if m == Mode::Collect { 3 } else { 10 });
    }
}
#[test]
fn full_bonus_sequences_terminate_and_preserve_cap() {
    for mode in [Mode::Train, Mode::Duel, Mode::Collect] {
        for seed in 1..30 {
            let mut g = Game::new(seed);
            assert!(g.buy(mode, 0));
            let mut now = 0;
            let mut showdown = false;
            for _ in 0..1500 {
                now += 500;
                if g.phase == Phase::Intro {
                    g.activate(now);
                }
                g.tick(now);
                g.take_cue();
                showdown |= g.mode == Mode::Showdown;
                if g.phase == Phase::Summary {
                    break;
                }
            }
            assert_eq!(g.phase, Phase::Summary, "{mode:?} seed={seed}");
            assert!(g.round_win <= g.bet() as u64 * 12500);
            if mode == Mode::Collect {
                assert!(showdown)
            }
        }
    }
}
#[test]
fn train_sticky_wilds_never_disappear() {
    let mut g = Game::new(27);
    g.buy(Mode::Train, 0);
    let mut old = 0;
    for now in (0..60000).step_by(100) {
        if g.phase == Phase::Intro {
            g.activate(now);
        }
        g.tick(now);
        assert_eq!(g.sticky & old, old);
        old = g.sticky;
        if g.phase == Phase::Summary {
            break;
        }
    }
}
#[test]
fn natural_scatter_trigger_enters_the_matching_bonus() {
    let mut g = Game::new(2);
    g.grid = blank();
    for c in 0..3 {
        g.grid[0][c] = DEAD
    }
    g.phase = Phase::Spin;
    g.since = 0;
    g.tick(3000);
    assert_eq!(g.pending, Mode::Collect);
    g.tick(5000);
    assert_eq!(g.mode, Mode::Collect);
    assert_eq!(g.phase, Phase::Intro);
}
#[test]
fn vs_only_expands_when_potential_win_uses_it() {
    let mut g = Game::new(2);
    g.grid = blank();
    g.grid[4][4] = VS;
    g.phase = Phase::Spin;
    g.tick(3000);
    assert_eq!(g.phase, Phase::Award);
    g.phase = Phase::Spin;
    g.since = 0;
    g.grid[0] = [1, 1, VS, BLANK, BLANK];
    g.tick(3000);
    assert_eq!(g.phase, Phase::Duel);
    assert_eq!(g.vs_reels, 0b10100);
}
#[test]
fn autoplay_limited_to_selected_count() {
    let mut a = App::new(17);
    a.screen = Screen::Menu;
    a.selected = 5;
    a.auto_choice = 1; // Infinite is now the default; explicitly select10.
    a.right(false, 0);
    assert_eq!(a.auto, 10);
    for now in (0..2_000_000).step_by(250) {
        a.tick(now);
        if a.auto == 0 && !a.auto_finishing_round {
            break;
        }
    }
    assert_eq!(a.game.spins, 10);
    assert_eq!(a.game.phase, Phase::Ready);
    assert_eq!(a.game.mode, Mode::Base);
}
#[test]
fn resume_record_restores_bonus_without_recharging() {
    use wanted_round::save;
    let mut a = App::new(43);
    a.game.buy(Mode::Collect, 0);
    a.game.activate(0);
    a.game.spin(500);
    let state = save::encode(&a);
    let b = save::decode(&state, 9000).unwrap();
    assert_eq!(b.game.credits, a.game.credits);
    assert_eq!(b.game.grid, a.game.grid);
    assert_eq!(b.game.rng, a.game.rng);
    assert_eq!(b.game.mode, Mode::Collect);
    assert_eq!(b.game.phase, Phase::Spin);
    assert_eq!(b.game.since, 9000);
}
#[test]
fn torn_resume_record_is_rejected() {
    use wanted_round::save;
    let mut b = save::encode(&App::new(1));
    b[50] ^= 16;
    assert!(save::decode(&b, 0).is_none());
}
#[test]
fn original_cabinet_reel_geometry_preserves_aspect_and_fits_inside_panel() {
    use wanted_round::render::{
        REEL_HEIGHT, REEL_PITCH_X, REEL_PITCH_Y, REEL_WIDTH, REEL_X, REEL_Y, SYMBOL_SIDE,
    };
    assert_eq!(REEL_WIDTH, 5 * REEL_PITCH_X);
    assert_eq!(REEL_HEIGHT, 5 * REEL_PITCH_Y);
    // Source cells are176×160. Integer projection may round the axes
    // separately, but may not turn the original rectangular cells square.
    let projected_aspect = REEL_PITCH_X as f64 / REEL_PITCH_Y as f64;
    assert!((projected_aspect / (176.0 / 160.0) - 1.0).abs() < 0.01);
    assert!(REEL_PITCH_X <= SYMBOL_SIDE as i32);
    assert!(REEL_PITCH_Y <= SYMBOL_SIDE as i32);
    for x in [REEL_X, REEL_X + REEL_WIDTH - 1] {
        for y in [REEL_Y, REEL_Y + REEL_HEIGHT - 1] {
            assert!((x as f64 - 232.5).powi(2) + (y as f64 - 232.5).powi(2) < 233.0f64.powi(2));
        }
    }
}
#[test]
fn volume_defaults_to_ten_percent_and_can_be_lowered() {
    let mut a = App::new(1);
    assert_eq!(a.volume, 10);
    a.screen = Screen::Menu;
    a.selected = 11;
    a.large_button(false, 0);
    assert_eq!(a.screen, Screen::Volume);
    assert_eq!(a.volume, 10);
    a.small_button(false, 1);
    assert_eq!(a.volume, 9);
}

#[test]
fn landed_scatter_trigger_survives_vs_expansion() {
    let mut g = Game::new(21);
    g.grid = blank();
    g.grid[0] = [1, VS, 1, BLANK, BLANK];
    for c in [1, 3, 4] {
        g.grid[1][c] = DEAD;
    }
    g.phase = Phase::Spin;
    g.tick(3000);
    assert_eq!(g.phase, Phase::Duel);
    assert_eq!(g.pending, Mode::Collect);
    g.tick(7634);
    assert_eq!(g.phase, Phase::Award);
    assert_eq!(g.grid.iter().flatten().filter(|&&s| s == DEAD).count(), 3);
    g.tick(11000);
    assert_eq!(g.mode, Mode::Collect);
    assert_eq!(g.phase, Phase::Intro);
}

#[test]
fn reaching_round_cap_cancels_pending_bonus() {
    let mut g = Game::new(23);
    g.grid = blank();
    g.grid[0] = [10; 5];
    for c in 0..3 {
        g.grid[1][c] = DEAD;
    }
    g.round_win = g.bet() as u64 * 12500 - 1;
    g.phase = Phase::Spin;
    g.tick(3000);
    assert_eq!(g.last_win, 1);
    assert!(g.max_win);
    assert_eq!(g.pending, Mode::Base);
    g.tick(5000);
    assert_eq!(g.mode, Mode::Base);
    assert_eq!(g.phase, Phase::Ready);
}

#[test]
fn autoplay_single_win_limit_checks_whole_bonus_round() {
    let mut a = App::new(31);
    a.auto = 3;
    a.auto_start = a.game.credits;
    a.win_choice = 1; // 10x stake
    a.game.last_win = 0; // final bonus spin lost
    a.game.history_at = 1; // this autoplay session completed a round
    a.game.round_win = a.game.bet() as u64 * 20;
    a.tick(1000);
    assert_eq!(a.auto, 0);
    assert_eq!(a.game.spins, 0);
}

#[test]
fn duel_acceleration_does_not_claim_insufficient_balance() {
    let mut a = App::new(41);
    a.game.grid = blank();
    a.game.grid[0] = [1, VS, 1, BLANK, BLANK];
    a.game.phase = Phase::Spin;
    a.game.tick(3000);
    a.right(false, 3100);
    assert_eq!(a.message, "");
    assert_eq!(a.message_until, 0);
    assert_eq!(a.game.phase, Phase::Duel);
    assert_eq!(a.game.duels.rate, 500);
}

#[test]
fn changing_idle_bet_does_not_invalidate_previous_win_save() {
    use wanted_round::save;
    let mut a = App::new(1);
    a.game.bet_index = BETS.len() - 1;
    a.game.round_win = 1_000_000;
    a.game.last_win = 1_000_000;
    a.game.change_bet(1);
    assert_eq!(a.game.bet(), 20);
    let restored = save::decode(&save::encode(&a), 1000).unwrap();
    assert_eq!(restored.game.round_win, 1_000_000);
    assert_eq!(restored.game.bet(), 20);
}

#[test]
fn resumed_collection_and_unrevealed_spins_have_no_winning_lines() {
    use wanted_round::save;
    for (mode, phase) in [
        (Mode::Collect, Phase::Award),
        (Mode::Base, Phase::Spin),
        (Mode::Duel, Phase::Duel),
    ] {
        let mut a = App::new(3);
        a.game.grid = [[WILD; 5]; 5];
        a.game.mode = mode;
        a.game.phase = phase;
        if phase == Phase::Duel {
            a.game.grid[2][2] = VS;
            a.game.vs_reels = 4;
            a.game.mults[2] = 25;
            a.game.opponents[2] = 3;
            a.game.duels = wanted_round::duel::Sequence::new(
                &[wanted_round::duel::Duel {
                    column: 2,
                    row: 2,
                    bottom_wins: true,
                    winner: 25,
                    loser: 3,
                }],
                false,
                0,
            );
        }
        let restored = save::decode(&save::encode(&a), 1000).unwrap();
        assert_eq!(restored.game.result.count, 0);
        assert_eq!(restored.game.result.mask, 0);
    }
}

#[test]
fn turbo_after_a_long_pause_does_not_overflow_timing() {
    let mut g = Game::new(5);
    g.spin(0);
    g.turbo = true;
    g.tick(u32::MAX / 2);
    assert_ne!(g.phase, Phase::Spin);
}

#[test]
fn small_grey_button_opens_first_launcher_item_on_tap_or_hold_without_spinning() {
    for hold in [false, true] {
        let mut a = App::new(1);
        let before = a.game.credits;
        a.auto = 20;
        a.small_button(hold, 100);
        assert_eq!(a.screen, Screen::MainMenu);
        assert_eq!(a.selected, 0);
        assert_eq!(a.auto, 0);
        assert_eq!(a.game.credits, before);
        assert_eq!(a.game.phase, Phase::Ready);
        a.small_button(false, 200);
        assert_eq!(a.selected, 1);
        a.small_button(true, 1000);
        assert_eq!(a.screen, Screen::Game);
        assert_eq!(a.auto, 0);
    }
}

#[test]
fn large_left_button_tap_spins_and_hold_toggles_autoplay_without_extra_spin() {
    let mut a = App::new(1);
    let before = a.game.credits;
    a.large_button(true, 100);
    assert_eq!(a.auto, wanted_round::app::AUTO_INFINITE);
    assert_eq!(a.game.credits, before);
    assert_eq!(a.game.phase, Phase::Ready);
    assert!(!a.game.turbo);
    a.large_button(true, 200);
    assert_eq!(a.auto, 0);
    a.large_button(false, 300);
    assert_eq!(a.game.phase, Phase::Spin);
    assert_eq!(a.game.credits, before - a.game.bet() as u64);
    a.large_button(true, 1000);
    assert_eq!(a.auto, wanted_round::app::AUTO_INFINITE);
    assert_eq!(a.game.spins, 1);
}

#[test]
fn volume_screen_small_lowers_and_large_raises_with_hybrid_steps() {
    let mut a = App::new(1);
    a.volume = 2;
    a.small_button(true, 100);
    for _ in 0..3 { a.small_button(false,100); }
    a.large_button(false,100);
    a.large_button(false, 200);
    assert_eq!(a.screen, Screen::Volume);
    assert_eq!(a.volume, 2);
    a.small_button(false, 250);
    assert_eq!(a.volume, 1);
    a.small_button(false, 300);
    assert_eq!(a.volume, 0);
    a.small_button(false, 400);
    assert_eq!(a.volume, 0);
    a.large_button(false, 1200);
    assert_eq!(a.volume, 1);
    assert_eq!(a.auto, 0);
    a.volume = 100;
    a.large_button(false, 1300);
    assert_eq!(a.volume, 100);
    a.small_button(true, 2000);
    assert_eq!(a.screen, Screen::Menu);
    assert_eq!(a.selected, 11);
    assert_eq!(a.volume, 100);
    a.large_button(true, 2100);
    assert_eq!(a.screen, Screen::Volume);
    assert_eq!(a.volume, 100);
    a.large_button(true, 2200);
    assert_eq!(a.volume, 100);
    a.small_button(false, 2300);
    assert_eq!(a.volume, 90);
}

#[test]
fn new_autoplay_does_not_apply_win_limit_to_the_preceding_manual_round() {
    for from_hold in [false, true] {
        let mut a = App::new(16);
        a.game.history_at = 3;
        a.game.round_win = a.game.bet() as u64 * 30;
        a.game.last_win = a.game.round_win;
        a.win_choice = 1; // 10x single-win limit for the new session
        if from_hold {
            a.large_button(true, 0);
        } else {
            a.screen = Screen::Menu;
            a.selected = 5;
            a.auto_choice = 1; // Explicit finite10 session retains its win limit.
            a.large_button(false, 0);
        }
        let selected = a.auto;
        a.tick(1000);
        assert_eq!(a.game.phase, Phase::Spin);
        assert_eq!(a.auto, if from_hold { selected } else { selected - 1 });
        assert_eq!(a.game.spins, 1);
    }
}

#[test]
fn collection_multiplier_only_uses_the_distinct_reference_landing_cue() {
    for (symbol, expected) in [(MULT, Cue::Mult), (WILD, Cue::Collect)] {
        let mut g = Game::new(8);
        g.mode = Mode::Collect;
        g.remaining = 1;
        g.phase = Phase::Spin;
        g.grid = blank();
        g.grid[2][3] = symbol;
        g.tick(g.spin_duration_ms());
        assert_eq!(g.phase, Phase::Award);
        assert_eq!(g.remaining, 3);
        let mut cues = Vec::new();
        while let Some(c) = g.take_cue() {
            cues.push(c);
        }
        assert_eq!(cues.last(), Some(&expected));
        assert_eq!(g.last_win, 0);
    }
}

#[test]
fn all_reel_stops_and_the_winning_cue_survive_a_single_reveal_tick() {
    let mut g = Game::new(4);
    g.phase = Phase::Spin;
    g.stopped = 0;
    g.grid = [[10; 5]; 5];
    g.tick(g.spin_duration_ms());
    let mut cues = Vec::new();
    while let Some(c) = g.take_cue() {
        cues.push(c);
    }
    assert_eq!(
        cues,
        vec![
            Cue::Stop,
            Cue::Stop,
            Cue::Stop,
            Cue::Stop,
            Cue::Stop,
            Cue::Win
        ]
    );
    assert_eq!(g.cue_overflows, 0);
}
#[test]
fn mixed_collection_pickups_keep_both_distinct_sounds_after_the_reel_stops() {
    let mut g = Game::new(8);
    g.mode = Mode::Collect;
    g.phase = Phase::Spin;
    g.grid = blank();
    g.grid[0][0] = WILD;
    g.grid[1][1] = MULT;
    g.tick(g.spin_duration_ms());
    let mut cues = Vec::new();
    while let Some(c) = g.take_cue() {
        cues.push(c);
    }
    assert_eq!(&cues[cues.len() - 2..], &[Cue::Collect, Cue::Mult]);
    assert_eq!(g.cue_overflows, 0);
}
#[test]
fn undrained_audio_is_bounded_and_diagnosable_without_losing_new_win_events() {
    let mut g = Game::new(5);
    for _ in 0..20 {
        g.change_bet(1);
    }
    assert!(g.cue_overflows > 0);
    g.phase = Phase::Spin;
    g.stopped = 0;
    g.grid = [[10; 5]; 5];
    g.tick(g.spin_duration_ms());
    let mut cues = Vec::new();
    while let Some(c) = g.take_cue() {
        cues.push(c);
    }
    assert_eq!(cues.len(), 16);
    assert_eq!(cues.last(), Some(&Cue::Win));
    assert_eq!(cues.iter().filter(|&&c| c == Cue::Stop).count(), 5);
}

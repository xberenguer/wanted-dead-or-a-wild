//! Random-source plumbing and failure atomicity, not crypto/entropy certification.
//! Forced grids below isolate failure boundaries; they are not generated odds.
use wanted_round::{
    app::{App, Screen},
    game::{self, Game, Mode, Phase},
    outcome_random::{self, Replay, Words},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Unavailable,
    Exhausted,
}
struct Source {
    replay: Replay,
    used: usize,
    limit: usize,
    ready: bool,
}
impl Source {
    fn new(seed: u64, limit: usize) -> Self {
        Self {
            replay: Replay::new(seed),
            used: 0,
            limit,
            ready: true,
        }
    }
}
impl Words for Source {
    type Error = Fault;
    fn check_ready(&self) -> Result<(), Fault> {
        if self.ready {
            Ok(())
        } else {
            Err(Fault::Unavailable)
        }
    }
    fn next_word(&mut self) -> Result<u32, Fault> {
        if self.used == self.limit {
            return Err(Fault::Exhausted);
        }
        self.used += 1;
        Ok(self.replay.next_word().unwrap())
    }
}
fn check_failures(initial: &Game, action: impl Fn(&mut Game, &mut Source) -> Result<bool, Fault>) {
    let mut expected = initial.clone();
    let mut success = Source::new(0xa193_4429, usize::MAX);
    assert_eq!(action(&mut expected, &mut success), Ok(true));
    assert!(success.used > 0);
    let count = success.used;
    for limit in 0..count {
        let mut game = initial.clone();
        let mut source = Source::new(0xa193_4429, limit);
        assert_eq!(
            action(&mut game, &mut source),
            Err(Fault::Exhausted),
            "word{limit}/{count}"
        );
        assert_eq!(&game, initial, "partial game commit at word{limit}");
        assert_eq!(source.used, limit, "source consumption must never rewind");
    }
}
#[test]
fn paid_spin_is_atomic_at_every_failed_random_word() {
    let game = Game::new(2);
    check_failures(&game, |g, w| g.spin_with_words(100, w));
}
#[test]
fn free_spin_timer_cannot_consume_a_round_on_failed_randomness() {
    let mut game = Game::new(2);
    assert!(game.buy(Mode::Train, 0));
    assert!(game.activate(0));
    assert_eq!(game.remaining, 10);
    check_failures(&game, |g, w| g.tick_with_words(501, w));
}
#[test]
fn showdown_filling_and_shuffle_are_one_atomic_selection() {
    let mut game = Game::new(2);
    game.mode = Mode::Showdown;
    game.remaining = 3;
    game.collected = 17;
    check_failures(&game, |g, w| g.spin_with_words(100, w));
}
#[test]
fn vs_multiplier_reveal_rolls_back_stops_cues_and_every_partial_multiplier() {
    let mut game = Game::new(2);
    assert!(game.spin(0));
    game.grid = [[1; 5]; 5];
    for c in 0..5 {
        game.grid[c][c] = game::VS;
    }
    let now = game.spin_duration_ms();
    check_failures(&game, |g, w| g.tick_with_words(now, w));
}
#[test]
fn collection_multiplier_reveal_rolls_back_all_pickups_and_counter_changes() {
    let mut game = Game::new(2);
    assert!(game.buy(Mode::Collect, 0));
    assert!(game.activate(0));
    assert!(game.spin(0));
    game.grid = [[game::MULT; 5]; 5];
    game.collected = 7;
    let now = game.spin_duration_ms();
    check_failures(&game, |g, w| g.tick_with_words(now, w));
}
#[test]
fn readiness_failure_prevents_mutation_and_never_requests_a_word() {
    let mut game = Game::new(12);
    let before = game.clone();
    let mut source = Source::new(1, usize::MAX);
    source.ready = false;
    assert_eq!(
        game.spin_with_words(100, &mut source),
        Err(Fault::Unavailable)
    );
    assert_eq!(game, before);
    assert_eq!(source.used, 0);
}
#[test]
fn startup_has_no_partially_returned_game_and_uses_supplied_words() {
    let mut source = Source::new(414, usize::MAX);
    let game = Game::new_with_words(99, &mut source).unwrap();
    assert!(source.used > 0);
    let count = source.used;
    for limit in 0..count {
        assert!(matches!(
            Game::new_with_words(99, &mut Source::new(414, limit)),
            Err(Fault::Exhausted)
        ));
    }
    let other = Game::new_with_words(123456, &mut Source::new(414, usize::MAX)).unwrap();
    assert_eq!(
        game.grid, other.grid,
        "outcomes must not derive from legacy/cosmetic seed"
    );
    assert_ne!(game.visual_rng, other.visual_rng);
}
#[test]
fn bounded_draw_rejects_low_tail_and_does_not_substitute_on_source_error() {
    struct Tape {
        words: std::vec::IntoIter<u32>,
        used: usize,
    }
    impl Words for Tape {
        type Error = Fault;
        fn next_word(&mut self) -> Result<u32, Fault> {
            let v = self.words.next().ok_or(Fault::Exhausted)?;
            self.used += 1;
            Ok(v)
        }
    }
    let threshold = 10000u32.wrapping_neg() % 10000;
    let mut tape = Tape {
        words: vec![0, threshold - 1, threshold, u32::MAX].into_iter(),
        used: 0,
    };
    assert_eq!(outcome_random::below(&mut tape, 10000), Ok(threshold));
    assert_eq!(tape.used, 3);
    assert_eq!(
        outcome_random::below(&mut tape, 10000),
        Ok(u32::MAX % 10000)
    );
    assert_eq!(
        outcome_random::below(&mut tape, 10000),
        Err(Fault::Exhausted)
    );
    let mut tape = Tape {
        words: vec![0].into_iter(),
        used: 0,
    };
    assert_eq!(
        outcome_random::below(&mut tape, 10000),
        Err(Fault::Exhausted)
    );
    assert_eq!(tape.used, 1);
}
#[test]
fn physical_spin_and_autoplay_failure_preserve_the_entire_app() {
    for autoplay in [false, true] {
        let mut app = App::new(2);
        app.start_autoplay(if autoplay { 7 } else { u16::MAX });
        let before = format!("{app:?}");
        let mut success = app.clone();
        let mut words = Source::new(505, usize::MAX);
        if autoplay {
            assert_eq!(success.tick_with_words(150, &mut words), Ok(true));
        } else {
            assert_eq!(
                success.large_button_with_words(false, 150, &mut words),
                Ok(())
            );
        }
        let count = words.used;
        assert!(count > 0);
        for limit in 0..count {
            let mut source = Source::new(505, limit);
            let result = if autoplay {
                app.tick_with_words(150, &mut source).map(|_| ())
            } else {
                app.large_button_with_words(false, 150, &mut source)
            };
            assert_eq!(result, Err(Fault::Exhausted));
            assert_eq!(format!("{app:?}"), before, "autoplay{autoplay} word{limit}");
        }
    }
}
#[test]
fn fresh_injected_constructor_resets_game_but_preserves_quiet_preferences() {
    let mut saved = App::new(1);
    saved.volume = 1;
    saved.music = false;
    saved.game.turbo = true;
    saved.game.credits = 999;
    let mut words = Source::new(55, usize::MAX);
    let app = App::fresh_boot_with_words(5, Some(&saved), &mut words).unwrap();
    assert_eq!(app.screen, Screen::Startup);
    assert_eq!(app.game.credits, 0);
    assert_eq!(app.auto, 0);
    assert_eq!(app.volume, 1);
    assert!(!app.music);
    assert!(app.game.turbo);
    assert!(words.used > 0);
}
#[test]
fn failed_service_readiness_cannot_confirm_or_debit_a_bonus_purchase() {
    let mut app = App::new(2);
    app.screen = Screen::Confirm;
    app.confirm = Mode::Train;
    app.large_button(false, 0);
    assert!(app.buy_armed);
    let before = format!("{app:?}");
    let mut words = Source::new(1, usize::MAX);
    words.ready = false;
    assert_eq!(
        app.large_button_with_words(false, 100, &mut words),
        Err(Fault::Unavailable)
    );
    assert_eq!(format!("{app:?}"), before);
    assert_eq!(words.used, 0);
}
#[test]
fn injected_replay_matches_complete_legacy_rounds_in_every_mode() {
    for mode in [Mode::Base, Mode::Train, Mode::Duel, Mode::Collect] {
        let seed = 0x7623_0019;
        let mut words = Replay::new(seed);
        let mut injected = Game::new_with_words(seed, &mut words).unwrap();
        let mut legacy = Game::new(seed);
        injected.credits = 1_000_000_000;
        legacy.credits = injected.credits;
        let mut rounds = 0;
        let mut now = 0u32;
        let mut calls = 0;
        while !(legacy.history_at == 50
            && legacy.mode == Mode::Base
            && legacy.phase == Phase::Ready)
        {
            now += 100_000;
            calls += 1;
            assert!(calls < 100_000);
            match legacy.phase {
                Phase::Intro | Phase::Summary => assert_eq!(
                    legacy.activate(now),
                    injected.activate_with_words(now, &mut words).unwrap()
                ),
                Phase::Ready if legacy.mode == Mode::Base => {
                    if mode == Mode::Base {
                        assert!(legacy.spin(now));
                        assert_eq!(true, injected.spin_with_words(now, &mut words).unwrap());
                    } else {
                        assert!(legacy.buy(mode, now));
                        assert!(injected.buy(mode, now));
                    }
                    rounds += 1;
                }
                _ => assert_eq!(
                    legacy.tick(now),
                    injected.tick_with_words(now, &mut words).unwrap()
                ),
            }
            let mut normalized = injected.clone();
            normalized.rng = words.state();
            assert_eq!(legacy, normalized, "{mode:?} round{rounds} time{now}");
            // Real public cue drain avoids testing with a permanently full event queue.
            loop {
                let a = legacy.take_cue();
                let b = injected.take_cue();
                assert_eq!(a, b);
                if a.is_none() {
                    break;
                }
            }
        }
        assert_eq!(rounds, 50);
    }
}

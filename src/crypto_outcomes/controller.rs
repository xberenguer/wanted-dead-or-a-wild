//! Device-facing admission and fault UI, shared with host integration tests.
use super::{Action, ContextStorage, Entropy, EntropySlot, Fault, Service};
use crate::app::{App, Screen};

pub struct Controller<'a, E: Entropy> {
    service: Option<Service<'a, E>>,
    fault: Option<Fault>,
}

impl<'a, E: Entropy> Controller<'a, E> {
    /// External primitive/startup preflight failure: do not seed, draw, fund or
    /// admit play; retain the same accessible settings UI as source failures.
    pub fn failed_boot(error: Fault, cosmetic_seed: u64, preferences: Option<&App>) -> (Self, App) {
        let mut this = Self {
            service: None,
            fault: Some(error),
        };
        let mut app = App::unfunded_fault_ui(cosmetic_seed, preferences);
        this.latch(&mut app, error, 0);
        (this, app)
    }
    pub fn boot(
        context: &'a mut ContextStorage,
        entropy: &'a mut EntropySlot<E>,
        cosmetic_seed: u64,
        preferences: Option<&App>,
    ) -> (Self, App) {
        let (service, mut fault) = match Service::new(context, entropy) {
            Ok(service) => (Some(service), None),
            Err(error) => (None, Some(error)),
        };
        let mut this = Self { service, fault };
        let initialized = if let Some(service) = this.service.as_mut() {
            service.begin_action().and_then(|mut words| {
                App::fresh_boot_with_words(cosmetic_seed, preferences, &mut words)
            })
        } else {
            Err(fault.unwrap())
        };
        let mut app = match initialized {
            Ok(app) => app,
            Err(error) => {
                fault = Some(error);
                App::unfunded_fault_ui(cosmetic_seed, preferences)
            }
        };
        if let Some(error) = fault {
            this.latch(&mut app, error, 0);
        }
        (this, app)
    }

    pub fn fault(&self) -> Option<Fault> {
        self.fault
    }
    pub fn entropy_captures(&self) -> u64 {
        self.service.as_ref().map_or(0, Service::entropy_captures)
    }

    fn latch(&mut self, app: &mut App, error: Fault, now: u32) {
        if self.fault.is_none() || self.service.is_none() {
            app.screen = Screen::Menu;
            app.selected = 11;
        }
        self.fault.get_or_insert(error);
        app.stop_autoplay();
        app.buy_armed = false;
        app.message = "RNG ERROR - RESTART";
        app.message_until = now.wrapping_add(60_000);
    }

    /// Financial/state transactions are committed only by the injected App or
    /// Game APIs. This wrapper never clones, rewinds or substitutes the service.
    pub fn with_action<T>(
        &mut self,
        app: &mut App,
        now: u32,
        operation: impl FnOnce(&mut App, &mut Action<'_, 'a, E>) -> Result<T, Fault>,
    ) -> Result<T, Fault> {
        if let Some(error) = self.fault {
            return Err(error);
        }
        let result = self
            .service
            .as_mut()
            .unwrap()
            .begin_action()
            .and_then(|mut words| operation(app, &mut words));
        if let Err(error) = result {
            self.latch(app, error, now);
        }
        result
    }

    pub fn large_button(&mut self, app: &mut App, hold: bool, now: u32) {
        if self.fault.is_some() {
            if !app.fault_settings_input(hold, now) {
                app.message = "RNG ERROR - RESTART";
                app.message_until = now.wrapping_add(60_000);
            }
            app.stop_autoplay();
            return;
        }
        let _ = self.with_action(app, now, |app, words| {
            app.large_button_with_words(hold, now, words)
        });
    }

    pub fn tick(&mut self, app: &mut App, now: u32) -> bool {
        if self.fault.is_some() {
            let changed = app.auto != 0 || app.auto_finishing_round;
            app.stop_autoplay();
            app.message_until = now.wrapping_add(60_000);
            return changed;
        }
        self.with_action(app, now, |app, words| app.tick_with_words(now, words))
            .unwrap_or(true)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{
        crypto_outcomes::{ENTROPY_BYTES, EntropyError},
        game::{Mode, Phase},
    };

    struct TestEntropy {
        calls: u8,
        fail_at: u8,
    }
    impl Entropy for TestEntropy {
        fn fill(&mut self, bytes: &mut [u8; ENTROPY_BYTES]) -> Result<(), EntropyError> {
            self.calls += 1;
            if self.calls == self.fail_at {
                return Err(EntropyError::Unavailable);
            }
            for (i, byte) in bytes.iter_mut().enumerate() {
                *byte = (i as u8).wrapping_add(self.calls);
            }
            Ok(())
        }
    }
    #[test]
    fn primitive_preflight_failure_never_initializes_an_outcome_service() {
        let mut preferences = App::new(3);
        preferences.volume = 1;
        preferences.music = false;
        let (mut controller, mut app) =
            Controller::<TestEntropy>::failed_boot(Fault::Crypto(-1), 4, Some(&preferences));
        assert_eq!(controller.fault(), Some(Fault::Crypto(-1)));
        assert_eq!(controller.entropy_captures(), 0);
        assert_eq!(app.game.credits, 0);
        assert_eq!(app.game.spins, 0);
        assert_eq!(app.auto, 0);
        assert_eq!(app.volume, 1);
        assert!(!app.music);
        assert_eq!(app.screen, Screen::Menu);
        controller.large_button(&mut app, false, 10);
        assert_eq!(app.screen, Screen::Volume);
        controller.large_button(&mut app, false, 11);
        assert_eq!(app.volume, 2);
        app.small_button(false, 12);
        app.small_button(false, 13);
        assert_eq!(app.volume, 0);
    }
    #[test]
    fn seed_and_startup_draw_failures_boot_unfunded_and_preserve_quiet_preferences() {
        let mut prefs = App::new(1);
        prefs.volume = 1;
        prefs.sound = false;
        prefs.music = false;
        prefs.game.credits = 12345;
        for fail_at in [1, 2] {
            let mut context = ContextStorage::new();
            let mut source = EntropySlot::new(TestEntropy { calls: 0, fail_at });
            let (mut controller, mut app) =
                Controller::boot(&mut context, &mut source, 1, Some(&prefs));
            assert_eq!(
                controller.fault(),
                Some(Fault::Source(EntropyError::Unavailable))
            );
            assert_eq!(app.game.credits, 0);
            assert_eq!(app.game.spins, 0);
            assert_eq!(app.game.history_at, 0);
            assert_eq!(app.auto, 0);
            assert_eq!(app.volume, 1);
            assert!(!app.sound && !app.music);
            assert_eq!(app.screen, Screen::Menu);
            assert_eq!(app.selected, 11);
            controller.large_button(&mut app, false, 100);
            assert_eq!(app.screen, Screen::Volume);
            app.small_button(false, 101);
            assert_eq!(app.volume, 0);
            app.small_button(true, 102);
            assert_eq!(app.screen, Screen::Menu);
            // Public UI attempts must not admit any financial action.
            for selected in [2, 3, 4, 5, 15] {
                app.selected = selected;
                controller.large_button(&mut app, false, 103);
                assert_eq!(app.screen, Screen::Menu);
                assert_eq!(app.game.credits, 0);
                assert_eq!(app.auto, 0);
            }
        }
    }
    #[test]
    fn wager_failure_preserves_game_then_stops_auto_and_opens_reachable_volume() {
        let mut context = ContextStorage::new();
        let mut source = EntropySlot::new(TestEntropy {
            calls: 0,
            fail_at: 3,
        });
        let (mut controller, mut app) = Controller::boot(&mut context, &mut source, 7, None);
        assert_eq!(controller.fault(), None);
        app.game.credits = 1_000_000;
        app.screen = Screen::Game;
        app.start_autoplay(u16::MAX);
        let before = app.game.clone();
        assert!(controller.tick(&mut app, 1000));
        assert_eq!(app.game, before);
        assert_eq!(app.auto, 0);
        assert_eq!(app.screen, Screen::Menu);
        assert_eq!(app.selected, 11);
        controller.large_button(&mut app, false, 1001);
        assert_eq!(app.screen, Screen::Volume);
        assert!(!controller.tick(&mut app, 1002));
        assert_eq!(app.game, before);
        assert_eq!(controller.entropy_captures(), 2);
    }
    #[test]
    fn healthy_navigation_never_reseeds_or_consumes_the_replay_state() {
        let mut context = ContextStorage::new();
        let mut source = EntropySlot::new(TestEntropy {
            calls: 0,
            fail_at: 255,
        });
        let (mut controller, mut app) = Controller::boot(&mut context, &mut source, 7, None);
        assert_eq!(controller.entropy_captures(), 2);
        let replay = app.game.rng;
        // Splash hold adjusts startup volume; continue into Game before
        // opening the four-entry launcher and its Settings page.
        controller.large_button(&mut app, false, 9);
        assert_eq!(app.screen, Screen::Game);
        app.small_button(true, 10);
        for _ in 0..3 { app.small_button(false,10); }
        controller.large_button(&mut app,false,10);
        controller.large_button(&mut app, false, 11);
        assert_eq!(app.screen, Screen::Volume);
        for now in 12..100 {
            controller.large_button(&mut app, false, now);
            controller.tick(&mut app, now);
        }
        assert_eq!(controller.entropy_captures(), 2);
        assert_eq!(app.game.rng, replay);
    }
    #[test]
    fn a_real_feature_confirmation_and_first_spin_use_the_service() {
        let mut context = ContextStorage::new();
        let mut source = EntropySlot::new(TestEntropy {
            calls: 0,
            fail_at: 255,
        });
        let (mut controller, mut app) = Controller::boot(&mut context, &mut source, 7, None);
        app.screen = Screen::Confirm;
        app.confirm = Mode::Duel;
        app.game.credits = 1_000_000;
        let before = app.game.credits;
        controller.large_button(&mut app, false, 100);
        assert!(app.buy_armed);
        assert_eq!(app.game.credits, before);
        controller.large_button(&mut app, false, 101);
        assert_eq!(
            app.game.credits,
            before - app.game.bet() as u64 * Mode::Duel.price() as u64
        );
        assert_eq!(controller.entropy_captures(), 3); // Fresh entropy before debit, with no draw.
        assert_eq!(app.game.phase, Phase::Intro);
        controller.large_button(&mut app, false, 102);
        assert_eq!(app.game.phase, Phase::Ready);
        assert_eq!(controller.entropy_captures(), 3);
        controller.large_button(&mut app, false, 103);
        assert_eq!(app.game.phase, Phase::Spin);
        assert_eq!(controller.entropy_captures(), 4);
        assert_eq!(controller.fault(), None);
    }
    #[test]
    fn fresh_entropy_failure_at_feature_confirmation_cannot_debit_the_buy() {
        let mut context = ContextStorage::new();
        let mut source = EntropySlot::new(TestEntropy {
            calls: 0,
            fail_at: 3,
        });
        let (mut controller, mut app) = Controller::boot(&mut context, &mut source, 7, None);
        app.screen = Screen::Confirm;
        app.confirm = Mode::Collect;
        app.game.credits = 1_000_000;
        controller.large_button(&mut app, false, 100);
        assert!(app.buy_armed);
        let before = app.game.clone();
        controller.large_button(&mut app, false, 101);
        assert_eq!(app.game, before);
        assert_eq!(app.screen, Screen::Menu);
        assert!(!app.buy_armed);
        assert_eq!(
            controller.fault(),
            Some(Fault::Source(EntropyError::Unavailable))
        );
    }
}

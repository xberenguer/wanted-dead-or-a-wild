use crate::game::{Game, Mode, Phase};
/// Reserved outside the finite menu counts; it is never decremented.
pub const AUTO_INFINITE: u16 = u16::MAX;
pub const AUTO_CHOICES: [u16; 6] = [AUTO_INFINITE, 10, 25, 50, 100, 250];
/// Wanted passes null for Ui's autoplayRoundDelay override; Ui defaults to150ms.
pub const AUTO_ROUND_DELAY_MS: u32 = 150;
/// User policy: autoplay accepts continuation as soon as presentation finishes.
/// Do not add the original 25-second fallback wait for a click to this policy.
pub const AUTO_DIALOG_WAIT_MS: u32 = 0;

/// Original Wc uses countTo(total, total != 0 ? 2 : 0). Its .5s text entrance
/// runs concurrently, so a zero return must not add a fictitious two-second
/// number count. This is when continuation starts; Base readiness and its
/// independent restore fade are tracked separately.
pub const fn autoplay_result_dialog_ms(round_win: u64) -> u32 {
    let presentation = if round_win == 0 { 500 } else { 2_000 };
    250 + presentation + AUTO_DIALOG_WAIT_MS
}
/// Uc resolves at the black/Base swap, not after its separate fade-in ends.
pub const fn autoplay_result_ms(round_win: u64) -> u32 {
    autoplay_result_dialog_ms(round_win) + crate::feature_result::SCENE_FADE_MS
}

/// The offline engine folds the reference's presentation/scene gates into
/// Intro and Summary. Keep those durations, while omitting the 25-second idle
/// click timeout at the user's request. Reel, VS and award timings are unchanged.
pub const fn autoplay_presentation_ms(mode: Mode, phase: Phase) -> Option<u32> {
    match phase {
        Phase::Intro => Some(match mode {
            Mode::Train => 1_000 + AUTO_DIALOG_WAIT_MS + 250 + 1_500 + 2_500 + 1_000,
            Mode::Duel | Mode::Collect => 1_000 + AUTO_DIALOG_WAIT_MS + 250 + 250,
            Mode::Showdown => 2_400 + 400 + 500,
            Mode::Base => return None,
        }),
        // Until the black/Base swap; the restore tween continues independently.
        Phase::Summary => Some(autoplay_result_ms(1)),
        _ => None,
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Game,
    /// Original bonus-feature overview; one click continues with zero funds.
    Splash,
    Startup,
    Credits,
    Menu,
    Confirm,
    Info,
    History,
    Volume,
    /// Four-entry button launcher; legacy Menu is the settings submenu.
    MainMenu,
}
/// Physical-button focus for the reference feature-buy card's bet and buy controls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuyAction {
    DecreaseBet,
    IncreaseBet,
    Buy,
}
impl BuyAction {
    fn next(self) -> Self {
        match self {
            Self::DecreaseBet => Self::IncreaseBet,
            Self::IncreaseBet => Self::Buy,
            Self::Buy => Self::DecreaseBet,
        }
    }
}
pub const MAIN_MENU: [&str; 4] = [
    "THE GREAT TRAIN ROBBERY",
    "DUEL AT DAWN",
    "DEAD MAN'S HAND",
    "SETTINGS",
];
/// Legacy action indices retained for settings and saved preference compatibility.
pub const SETTINGS_ITEMS: [usize; 13] = [11, 9, 10, 1, 5, 6, 7, 8, 12, 13, 14, 15, 0];
pub const MENU: [&str; 16] = [
    "BACK TO MENU",
    "BET",
    "THE GREAT TRAIN ROBBERY",
    "DUEL AT DAWN",
    "DEAD MAN'S HAND",
    "AUTOPLAY",
    "LOSS LIMIT",
    "WIN LIMIT",
    "TURBO",
    "SOUND",
    "MUSIC",
    "VOLUME",
    "BRIGHTNESS",
    "PAYTABLE & RULES",
    "HISTORY",
    "INSERT CREDITS",
];
#[derive(Clone, Debug)]
pub struct App {
    pub game: Game,
    pub effect_timer: crate::sticky_presentation::SourceTimer,
    pub sticky_clocks: crate::sticky_presentation::StickyClocks,
    pub screen: Screen,
    /// Transient draft. Only a confirmed insertion changes Game.credits.
    pub credit_editor: crate::credits::Editor,
    credit_cancel_screen: Screen,
    pub selected: usize,
    /// Transient, display-only count of actual free-spin starts in this feature.
    pub feature_rounds: u32,
    /// Transient scene presentation; never stored in the preference/save ABI.
    pub result_transition: crate::feature_result::Transition,
    pub info_page: usize,
    pub confirm: Mode,
    pub buy_action: BuyAction,
    /// The source card opens a separate confirmation before accepting a buy.
    /// This transient state is intentionally never resumed from a save.
    pub buy_armed: bool,
    buy_quoted_stake: u32,
    buy_quoted_mode: Mode,
    pub auto: u16,
    /// Keep the final finite autoplay round's bonus presentations automatic.
    pub auto_finishing_round: bool,
    pub auto_choice: usize,
    pub loss_choice: usize,
    pub win_choice: usize,
    pub auto_start: u64,
    /// Completed-round boundary when the current autoplay session began.
    pub auto_start_history: usize,
    pub bet_change_since: Option<u32>,
    pub sound: bool,
    pub music: bool,
    pub volume: u8,
    startup_volume_high_next: bool,
    pub brightness: u8,
    pub exit: bool,
    pub message_until: u32,
    pub message: &'static str,
}
impl App {
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    #[cold]
    #[inline(never)]
    pub fn new(seed: u64) -> Self {
        Self::from_game(Game::new(seed))
    }
    pub fn new_with_words<W: crate::outcome_random::Words>(
        seed: u64,
        words: &mut W,
    ) -> Result<Self, W::Error> {
        Game::new_with_words(seed, words).map(Self::from_game)
    }
    fn from_game(game: Game) -> Self {
        Self {
            game,
            effect_timer: crate::sticky_presentation::SourceTimer::new(),
            sticky_clocks: crate::sticky_presentation::StickyClocks::new(),
            screen: Screen::Game,
            credit_editor: crate::credits::Editor::new(),
            credit_cancel_screen: Screen::Game,
            selected: 0,
            feature_rounds: 0,
            result_transition: crate::feature_result::Transition::Idle,
            info_page: 0,
            confirm: Mode::Train,
            buy_action: BuyAction::Buy,
            buy_armed: false,
            buy_quoted_stake: 0,
            buy_quoted_mode: Mode::Train,
            auto: 0,
            auto_finishing_round: false,
            auto_choice: 0,
            loss_choice: 0,
            win_choice: 0,
            auto_start: 0,
            auto_start_history: 0,
            bet_change_since: None,
            sound: true,
            music: true,
            volume: 10,
            startup_volume_high_next: true,
            brightness: 150,
            exit: false,
            message_until: 0,
            message: "",
        }
    }
    /// Device boot policy requested by the user: new unfunded gameplay every
    /// boot, retaining settings only. App::new remains the fixture constructor.
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    #[cold]
    #[inline(never)]
    pub fn fresh_boot(seed: u64, saved_preferences: Option<&App>) -> Self {
        Self::new(seed).fresh_preferences(saved_preferences)
    }
    pub fn fresh_boot_with_words<W: crate::outcome_random::Words>(
        seed: u64,
        saved_preferences: Option<&App>,
        words: &mut W,
    ) -> Result<Self, W::Error> {
        Self::new_with_words(seed, words).map(|app| app.fresh_preferences(saved_preferences))
    }
    #[cfg(feature = "crypto-outcomes")]
    pub(crate) fn unfunded_fault_ui(seed: u64, saved: Option<&App>) -> Self {
        Self::from_game(Game::initial_state(seed)).fresh_preferences(saved)
    }
    /// On an RNG fault, volume/mute/display/rules/history remain accessible.
    /// No funding, autoplay, wager, feature purchase or outcome transition is
    /// admitted. Even a future accidental draw in these branches must fail.
    #[cfg(feature = "crypto-outcomes")]
    pub(crate) fn fault_settings_input(&mut self, hold: bool, now: u32) -> bool {
        if !matches!(self.screen, Screen::Volume | Screen::Info | Screen::History)
            && !(self.screen == Screen::Menu
                && (self.selected == 0 || (8..=14).contains(&self.selected)))
            && !(self.screen == Screen::MainMenu && self.selected == 3)
        {
            return false;
        }
        struct NoOutcomes;
        impl crate::outcome_random::Words for NoOutcomes {
            type Error = ();
            fn prepare(&mut self) -> Result<(), ()> {
                Err(())
            }
            fn next_word(&mut self) -> Result<u32, ()> {
                Err(())
            }
        }
        self.large_button_with_words(hold, now, &mut NoOutcomes)
            .is_ok()
    }
    fn fresh_preferences(mut self, saved_preferences: Option<&App>) -> Self {
        let app = &mut self;
        app.game.credits = 0;
        app.screen = Screen::Splash;
        if let Some(saved) = saved_preferences {
            app.sound = saved.sound;
            app.music = saved.music;
            app.volume = saved.volume.min(100);
            app.brightness = saved.brightness.clamp(40, 240);
            if saved.game.bet_index < crate::game::BETS.len() {
                app.game.bet_index = saved.game.bet_index;
            }
            app.game.turbo = saved.game.turbo;
            app.auto_choice = saved.auto_choice.min(AUTO_CHOICES.len() - 1);
            app.loss_choice = saved.loss_choice.min(4);
            app.win_choice = saved.win_choice.min(4);
        }
        self
    }
    fn replay<T>(
        &mut self,
        action: impl FnOnce(
            &mut Self,
            &mut crate::outcome_random::Replay,
        ) -> Result<T, core::convert::Infallible>,
    ) -> T {
        let mut words = crate::outcome_random::Replay::new(self.game.rng);
        let before = (self.game.mode, self.game.phase);
        let result = action(self, &mut words);
        self.note_feature_round(before);
        self.game.rng = words.state();
        crate::outcome_random::infallible(result)
    }
    fn transaction<W: crate::outcome_random::Words, T>(
        &mut self,
        words: &mut W,
        action: impl FnOnce(&mut Self, &mut W) -> Result<T, W::Error>,
    ) -> Result<T, W::Error> {
        words.check_ready()?;
        let mut draft = self.clone();
        let before = (draft.game.mode, draft.game.phase);
        let result = action(&mut draft, words)?;
        draft.note_feature_round(before);
        *self = draft;
        Ok(result)
    }
    fn note_feature_round(&mut self, before: (Mode, Phase)) {
        if before.0 == Mode::Base && self.game.mode != Mode::Base {
            self.result_transition = crate::feature_result::Transition::Idle;
        }
        if self.game.mode == Mode::Base || before.0 == Mode::Base {
            self.feature_rounds = 0;
        }
        if self.game.mode != Mode::Base
            && before.1 == Phase::Ready
            && self.game.phase == Phase::Spin
        {
            self.feature_rounds = self.feature_rounds.saturating_add(1);
        }
    }
    pub fn funding_ready(&self) -> bool {
        self.game.mode == Mode::Base
            && self.game.phase == Phase::Ready
            && self.game.pending == Mode::Base
            && self.game.remaining == 0
    }
    pub fn open_credits(&mut self, now: u32) -> bool {
        if !self.funding_ready() {
            self.message = "FINISH CURRENT PLAY";
            self.message_until = now.wrapping_add(1800);
            return false;
        }
        if self.screen == Screen::Credits {
            return false;
        }
        self.stop_autoplay();
        self.credit_cancel_screen = self.screen;
        self.credit_editor = crate::credits::Editor::new();
        self.screen = Screen::Credits;
        true
    }
    fn credit_input(&mut self, input: crate::credits::Input) {
        let allowed = self.funding_ready();
        let balance = &mut self.game.credits;
        let reply = self.credit_editor.input(input, |amount| {
            if !allowed {
                return false;
            }
            let Some(next) = crate::credits::added_balance(*balance, amount) else {
                return false;
            };
            *balance = next;
            true
        });
        match reply.effect {
            crate::credits::Effect::Inserted { .. } => {
                self.stop_autoplay();
                self.screen = Screen::Game;
                self.message = "";
                self.message_until = 0;
            }
            crate::credits::Effect::Cancelled => {
                self.stop_autoplay();
                self.screen = if self.credit_cancel_screen == Screen::Startup {
                    Screen::Game
                } else {
                    self.credit_cancel_screen
                };
                self.credit_editor = crate::credits::Editor::new();
            }
            crate::credits::Effect::None => {}
        }
        // The dispatching match consumes this input even when insertion moves
        // back to Game. It cannot also call Game::activate/place a wager.
    }
    /// Every new opening from play/startup starts on the first visible entry.
    pub fn open_main_menu(&mut self) {
        self.stop_autoplay();
        self.screen = Screen::MainMenu;
        self.selected = 0;
    }
    fn open_buy(&mut self, mode: Mode) {
        if self.game.mode == Mode::Base && self.game.phase == Phase::Ready {
            self.confirm = mode;
            self.stop_autoplay();
            self.buy_action = BuyAction::Buy;
            self.buy_armed = false;
            self.screen = Screen::Confirm;
        }
    }
    pub fn stop_autoplay(&mut self) {
        self.auto = 0;
        self.auto_finishing_round = false;
    }
    fn adjust_volume(&mut self, louder: bool) {
        let current = self.volume.min(100);
        // Phoenix's next/previous-grid rule, with the user's requested 10%
        // upper grid replacing Phoenix's 5%. Keep 1% steps through 10%.
        self.volume = if louder {
            if current < 10 {
                current + 1
            } else {
                ((current / 10 + 1) * 10).min(100)
            }
        } else if current <= 10 {
            current.saturating_sub(1)
        } else {
            ((current - 1) / 10) * 10
        };
    }
    fn continue_from_splash(&mut self) {
        self.screen = Screen::Game;
        self.message = "";
        self.message_until = 0;
    }
    pub fn buy_price(&self) -> u64 {
        self.game.bet() as u64 * self.confirm.price() as u64
    }
    pub fn buy_ready(&self) -> bool {
        self.game.mode == Mode::Base && self.game.phase == Phase::Ready && self.confirm.price() != 0
    }
    pub fn buy_affordable(&self) -> bool {
        self.buy_ready() && self.game.credits >= self.buy_price()
    }
    fn buy_message(&mut self, now: u32) {
        self.message = if self.buy_ready() {
            "LOW BALANCE"
        } else {
            "BONUS UNAVAILABLE"
        };
        self.message_until = now.wrapping_add(1800);
    }
    /// One engine update, independently of how many framebuffer passes follow.
    /// Menu visibility is not an implicit pause in the original scene clock.
    pub fn advance_effects(
        &mut self,
        wall_seconds: f64,
    ) -> Result<crate::sticky_presentation::Update, crate::sticky_presentation::Error> {
        if !wall_seconds.is_finite() || wall_seconds < 0. {
            return Err(crate::sticky_presentation::Error::Delta);
        }
        let changes = self.sticky_clocks.sync(self.game.sticky, self.game.mode)?;
        let delta = self.effect_timer.elapsed(wall_seconds)?;
        if changes.added != 0 {
            // Original immediate stickWild Action precedes the separate
            // 100ms tile-animation queue. One batch cue preserves its100ms
            // sound rate limit without filling the game event queue.
            self.game.emit_cue(crate::game::Cue::StickyWild);
        }
        self.sticky_clocks.advance_once(delta)
    }
    pub fn start_autoplay(&mut self, rounds: u16) {
        self.auto = rounds;
        self.auto_finishing_round = false;
        self.auto_start = self.game.credits;
        self.auto_start_history = self.game.history_at;
        if rounds == AUTO_INFINITE {
            // A forever request must not inherit an old default or a previous
            // finite session's limits, including after loading an older save.
            self.loss_choice = 0;
            self.win_choice = 0;
        }
    }
    /// Physical small grey/right button: menu and navigation.
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    #[inline(never)]
    pub fn small_button(&mut self, hold: bool, now: u32) {
        match self.screen {
            Screen::Splash => {
                if hold {
                    self.volume = if self.startup_volume_high_next { 100 } else { 10 };
                    self.startup_volume_high_next = !self.startup_volume_high_next;
                    self.message = if self.volume == 100 {
                        "VOLUME 100%"
                    } else {
                        "VOLUME 10%"
                    };
                    self.message_until = now.wrapping_add(1200);
                    if self.sound {
                        self.game.emit_cue(crate::game::Cue::Button);
                    }
                } else {
                    self.continue_from_splash();
                }
            }
            Screen::Startup => {
                if hold {
                    self.stop_autoplay();
                    self.open_main_menu();
                } else if self.open_credits(now) {
                    self.credit_input(crate::credits::Input::Next);
                }
            }
            Screen::Credits => self.credit_input(if hold {
                crate::credits::Input::HoldNext
            } else {
                crate::credits::Input::Next
            }),
            Screen::Game => {
                self.open_main_menu();
            }
            Screen::MainMenu => {
                if hold {
                    self.screen = Screen::Game;
                } else {
                    self.selected = (self.selected % MAIN_MENU.len() + 1) % MAIN_MENU.len();
                }
            }
            Screen::Menu => {
                if hold {
                    self.screen = Screen::MainMenu;
                    self.selected = 3;
                } else {
                    let at = SETTINGS_ITEMS
                        .iter()
                        .position(|&i| i == self.selected)
                        .unwrap_or(0);
                    self.selected = SETTINGS_ITEMS[(at + 1) % SETTINGS_ITEMS.len()];
                }
            }
            Screen::Confirm => {
                if hold {
                    self.buy_armed = false;
                    self.screen = Screen::MainMenu;
                    self.selected = match self.confirm {
                        Mode::Train => 0,
                        Mode::Duel => 1,
                        _ => 2,
                    };
                } else if self.buy_armed {
                    self.buy_armed = false;
                } else {
                    self.buy_action = self.buy_action.next();
                }
            }
            Screen::Info => {
                if hold {
                    self.screen = Screen::Menu
                } else {
                    self.info_page = (self.info_page + 1) % 5
                }
            }
            Screen::History => self.screen = Screen::Menu,
            Screen::Volume => {
                if hold {
                    self.screen = Screen::Menu;
                    self.selected = 11;
                } else {
                    self.adjust_volume(false);
                }
            }
        }
        let _ = now;
    }
    /// Physical large/left button: spin, select, and hold for autoplay.
    pub fn large_button(&mut self, hold: bool, now: u32) {
        self.replay(|app, words| app.large_button_words_inner(hold, now, words))
    }
    pub fn large_button_with_words<W: crate::outcome_random::Words>(
        &mut self,
        hold: bool,
        now: u32,
        words: &mut W,
    ) -> Result<(), W::Error> {
        self.transaction(words, |app, words| {
            app.large_button_words_inner(hold, now, words)
        })
    }
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    #[inline(never)]
    fn large_button_words_inner<W: crate::outcome_random::Words>(
        &mut self,
        hold: bool,
        now: u32,
        words: &mut W,
    ) -> Result<(), W::Error> {
        match self.screen {
            Screen::Splash => {
                // Consume this input once. Neither a spin, credit edit nor
                // autoplay may inherit the continue press (including a hold).
                self.continue_from_splash();
            }
            Screen::Startup => {
                if self.open_credits(now) {
                    self.credit_input(if hold {
                        crate::credits::Input::HoldSelect
                    } else {
                        crate::credits::Input::Select
                    });
                }
            }
            Screen::Credits => self.credit_input(if hold {
                crate::credits::Input::HoldSelect
            } else {
                crate::credits::Input::Select
            }),
            Screen::Game => {
                if hold {
                    if self.auto > 0 || self.auto_finishing_round {
                        self.stop_autoplay();
                    } else {
                        self.start_autoplay(AUTO_INFINITE);
                    }
                } else {
                    self.stop_autoplay();
                    if self.game.phase == Phase::Summary {
                        // Consume result continuation once. A second press may
                        // not turn the pending scene swap into a paid wager.
                        if self.result_transition == crate::feature_result::Transition::Idle
                            && now.wrapping_sub(self.game.since) >= crate::feature_result::COUNT_START_MS
                        {
                            self.result_transition = crate::feature_result::Transition::Exiting { since: now };
                        }
                    } else if self.game.mode == Mode::Base
                        && self.game.phase == Phase::Ready
                        && self.game.credits < self.game.bet() as u64
                    {
                        self.open_credits(now);
                    } else {
                        self.game.activate_words_inner(now, words)?;
                    }
                }
            }
            Screen::MainMenu => match self.selected {
                0..=2 => self.open_buy([Mode::Train, Mode::Duel, Mode::Collect][self.selected]),
                3 => {
                    self.screen = Screen::Menu;
                    self.selected = SETTINGS_ITEMS[0];
                }
                _ => self.open_main_menu(),
            },
            Screen::Menu => match self.selected {
                0 => {
                    self.screen = Screen::MainMenu;
                    self.selected = 3;
                }
                1 => {
                    let before = self.game.bet_index;
                    self.game.change_bet(if hold { -1 } else { 1 });
                    if before != self.game.bet_index {
                        self.bet_change_since = Some(now);
                    }
                }
                2..=4 => {
                    self.open_buy([Mode::Train, Mode::Duel, Mode::Collect][self.selected - 2]);
                }
                5 => {
                    if hold {
                        self.auto_choice = (self.auto_choice + 1) % AUTO_CHOICES.len();
                    } else {
                        self.start_autoplay(AUTO_CHOICES[self.auto_choice]);
                        self.screen = Screen::Game;
                    }
                }
                6 => self.loss_choice = (self.loss_choice + 1) % 5,
                7 => self.win_choice = (self.win_choice + 1) % 5,
                8 => self.game.turbo = !self.game.turbo,
                9 => self.sound = !self.sound,
                10 => self.music = !self.music,
                11 => self.screen = Screen::Volume,
                12 => {
                    self.brightness = if self.brightness >= 220 {
                        60
                    } else {
                        self.brightness + 40
                    }
                }
                13 => {
                    self.screen = Screen::Info;
                    self.info_page = 0
                }
                14 => self.screen = Screen::History,
                15 => {
                    self.open_credits(now);
                }
                _ => {}
            },
            Screen::Confirm => {
                // Holds are not purchase gestures. Release is consumed by the
                // board button state machine, so it cannot buy on the way back.
                if hold {
                    return Ok(());
                }
                if self.buy_armed {
                    self.buy_armed = false;
                    // Revalidate the live stake, credits, and round gate here;
                    // the engine owns the single debit and12500x round cap.
                    if self.buy_quoted_stake != self.game.bet()
                        || self.buy_quoted_mode != self.confirm
                    {
                        self.message = "BET CHANGED";
                        self.message_until = now.wrapping_add(1800);
                    } else if self.game.buy_words_inner(self.confirm, now, words)? {
                        self.screen = Screen::Game;
                    } else {
                        self.buy_message(now);
                    }
                } else {
                    match self.buy_action {
                        BuyAction::Buy => {
                            if self.buy_affordable() {
                                self.buy_armed = true;
                                self.buy_quoted_stake = self.game.bet();
                                self.buy_quoted_mode = self.confirm;
                            } else {
                                self.buy_message(now);
                            }
                        }
                        BuyAction::DecreaseBet | BuyAction::IncreaseBet => {
                            let before = self.game.bet_index;
                            // The original +/- controls stop at min/maxBetReached.
                            // The main menu's legacy wrapping ladder is separate.
                            if self.buy_ready()
                                && ((self.buy_action == BuyAction::DecreaseBet && before > 0)
                                    || (self.buy_action == BuyAction::IncreaseBet
                                        && before + 1 < crate::game::BETS.len()))
                            {
                                self.game.change_bet(
                                    if self.buy_action == BuyAction::DecreaseBet {
                                        -1
                                    } else {
                                        1
                                    },
                                );
                                self.bet_change_since = Some(now);
                            }
                        }
                    }
                }
            }
            Screen::Info | Screen::History => self.screen = Screen::Game,
            Screen::Volume => self.adjust_volume(true),
        }
        Ok(())
    }
    /// Legacy protocol alias for menu/navigation.
    pub fn left(&mut self, hold: bool, now: u32) {
        self.small_button(hold, now);
    }
    /// Legacy protocol alias for selection/spin.
    pub fn right(&mut self, hold: bool, now: u32) {
        self.large_button(hold, now);
    }
    pub fn tick(&mut self, now: u32) -> bool {
        self.replay(|app, words| app.tick_words_inner(now, words))
    }
    pub fn tick_with_words<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        self.transaction(words, |app, words| app.tick_words_inner(now, words))
    }
    fn tick_words_inner<W: crate::outcome_random::Words>(
        &mut self,
        now: u32,
        words: &mut W,
    ) -> Result<bool, W::Error> {
        if self.screen != Screen::Game {
            return Ok(false);
        }
        use crate::feature_result::{Transition, SCENE_FADE_MS};
        let mut changed = self.game.tick_words_inner(now, words)?;
        if let Transition::Restoring { since } = self.result_transition {
            if now.wrapping_sub(since) >= SCENE_FADE_MS {
                self.result_transition = Transition::Idle;
                changed = true;
            }
        }
        if self.game.phase == Phase::Summary {
            if self.result_transition == Transition::Idle
                && (self.auto > 0 || self.auto_finishing_round)
                && now.wrapping_sub(self.game.since) >= autoplay_result_dialog_ms(self.game.round_win)
            {
                self.result_transition = Transition::Exiting {
                    since: self.game.since.wrapping_add(autoplay_result_dialog_ms(self.game.round_win)),
                };
                changed = true;
            }
            if let Transition::Exiting { since } = self.result_transition {
                if now.wrapping_sub(since) >= SCENE_FADE_MS {
                    let swap = since.wrapping_add(SCENE_FADE_MS);
                    let activated = self.game.activate_words_inner(swap, words)?;
                    self.result_transition = Transition::Restoring { since: swap };
                    return Ok(activated || changed);
                }
                return Ok(changed);
            }
        }
        if self.auto > 0 || self.auto_finishing_round {
            let wait = if self.game.phase == Phase::Summary { None }
                else { autoplay_presentation_ms(self.game.mode, self.game.phase) };
            if let Some(wait) = wait {
                if now.wrapping_sub(self.game.since) >= wait {
                    return Ok(self.game.activate_words_inner(now, words)? || changed);
                }
            }
        }
        if self.game.phase == Phase::Ready && self.game.mode == Mode::Base {
            if self.auto == 0 {
                self.auto_finishing_round = false;
                return Ok(changed);
            }
            if now.wrapping_sub(self.game.since) < AUTO_ROUND_DELAY_MS
                || self
                    .bet_change_since
                    .is_some_and(|at| now.wrapping_sub(at) < 500)
            {
                return Ok(changed);
            }
            let loss = [0, 50, 100, 250, 500][self.loss_choice] as u64 * self.game.bet() as u64;
            let win = [0, 10, 50, 100, 500][self.win_choice] as u64 * self.game.bet() as u64;
            if self.auto != AUTO_INFINITE
                && ((loss > 0 && self.auto_start.saturating_sub(self.game.credits) >= loss)
                    || (win > 0
                        && self.game.history_at != self.auto_start_history
                        && self.game.round_win >= win))
            {
                self.stop_autoplay();
            } else if !self.game.spin_words_inner(now, words)? {
                self.stop_autoplay();
                self.message = "LOW BALANCE";
                self.message_until = now.wrapping_add(1800);
            } else {
                self.auto_finishing_round = self.auto == 1;
                if self.auto != AUTO_INFINITE {
                    self.auto -= 1;
                }
            }
            return Ok(true);
        }
        Ok(changed)
    }
}

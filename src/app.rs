use crate::game::{Game, Mode, Phase};
/// Reserved outside the finite menu counts; it is never decremented.
pub const AUTO_INFINITE: u16 = u16::MAX;
pub const AUTO_CHOICES: [u16; 6] = [AUTO_INFINITE, 10, 25, 50, 100, 250];
/// Wanted passes null for Ui's autoplayRoundDelay override; Ui defaults to150ms.
pub const AUTO_ROUND_DELAY_MS: u32 = 150;
/// The client races feature-dialog clicks against after(25), in seconds.
pub const AUTO_DIALOG_WAIT_MS: u32 = 25_000;

/// The offline engine folds the reference's dialog/scene gates into Intro and
/// Summary. These waits preserve their full presentation time; they do not
/// accelerate the existing reel, VS, or award phases. See autoplay-policy.json.
pub const fn autoplay_presentation_ms(mode: Mode, phase: Phase) -> Option<u32> {
    match phase {
        Phase::Intro => Some(match mode {
            Mode::Train => 1_000 + AUTO_DIALOG_WAIT_MS + 250 + 1_500 + 2_500 + 1_000,
            Mode::Duel | Mode::Collect => 1_000 + AUTO_DIALOG_WAIT_MS + 250 + 250,
            Mode::Showdown => 2_400 + 400 + 500,
            Mode::Base => return None,
        }),
        // Exit fade, result dialog, and the complete black/swap/restore fades.
        Phase::Summary => Some(250 + AUTO_DIALOG_WAIT_MS + 500 + 500),
        _ => None,
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Game,
    Menu,
    Confirm,
    Info,
    History,
    Volume,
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
pub const MENU: [&str; 15] = [
    "RETURN TO GAME",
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
];
pub struct App {
    pub game: Game,
    pub effect_timer: crate::sticky_presentation::SourceTimer,
    pub sticky_clocks: crate::sticky_presentation::StickyClocks,
    pub screen: Screen,
    pub selected: usize,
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
    pub brightness: u8,
    pub exit: bool,
    pub message_until: u32,
    pub message: &'static str,
}
impl App {
    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed),
            effect_timer: crate::sticky_presentation::SourceTimer::new(),
            sticky_clocks: crate::sticky_presentation::StickyClocks::new(),
            screen: Screen::Game,
            selected: 0,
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
            brightness: 150,
            exit: false,
            message_until: 0,
            message: "",
        }
    }
    pub fn stop_autoplay(&mut self) {
        self.auto = 0;
        self.auto_finishing_round = false;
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
    pub fn small_button(&mut self, hold: bool, now: u32) {
        match self.screen {
            Screen::Game => {
                self.stop_autoplay();
                self.screen = Screen::Menu;
                // Sound is reachable immediately, including below 10% and mute.
                self.selected = 11;
            }
            Screen::Menu => {
                if hold {
                    self.screen = Screen::Game
                } else {
                    self.selected = (self.selected + 1) % MENU.len()
                }
            }
            Screen::Confirm => {
                if hold {
                    self.buy_armed = false;
                    self.screen = Screen::Menu;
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
                    self.volume = self.volume.saturating_add(1).min(100);
                }
            }
        }
        let _ = now;
    }
    /// Physical large/left button: spin, select, and hold for autoplay.
    pub fn large_button(&mut self, hold: bool, now: u32) {
        match self.screen {
            Screen::Game => {
                if hold {
                    if self.auto > 0 || self.auto_finishing_round {
                        self.stop_autoplay();
                    } else {
                        self.start_autoplay(AUTO_INFINITE);
                    }
                } else {
                    self.stop_autoplay();
                    if !self.game.activate(now)
                        && self.game.mode == Mode::Base
                        && self.game.phase == Phase::Ready
                        && self.game.credits < self.game.bet() as u64
                    {
                        self.message = "LOW BALANCE";
                        self.message_until = now.wrapping_add(1800);
                    }
                }
            }
            Screen::Menu => match self.selected {
                0 => self.screen = Screen::Game,
                1 => {
                    let before = self.game.bet_index;
                    self.game.change_bet(if hold { -1 } else { 1 });
                    if before != self.game.bet_index {
                        self.bet_change_since = Some(now);
                    }
                }
                2..=4 => {
                    if self.game.mode == Mode::Base && self.game.phase == Phase::Ready {
                        self.confirm = [Mode::Train, Mode::Duel, Mode::Collect][self.selected - 2];
                        self.stop_autoplay();
                        self.buy_action = BuyAction::Buy;
                        self.buy_armed = false;
                        self.screen = Screen::Confirm
                    }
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
                _ => {}
            },
            Screen::Confirm => {
                // Holds are not purchase gestures. Release is consumed by the
                // board button state machine, so it cannot buy on the way back.
                if hold {
                    return;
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
                    } else if self.game.buy(self.confirm, now) {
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
            Screen::Volume => self.volume = self.volume.saturating_sub(1),
        }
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
        if self.screen != Screen::Game {
            return false;
        }
        let changed = self.game.tick(now);
        if self.auto > 0 || self.auto_finishing_round {
            if let Some(wait) = autoplay_presentation_ms(self.game.mode, self.game.phase) {
                if now.wrapping_sub(self.game.since) >= wait {
                    return self.game.activate(now) || changed;
                }
            }
        }
        if self.game.phase == Phase::Ready && self.game.mode == Mode::Base {
            if self.auto == 0 {
                self.auto_finishing_round = false;
                return changed;
            }
            if now.wrapping_sub(self.game.since) < AUTO_ROUND_DELAY_MS
                || self
                    .bet_change_since
                    .is_some_and(|at| now.wrapping_sub(at) < 500)
            {
                return changed;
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
            } else if !self.game.spin(now) {
                self.stop_autoplay();
                self.message = "LOW BALANCE";
                self.message_until = now.wrapping_add(1800);
            } else {
                self.auto_finishing_round = self.auto == 1;
                if self.auto != AUTO_INFINITE {
                    self.auto -= 1;
                }
            }
            return true;
        }
        changed
    }
}

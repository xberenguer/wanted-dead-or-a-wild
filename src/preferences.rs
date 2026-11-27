//! Preferences-only persistence admission. The existing WANTSV01 record format
//! and journal rotation are unchanged. Native Store must retain uncertainty
//! after failed I/O so a reverted preference can still repair a valid record.
use crate::{
    app::{AUTO_CHOICES, App},
    game::BETS,
    save,
};

pub const RETRY_MS: u32 = 2000;
const CANONICAL_SEED: u64 = 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Stake,
    Volume,
    Brightness,
    AutoplayOption,
}
/// Nine durable choices. Active autoplay, session accounting, outcome RNG,
/// clocks, editor draft, menu position and current game phase are excluded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    stake_minor: u32,
    sound: bool,
    music: bool,
    volume: u8,
    brightness: u8,
    turbo: bool,
    auto_choice: u8,
    loss_choice: u8,
    win_choice: u8,
}
impl Preferences {
    /// Runtime Apps should already satisfy these bounds. Fail closed if a
    /// caller violates them; never index an invalid bet or silently clamp it.
    pub fn capture(app: &App) -> Result<Self, Error> {
        let stake_minor = *BETS.get(app.game.bet_index).ok_or(Error::Stake)?;
        if app.volume > 100 {
            return Err(Error::Volume);
        }
        if !(40..=240).contains(&app.brightness) {
            return Err(Error::Brightness);
        }
        if app.auto_choice >= AUTO_CHOICES.len() || app.loss_choice >= 5 || app.win_choice >= 5 {
            return Err(Error::AutoplayOption);
        }
        Ok(Self {
            stake_minor,
            sound: app.sound,
            music: app.music,
            volume: app.volume,
            brightness: app.brightness,
            turbo: app.game.turbo,
            auto_choice: app.auto_choice as u8,
            loss_choice: app.loss_choice as u8,
            win_choice: app.win_choice as u8,
        })
    }
    /// Keep the current journal's exact decoder/CRC/legacy bet migration.
    /// Invalid gameplay or CRC is not bypassed to salvage unchecked settings.
    pub fn from_compatible_record(record: &[u8; save::SIZE], now: u32) -> Option<Self> {
        Self::capture(&save::decode(record, now)?).ok()
    }
    pub fn stake_minor(&self) -> u32 {
        self.stake_minor
    }
    /// A deterministic zero-credit fresh App, built only for an actual settings
    /// commit. Fixed placeholder game fields preserve WANTSV01 compatibility;
    /// they are not the live App, a resumed game, or an outcome source.
    pub fn canonical_app(&self) -> App {
        let mut app = App::fresh_boot(CANONICAL_SEED, None);
        app.game.bet_index = BETS.iter().position(|&v| v == self.stake_minor).unwrap();
        app.game.turbo = self.turbo;
        app.sound = self.sound;
        app.music = self.music;
        app.volume = self.volume;
        app.brightness = self.brightness;
        app.auto_choice = self.auto_choice as usize;
        app.loss_choice = self.loss_choice as usize;
        app.win_choice = self.win_choice as usize;
        app
    }
    pub fn compatible_record(&self) -> [u8; save::SIZE] {
        save::encode(&self.canonical_app())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    Unchanged,
    Deferred,
    Stored,
    Failed,
}
/// Single-producer synchronous gate: only an acknowledged Store success changes
/// the durable baseline. A failed attempt retains the old baseline; a later
/// retry captures the latest desired choices rather than replaying stale ones.
/// Even a revert requires repair after failed I/O: a complete record can be
/// physically valid despite an error acknowledgement. The native Store must
/// likewise bypass raw equality while its last write result is uncertain.
pub struct DurablePreferences {
    committed: Preferences,
    failed_at: Option<u32>,
}
impl DurablePreferences {
    /// Call after existing quiet-startup processing. A validated loaded App is
    /// the durable baseline when present; otherwise current defaults need no
    /// initial write. Thus saved75% -> effective10% commits once, quiet1% does not.
    pub fn new(current: &App, loaded: Option<&App>) -> Result<Self, Error> {
        let current = Preferences::capture(current)?;
        let committed = match loaded {
            Some(app) => Preferences::capture(app)?,
            None => current,
        };
        Ok(Self {
            committed,
            failed_at: None,
        })
    }
    pub fn committed(&self) -> Preferences {
        self.committed
    }
    pub fn retry_pending(&self) -> bool {
        self.failed_at.is_some()
    }
    pub fn retry_due(&self, now: u32) -> bool {
        self.failed_at
            .is_some_and(|at| now.wrapping_sub(at) >= RETRY_MS)
    }
    /// `commit` must synchronously pass this canonical App to the uncertainty-aware
    /// native Store and return its actual result. Drain panel jobs/pump audio
    /// inside that closure only; unchanged/deferred polls never call it.
    pub fn update(
        &mut self,
        app: &App,
        now: u32,
        commit: impl FnOnce(&App) -> bool,
    ) -> Result<Update, Error> {
        let desired = Preferences::capture(app)?;
        if desired == self.committed && self.failed_at.is_none() {
            return Ok(Update::Unchanged);
        }
        if self
            .failed_at
            .is_some_and(|at| now.wrapping_sub(at) < RETRY_MS)
        {
            return Ok(Update::Deferred);
        }
        let canonical = desired.canonical_app();
        if commit(&canonical) {
            self.committed = desired;
            self.failed_at = None;
            Ok(Update::Stored)
        } else {
            self.failed_at = Some(now);
            Ok(Update::Failed)
        }
    }
}

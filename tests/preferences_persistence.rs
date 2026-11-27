//! Uses the actual native Store with a NOR/erase/fault flash double.
extern crate self as esp_storage;
use core::marker::PhantomData;
use wanted_round::preferences::{DurablePreferences, Error, Preferences, Update};
use wanted_round::{
    app::{AUTO_INFINITE, App, Screen},
    credits::INSERT,
    game::{BETS, Mode, Phase},
    save,
};
#[path = "../firmware/src/store.rs"]
mod store;
const BASE: u32 = 0xd60000;
const BYTES: usize = 16 * 4096;
#[derive(Clone, Copy, Debug)]
enum Fail {
    None,
    Erase,
    Write(usize),
}
pub struct FlashStorage<'a> {
    bytes: Vec<u8>,
    fail: Fail,
    erases: [u32; 16],
    programs: u32,
    lifetime: PhantomData<&'a ()>,
}
impl FlashStorage<'static> {
    fn new() -> Self {
        Self {
            bytes: vec![255; BYTES],
            fail: Fail::None,
            erases: [0; 16],
            programs: 0,
            lifetime: PhantomData,
        }
    }
    fn seed(&mut self, slot: usize, seq: u64, state: &[u8; save::SIZE]) {
        let start = slot * 4096;
        let mut rec = [255u8; 1024];
        rec[..save::SIZE].copy_from_slice(state);
        rec[save::SIZE..save::SIZE + 8].copy_from_slice(&seq.to_le_bytes());
        let crc = save::crc(&rec[..save::SIZE + 8]);
        rec[save::SIZE + 8..save::SIZE + 12].copy_from_slice(&crc.to_le_bytes());
        self.bytes[start..start + 1024].copy_from_slice(&rec);
    }
}
impl FlashStorage<'_> {
    fn range(&self, at: u32, len: usize) -> Result<core::ops::Range<usize>, ()> {
        let start = at.checked_sub(BASE).ok_or(())? as usize;
        let end = start.checked_add(len).ok_or(())?;
        if end > BYTES {
            return Err(());
        }
        Ok(start..end)
    }
    pub fn read_nor(&mut self, at: u32, out: &mut [u8]) -> Result<(), ()> {
        let range = self.range(at, out.len())?;
        out.copy_from_slice(&self.bytes[range]);
        Ok(())
    }
    pub fn erase(&mut self, from: u32, to: u32) -> Result<(), ()> {
        if matches!(self.fail, Fail::Erase) {
            self.fail = Fail::None;
            return Err(());
        }
        let range = self.range(from, to.checked_sub(from).ok_or(())? as usize)?;
        if !range.start.is_multiple_of(4096) || range.len() != 4096 {
            return Err(());
        }
        self.erases[range.start / 4096] += 1;
        self.bytes[range].fill(255);
        Ok(())
    }
    pub fn write_nor(&mut self, at: u32, bytes: &[u8]) -> Result<(), ()> {
        let range = self.range(at, bytes.len())?;
        let partial = match self.fail {
            Fail::Write(n) => Some(n.min(bytes.len())),
            _ => None,
        };
        self.fail = Fail::None;
        let written = partial.unwrap_or(bytes.len());
        for (dst, &src) in self.bytes[range.start..range.start + written]
            .iter_mut()
            .zip(bytes)
        {
            *dst &= src;
        }
        self.programs += 1;
        if partial.is_some() { Err(()) } else { Ok(()) }
    }
}
fn fresh(seed: u64, loaded: Option<&App>) -> App {
    let mut app = App::fresh_boot(seed, loaded);
    app.volume = app.volume.min(10);
    app
}
fn commit(
    gate: &mut DurablePreferences,
    store: &mut store::Store,
    flash: &mut FlashStorage<'_>,
    app: &App,
    now: u32,
) -> Update {
    gate.update(app, now, |canonical| store.update(flash, canonical))
        .unwrap()
}
fn reboot(flash: &mut FlashStorage<'_>, seed: u64) -> (store::Store, App, DurablePreferences) {
    let (store, loaded) = store::Store::new(flash, 100);
    let app = fresh(seed, loaded.as_ref());
    let gate = DurablePreferences::new(&app, loaded.as_ref()).unwrap();
    (store, app, gate)
}
fn funded(seed: u64) -> App {
    let mut app = fresh(seed, None);
    app.large_button(false, 0);
    app.large_button(false, 0);
    while app.credit_editor.focus() != INSERT {
        app.small_button(false, 0)
    }
    app.large_button(false, 0);
    app
}
fn stamp(b: &mut [u8; save::SIZE]) {
    let crc = save::crc(&b[..save::SIZE - 4]);
    b[save::SIZE - 4..].copy_from_slice(&crc.to_le_bytes());
}
#[test]
fn no_record_defaults_and_repeated_quiet_boots_create_no_write() {
    let mut flash = FlashStorage::new();
    let (mut store, app, mut gate) = reboot(&mut flash, 101);
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 0),
        Update::Unchanged
    );
    assert_eq!((store.writes, flash.programs), (0, 0));
    let mut saved = App::new(9);
    saved.volume = 1;
    saved.music = false;
    saved.game.credits = 123456;
    saved.game.history[0] = 999;
    flash.seed(9, 12, &save::encode(&saved));
    for seed in 1..=30 {
        let (mut s, a, mut g) = reboot(&mut flash, seed);
        assert_eq!(
            (a.volume, a.music, a.game.credits, a.game.history_at, a.auto),
            (1, false, 0, 0, 0)
        );
        assert_eq!(a.screen, Screen::Startup);
        assert_eq!(
            commit(&mut g, &mut s, &mut flash, &a, seed as u32),
            Update::Unchanged
        );
        assert_eq!(s.writes, 0);
    }
    assert_eq!(flash.programs, 0);
}
#[test]
fn high_saved_volume_is_capped_and_committed_once_then_is_stable() {
    let mut flash = FlashStorage::new();
    let mut old = App::new(41);
    old.volume = 75;
    old.music = false;
    flash.seed(2, 20, &save::encode(&old));
    let (mut store, app, mut gate) = reboot(&mut flash, 42);
    assert_eq!(app.volume, 10);
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 0),
        Update::Stored
    );
    assert_eq!(store.writes, 1);
    let (mut store, app, mut gate) = reboot(&mut flash, 43);
    assert_eq!(app.volume, 10);
    assert!(!app.music);
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 0),
        Update::Unchanged
    );
    assert_eq!(store.writes, 0);
}
#[test]
fn twelve_thousand_real_game_updates_never_commit_outcomes_or_clocks() {
    let mut flash = FlashStorage::new();
    let (mut store, _) = store::Store::new(&mut flash, 0);
    let mut app = funded(0x20261127);
    app.start_autoplay(AUTO_INFINITE);
    let mut gate = DurablePreferences::new(&app, None).unwrap();
    let before = gate.committed();
    let mut last = 0;
    for frame in 1..=12000u32 {
        let now = frame * 1000 / 30;
        app.tick(now);
        app.advance_effects(f64::from(now - last) / 1000.).unwrap();
        last = now;
        while app.game.take_cue().is_some() {}
        assert_eq!(app.game.cue_overflows, 0);
        assert_eq!(
            commit(&mut gate, &mut store, &mut flash, &app, now),
            Update::Unchanged
        );
    }
    assert!(app.game.spins > 30);
    assert!(app.game.history_at > 30);
    assert_eq!(gate.committed(), before);
    assert_eq!((store.writes, store.errors, flash.programs), (0, 0, 0));
    assert!(flash.erases.iter().all(|&n| n == 0));
}
#[test]
fn each_of_the_nine_durable_choices_triggers_one_compatible_write() {
    for which in 0..9 {
        let mut flash = FlashStorage::new();
        let (mut store, mut app, mut gate) = reboot(&mut flash, 77);
        match which {
            0 => app.sound = false,
            1 => app.music = false,
            2 => app.volume = 1,
            3 => app.brightness = 160,
            4 => app.game.bet_index = 12,
            5 => app.game.turbo = true,
            6 => app.auto_choice = 3,
            7 => app.loss_choice = 2,
            _ => app.win_choice = 4,
        }
        let expected = Preferences::capture(&app).unwrap();
        assert_eq!(
            commit(&mut gate, &mut store, &mut flash, &app, 10),
            Update::Stored
        );
        assert_eq!(store.writes, 1);
        assert_eq!(
            commit(&mut gate, &mut store, &mut flash, &app, 11),
            Update::Unchanged
        );
        assert_eq!(store.writes, 1);
        let (_, loaded) = store::Store::new(&mut flash, 999);
        let loaded = loaded.unwrap();
        assert_eq!(Preferences::capture(&loaded).unwrap(), expected);
        assert_eq!(
            (loaded.game.credits, loaded.game.history_at, loaded.auto),
            (0, 0, 0)
        );
        assert_eq!(
            (loaded.game.mode, loaded.game.phase),
            (Mode::Base, Phase::Ready)
        );
    }
}
#[test]
fn changing_game_session_and_transient_controls_never_changes_the_projection() {
    let mut a = App::new(7);
    let expected = Preferences::capture(&a).unwrap();
    a.auto = 100;
    a.auto_finishing_round = true;
    a.auto_start = 999;
    a.auto_start_history = 9;
    a.game.credits = 0;
    a.game.rng ^= 33;
    a.game.visual_rng ^= 22;
    a.game.phase = Phase::Summary;
    a.game.mode = Mode::Train;
    a.game.pending = Mode::Collect;
    a.game.remaining = 10;
    a.game.sticky = 0x1ffffff;
    a.game.grid = [[0; 5]; 5];
    a.game.previous_grid = [[11; 5]; 5];
    a.game.history = [999; 12];
    a.game.history_at = 999;
    a.game.round_win = 999;
    a.game.collected = 25;
    a.screen = Screen::Credits;
    a.selected = 9;
    a.info_page = 3;
    a.message = "test";
    a.message_until = 999;
    a.exit = true;
    a.bet_change_since = Some(17);
    a.advance_effects(0.033).unwrap();
    assert_eq!(Preferences::capture(&a).unwrap(), expected);
    assert_eq!(
        expected.compatible_record(),
        Preferences::capture(&a).unwrap().compatible_record()
    );
}
#[test]
fn failure_retries_after_two_seconds_and_commits_latest_desired_setting() {
    let mut flash = FlashStorage::new();
    let (mut store, mut app, mut gate) = reboot(&mut flash, 1);
    let baseline = gate.committed();
    app.volume = 1;
    flash.fail = Fail::Erase;
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 100),
        Update::Failed
    );
    assert_eq!(gate.committed(), baseline);
    assert!(gate.retry_pending());
    assert!(!gate.retry_due(2099));
    app.volume = 4;
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 2099),
        Update::Deferred
    );
    assert_eq!(flash.programs, 0);
    assert!(gate.retry_due(2100));
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 2100),
        Update::Stored
    );
    assert_eq!(gate.committed(), Preferences::capture(&app).unwrap());
    assert!(!gate.retry_pending());
    assert_eq!((store.writes, store.errors), (1, 1));
    let (_, loaded) = store::Store::new(&mut flash, 3000);
    assert_eq!(loaded.unwrap().volume, 4);
}
#[test]
fn returning_to_durable_preferences_after_failed_io_requires_one_repair_write() {
    let mut flash = FlashStorage::new();
    let (mut store, mut app, mut gate) = reboot(&mut flash, 2);
    let old = app.volume;
    app.volume = 1;
    flash.fail = Fail::Write(0);
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 10),
        Update::Failed
    );
    app.volume = old;
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 11),
        Update::Deferred
    );
    assert!(gate.retry_pending());
    assert_eq!(
        commit(&mut gate, &mut store, &mut flash, &app, 2010),
        Update::Stored
    );
    assert!(!gate.retry_pending());
    assert!(!gate.retry_due(10000));
    assert_eq!(store.writes, 1);
    assert_eq!(flash.programs, 2);
}
#[test]
fn retry_time_wraps_exactly_like_the_native_u32_clock() {
    let mut gate = DurablePreferences::new(&fresh(5, None), None).unwrap();
    let mut app = fresh(6, None);
    app.volume = 1;
    assert_eq!(
        gate.update(&app, u32::MAX - 1000, |_| false).unwrap(),
        Update::Failed
    );
    assert_eq!(
        gate.update(&app, 998, |_| panic!()).unwrap(),
        Update::Deferred
    );
    assert_eq!(gate.update(&app, 999, |_| true).unwrap(), Update::Stored);
}
#[test]
fn torn_write_retains_previous_record_then_a_retry_advances_one_slot() {
    for written in [0, 1, 511, 512, 519, 520, 521, 522, 523] {
        let mut flash = FlashStorage::new();
        let mut old = App::new(31);
        old.volume = 1;
        old.music = false;
        flash.seed(4, 900, &save::encode(&old));
        let (mut store, mut app, mut gate) = reboot(&mut flash, 32);
        app.brightness = 180;
        flash.fail = Fail::Write(written);
        assert_eq!(
            commit(&mut gate, &mut store, &mut flash, &app, 0),
            Update::Failed
        );
        assert_eq!(store.writes, 0);
        let (_, loaded) = store::Store::new(&mut flash, 77);
        assert_eq!(loaded.unwrap().brightness, 150, "torn{written}");
        assert_eq!(
            commit(&mut gate, &mut store, &mut flash, &app, 2000),
            Update::Stored
        );
        assert_eq!(store.writes, 1);
        let (_, loaded) = store::Store::new(&mut flash, 88);
        assert_eq!(loaded.unwrap().brightness, 180);
        assert_eq!(flash.erases[5], 2);
        assert_eq!(flash.erases[4], 0);
    }
}
#[test]
fn fully_programmed_but_unacknowledged_record_reboots_validly_and_retries_safely() {
    let mut flash = FlashStorage::new();
    let (mut journal, mut app, mut gate) = reboot(&mut flash, 39);
    let old = gate.committed();
    app.music = false;
    flash.fail = Fail::Write(1024);
    assert_eq!(
        commit(&mut gate, &mut journal, &mut flash, &app, 0),
        Update::Failed
    );
    assert_eq!(gate.committed(), old);
    assert_eq!(journal.writes, 0);
    let (_, loaded) = store::Store::new(&mut flash, 1);
    assert!(
        !loaded.unwrap().music,
        "a complete CRC-valid program is durable even when its acknowledgement failed"
    );
    assert_eq!(
        commit(&mut gate, &mut journal, &mut flash, &app, 2000),
        Update::Stored
    );
    assert_eq!(journal.writes, 1);
    assert_eq!(
        flash.erases[0], 2,
        "native retry reuses the same next slot and sequence"
    );
    let (_, loaded) = store::Store::new(&mut flash, 2);
    assert!(!loaded.unwrap().music);
}
#[test]
fn error_at_or_after_outer_crc_boundary_then_revert_repairs_actual_durable_settings() {
    for written in [524, 525, 1023, 1024] {
        let mut flash = FlashStorage::new();
        let app_a = fresh(73, None);
        let a = Preferences::capture(&app_a).unwrap();
        flash.seed(0, 500, &a.compatible_record());
        let (mut journal, mut app, mut gate) = reboot(&mut flash, 74);
        app.music = false;
        flash.fail = Fail::Write(written);
        assert_eq!(
            commit(&mut gate, &mut journal, &mut flash, &app, 100),
            Update::Failed
        );
        let (_, intermediate) = store::Store::new(&mut flash, 101);
        assert!(
            !intermediate.unwrap().music,
            "B is already physically CRC-valid despite failure"
        );
        app.music = true;
        assert_eq!(Preferences::capture(&app).unwrap(), a);
        assert_eq!(
            commit(&mut gate, &mut journal, &mut flash, &app, 101),
            Update::Deferred
        );
        assert_eq!(
            commit(&mut gate, &mut journal, &mut flash, &app, 2100),
            Update::Stored
        );
        assert!(!gate.retry_pending());
        assert_eq!(gate.committed(), a);
        assert_eq!((journal.writes, journal.errors), (1, 1));
        assert_eq!(
            flash.erases[1], 2,
            "repair replaces the uncertain next-slot sequence"
        );
        let (_, loaded) = store::Store::new(&mut flash, 2101);
        assert!(loaded.unwrap().music, "old decoder must select repaired A");
    }
}
#[test]
fn every_four_byte_program_prefix_repairs_a_reverted_preference_before_acknowledging_it() {
    for written in (0..=1024).step_by(4) {
        let mut flash = FlashStorage::new();
        let app_a = fresh(83, None);
        let a = Preferences::capture(&app_a).unwrap();
        flash.seed(0, 600, &a.compatible_record());
        let (mut journal, mut app, mut gate) = reboot(&mut flash, 84);
        app.music = false;
        flash.fail = Fail::Write(written);
        assert_eq!(
            commit(&mut gate, &mut journal, &mut flash, &app, 0),
            Update::Failed
        );
        app.music = true;
        assert_eq!(
            commit(&mut gate, &mut journal, &mut flash, &app, 1999),
            Update::Deferred
        );
        assert_eq!(
            commit(&mut gate, &mut journal, &mut flash, &app, 2000),
            Update::Stored
        );
        assert_eq!(gate.committed(), a);
        assert!(!gate.retry_pending());
        assert_eq!(journal.writes, 1);
        let (_, loaded) = store::Store::new(&mut flash, 2001);
        assert_eq!(
            Preferences::capture(&loaded.unwrap()).unwrap(),
            a,
            "prefix {written}"
        );
    }
}
#[test]
fn settings_writes_keep_the_native_sixteen_slot_rotation() {
    let mut flash = FlashStorage::new();
    let (mut store, mut app, mut gate) = reboot(&mut flash, 98);
    for n in 0..40 {
        app.sound = !app.sound;
        assert_eq!(
            commit(&mut gate, &mut store, &mut flash, &app, n),
            Update::Stored
        );
    }
    assert_eq!((store.writes, flash.programs), (40, 40));
    assert_eq!(&flash.erases[..8], &[3; 8]);
    assert_eq!(&flash.erases[8..], &[2; 8]);
    let (_, loaded) = store::Store::new(&mut flash, 99);
    assert_eq!(loaded.unwrap().sound, app.sound);
}
#[test]
fn every_legacy_stake_migrates_by_amount_and_all_current_stakes_roundtrip() {
    let legacy = [
        20, 40, 60, 80, 100, 120, 160, 200, 300, 400, 500, 1000, 2000, 5000, 10000,
    ];
    for (index, stake) in legacy.into_iter().enumerate() {
        let mut app = App::new(51);
        app.game.bet_index = BETS.iter().position(|&v| v == stake).unwrap();
        let mut b = save::encode(&app);
        b[81..89].copy_from_slice(&(index as u64).to_le_bytes());
        b[402..408].fill(0);
        stamp(&mut b);
        let p = Preferences::from_compatible_record(&b, 0).unwrap();
        assert_eq!(p.stake_minor(), stake);
        let decoded = save::decode(&p.compatible_record(), 1).unwrap();
        assert_eq!(decoded.game.bet(), stake);
    }
    for (index, &stake) in BETS.iter().enumerate() {
        let mut app = App::new(52);
        app.game.bet_index = index;
        let p = Preferences::capture(&app).unwrap();
        assert_eq!(
            Preferences::from_compatible_record(&p.compatible_record(), 1),
            Some(p)
        );
        assert_eq!(p.stake_minor(), stake);
    }
}
#[test]
fn invalid_record_admission_still_requires_both_crcs_and_valid_legacy_game() {
    let app = App::new(61);
    let mut invalid = save::encode(&app);
    invalid[8] = 255;
    stamp(&mut invalid);
    assert!(Preferences::from_compatible_record(&invalid, 0).is_none());
    let mut flash = FlashStorage::new();
    flash.seed(0, 1, &save::encode(&app));
    flash.seed(1, 2, &invalid);
    let (_, loaded) = store::Store::new(&mut flash, 0);
    assert!(loaded.is_some());
    flash.bytes[save::SIZE + 8] ^= 1;
    let (_, loaded) = store::Store::new(&mut flash, 0);
    assert!(loaded.is_none());
}
#[test]
fn invalid_runtime_preferences_fail_before_the_commit_callback() {
    for which in 0..6 {
        let mut app = fresh(9, None);
        let mut gate = DurablePreferences::new(&app, None).unwrap();
        let expected = match which {
            0 => {
                app.game.bet_index = usize::MAX;
                Error::Stake
            }
            1 => {
                app.volume = 101;
                Error::Volume
            }
            2 => {
                app.brightness = 39;
                Error::Brightness
            }
            3 => {
                app.auto_choice = usize::MAX;
                Error::AutoplayOption
            }
            4 => {
                app.loss_choice = 5;
                Error::AutoplayOption
            }
            _ => {
                app.win_choice = 5;
                Error::AutoplayOption
            }
        };
        assert_eq!(
            gate.update(&app, 0, |_| panic!("invalid settings reached flash")),
            Err(expected)
        );
    }
}
#[test]
fn canonical_payload_is_fixed_game_zero_without_mutating_the_live_app() {
    let mut a = funded(0x111);
    assert!(a.game.buy(Mode::Duel, 0));
    a.start_autoplay(AUTO_INFINITE);
    a.tick(1533);
    a.advance_effects(0.033).unwrap();
    let before = save::encode(&a);
    let p = Preferences::capture(&a).unwrap();
    let record = p.compatible_record();
    assert_eq!(save::encode(&a), before);
    let loaded = save::decode(&record, 999).unwrap();
    assert_eq!(
        (
            loaded.game.credits,
            loaded.game.history_at,
            loaded.game.round_win,
            loaded.game.bonus_win,
            loaded.game.remaining,
            loaded.game.sticky,
            loaded.auto
        ),
        (0, 0, 0, 0, 0, 0, 0)
    );
    let boot = fresh(999, Some(&loaded));
    assert_eq!(
        (boot.game.credits, boot.game.history_at, boot.auto),
        (0, 0, 0)
    );
    assert_eq!(boot.screen, Screen::Startup);
    assert_ne!(boot.game.rng, loaded.game.rng);
}

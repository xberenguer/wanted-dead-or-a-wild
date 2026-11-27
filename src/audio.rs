//! Allocation-free reference-event audio. Gains/delays come from the official
//! client's sound config. Stereo source clips are downmixed for the mono amp.
//! Eight voices preserve overlapping reel/feature sounds; outcome RNG is never
//! used for sound-pool selection. Sequence-tier music/pitch and WebAudio ducking
//! are separate work; no approximation is presented as an identical DSP chain.
use crate::game::{Cue, Mode, Phase};
pub const RATE: u64 = 22_050;
const VOICES: usize = 8;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    pub offset: usize,
    pub samples: usize,
}
#[derive(Clone, Copy, Default)]
pub struct ExtraClips {
    pub rumble: Option<Clip>,
    pub train_intro: Option<Clip>,
    pub fs_dialog: Option<Clip>,
    pub duel_flute: Option<Clip>,
    pub revolver_shot_2: Option<Clip>,
    pub revolver_shot_3: Option<Clip>,
    pub duel_skull: Option<Clip>,
    pub sticky_wild: Option<Clip>,
    pub multiply: Option<Clip>,
    pub counter_update: Option<Clip>,
    pub reload: Option<Clip>,
    pub win_end_bet_over: Option<Clip>,
    pub win_end_high: Option<Clip>,
    pub fs_dead_landed: Option<Clip>,
    pub fs_duel_landed: Option<Clip>,
    pub fs_train_landed: Option<Clip>,
    pub multiplier_cannon: Option<Clip>,
    pub wild_cannon: Option<Clip>,
    pub bullet: Option<Clip>,
    pub tier_change_2: Option<Clip>,
}
impl ExtraClips {
    pub const NONE: Self = Self {
        rumble: None,
        train_intro: None,
        fs_dialog: None,
        duel_flute: None,
        revolver_shot_2: None,
        revolver_shot_3: None,
        duel_skull: None,
        sticky_wild: None,
        multiply: None,
        counter_update: None,
        reload: None,
        win_end_bet_over: None,
        win_end_high: None,
        fs_dead_landed: None,
        fs_duel_landed: None,
        fs_train_landed: None,
        multiplier_cannon: None,
        wild_cannon: None,
        bullet: None,
        tier_change_2: None,
    };
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Effect,
    Rumble,
    WinCount,
    DuelFlute,
    DuelCocking,
    GunShot,
    DuelSkull,
    ModeEntry,
    StickyWild,
}
#[derive(Clone, Copy)]
struct Voice {
    clip: Option<Clip>,
    at: usize,
    start: u64,
    gain: u16,
    looped: bool,
    tag: Tag,
}
impl Voice {
    const EMPTY: Self = Self {
        clip: None,
        at: 0,
        start: 0,
        gain: 0,
        looped: false,
        tag: Tag::Effect,
    };
}
/// Event amplitudes are thousandths of source amplitude, matching reference
/// relative gains. `volume` is the user's independent 0..100 global control.
pub struct Mixer<'a> {
    data: &'a [u8],
    base: &'a [(usize, usize)],
    extras: ExtraClips,
    voices: [Voice; VOICES],
    music: Voice,
    pub volume: u8,
    pub sound: bool,
    pub music_on: bool,
    pub samples: u64,
    mode: Mode,
    phase: Phase,
    pool: u32,
    gun_order: [u8; 3],
    gun_next: u8,
    last_vs: Option<u64>,
    last_gun: Option<u64>,
    last_skull: Option<u64>,
    last_sticky: Option<u64>,
}
pub fn decode_mulaw(v: u8) -> i16 {
    let v = !v;
    let t = ((((v & 15) as i32) << 3) + 132) << ((v >> 4) & 7);
    let t = t - 132;
    if v & 128 != 0 { -t as i16 } else { t as i16 }
}
impl<'a> Mixer<'a> {
    pub fn new(data: &'a [u8], base: &'a [(usize, usize)]) -> Self {
        let mut m = Self {
            data,
            base,
            extras: ExtraClips::NONE,
            voices: [Voice::EMPTY; VOICES],
            music: Voice::EMPTY,
            volume: 10,
            sound: true,
            music_on: true,
            samples: 0,
            mode: Mode::Base,
            phase: Phase::Ready,
            pool: 0x37a26c51,
            gun_order: [0, 1, 2],
            gun_next: 3,
            last_vs: None,
            last_gun: None,
            last_skull: None,
            last_sticky: None,
        };
        m.set_music(0);
        m
    }
    pub fn set_extras(&mut self, clips: ExtraClips) {
        self.extras = clips;
    }
    fn base(&self, id: usize) -> Option<Clip> {
        self.base
            .get(id)
            .map(|&(offset, samples)| Clip { offset, samples })
    }
    fn valid(&self, clip: Clip) -> bool {
        clip.samples > 0
            && clip
                .offset
                .checked_add(clip.samples)
                .is_some_and(|end| end <= self.data.len())
    }
    fn set_music(&mut self, id: usize) {
        self.music = Voice::EMPTY;
        if let Some(c) = self.base(id).filter(|c| self.valid(*c)) {
            self.music = Voice {
                clip: Some(c),
                gain: 300,
                looped: true,
                ..Voice::EMPTY
            };
        }
    }
    pub fn mode(&mut self, mode: Mode) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        // Collect -> Showdown stays on the same original dead-music sequence.
        let id = match mode {
            Mode::Base => 0,
            Mode::Train => 1,
            Mode::Duel => 2,
            _ => 3,
        };
        if self.music.clip != self.base(id) {
            self.set_music(id);
        }
        self.stop(Tag::ModeEntry);
        if let Some(c) = match mode {
            Mode::Train => self.extras.train_intro,
            Mode::Duel | Mode::Collect => self.extras.fs_dialog,
            _ => None,
        } {
            self.play(c, 200, 500, false, Tag::ModeEntry);
        }
    }
    /// Call for every game phase transition, including a player skip. This stops
    /// looping spin rumble and win count when their presentation actually ends.
    pub fn phase(&mut self, phase: Phase) {
        if self.phase == Phase::Spin && phase != Phase::Spin {
            self.stop(Tag::Rumble);
        }
        if self.phase == Phase::Award && phase != Phase::Award {
            self.stop(Tag::WinCount);
        }
        self.phase = phase;
    }
    pub fn stop(&mut self, tag: Tag) {
        for voice in &mut self.voices {
            if voice.tag == tag {
                voice.clip = None;
            }
        }
    }
    pub fn play(&mut self, clip: Clip, gain: u16, delay_ms: u32, looped: bool, tag: Tag) {
        if !self.valid(clip) || gain == 0 {
            return;
        }
        // These state-owned loops/entry cues cannot stack. Source VS one-shots
        // and delayed cocking remain independent until an explicit stop cue.
        if matches!(tag, Tag::Rumble | Tag::WinCount | Tag::ModeEntry) {
            self.stop(tag);
        }
        let slot = self
            .voices
            .iter()
            .position(|v| v.clip.is_none())
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| !v.looped)
                    .min_by_key(|(_, v)| v.start)
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            });
        self.voices[slot] = Voice {
            clip: Some(clip),
            at: 0,
            start: self.samples + (delay_ms as u64 * RATE / 1000),
            gain: gain.min(666),
            looped,
            tag,
        };
    }
    /// Sound pools use an audio-only PRNG, independent of game outcome draws.
    fn pool_random(&mut self) -> u32 {
        self.pool ^= self.pool << 13;
        self.pool ^= self.pool >> 17;
        self.pool ^= self.pool << 5;
        self.pool
    }
    fn next_gun_variant(&mut self) -> u8 {
        if self.gun_next >= 3 {
            self.gun_order = [0, 1, 2];
            for i in (1..3).rev() {
                let j = self.pool_random() as usize % (i + 1);
                self.gun_order.swap(i, j);
            }
            self.gun_next = 0;
        }
        let variant = self.gun_order[self.gun_next as usize];
        self.gun_next += 1;
        variant
    }
    fn rate_limited(&self, last: Option<u64>, milliseconds: u64) -> bool {
        last.is_some_and(|at| {
            // Keep fractional-sample boundaries: 150ms is 3307.5 samples.
            self.samples.wrapping_sub(at).saturating_mul(1000) < RATE * milliseconds
        })
    }
    pub fn cue(&mut self, cue: Cue) {
        match cue {
            Cue::StickyWild => {
                // Original stickWild is one immediate playSound, gain .15,
                // maxrate 100 ms. Its action starts before the separate 100 ms
                // visual queue delay. A simultaneous 25-cell burst produces
                // one sound; later accepted one-shots may overlap naturally.
                if self.rate_limited(self.last_sticky, 100) {
                    return;
                }
                self.last_sticky = Some(self.samples);
                if let Some(c) = self.extras.sticky_wild {
                    self.play(c, 150, 0, false, Tag::StickyWild);
                }
                return;
            }
            Cue::DuelTrigger => {
                if let Some(c) = self.extras.duel_flute {
                    self.play(c, 300, 700, false, Tag::DuelFlute);
                }
                return;
            }
            Cue::DuelCancel => {
                // Cancels both delayed and already playing flute voices only.
                self.stop(Tag::DuelFlute);
                return;
            }
            Cue::DuelCocking => {
                // Base 7 is original gun_cocking. This is the unscaled wall
                // delay from a shot delivered at track speed 1, not a VS phase
                // timer. Later cancel/phase/mode changes do not cancel it.
                if let Some(c) = self.base(7) {
                    self.play(c, 500, 1000, false, Tag::DuelCocking);
                }
                return;
            }
            Cue::Gun => {
                if self.rate_limited(self.last_gun, 150) {
                    return;
                }
                self.last_gun = Some(self.samples);
                let (clip, gain) = match self.next_gun_variant() {
                    0 => (self.base(8), 300),
                    1 => (self.extras.revolver_shot_2, 210),
                    _ => (self.extras.revolver_shot_3, 300),
                };
                if let Some(c) = clip {
                    self.play(c, gain, 0, false, Tag::GunShot);
                }
                return;
            }
            Cue::DuelSkull => {
                if self.rate_limited(self.last_skull, 150) {
                    return;
                }
                self.last_skull = Some(self.samples);
                if let Some(c) = self.extras.duel_skull {
                    self.play(c, 210, 0, false, Tag::DuelSkull);
                }
                return;
            }
            Cue::Vs => {
                if self.rate_limited(self.last_vs, 100) {
                    return;
                }
                self.last_vs = Some(self.samples);
            }
            _ => {}
        }
        let (id, gain, looped, tag) = match cue {
            Cue::Spin => (4, 100, false, Tag::Effect),
            Cue::Stop => (5, 115, false, Tag::Effect),
            Cue::Vs => (6, 200, false, Tag::Effect),
            Cue::Win => (9, 50, self.phase == Phase::Award, Tag::WinCount),
            Cue::Train => (11, 150, false, Tag::Effect),
            Cue::Duel => (12, 150, false, Tag::Effect),
            Cue::Dead => (13, 150, false, Tag::Effect),
            Cue::Collect => (14, 200, false, Tag::Effect),
            Cue::Mult => (15, 200, false, Tag::Effect),
            Cue::Showdown => (16, 200, false, Tag::Effect),
            Cue::Button => (17, 350, false, Tag::Effect),
            Cue::DuelTrigger
            | Cue::DuelCancel
            | Cue::DuelCocking
            | Cue::Gun
            | Cue::DuelSkull
            | Cue::StickyWild => {
                return;
            }
        };
        if let Some(c) = self.base(id) {
            self.play(c, gain, 0, looped, tag);
        }
        if cue == Cue::Spin && self.phase == Phase::Spin {
            if let Some(c) = self.extras.rumble {
                self.play(c, 15, 0, true, Tag::Rumble);
            }
        }
    }
    pub fn active_voices(&self, tag: Tag) -> usize {
        self.voices
            .iter()
            .filter(|v| v.clip.is_some() && v.tag == tag)
            .count()
    }
    pub fn next_sample(&mut self) -> i16 {
        fn take(data: &[u8], voice: &mut Voice, clock: u64) -> i32 {
            let Some(c) = voice.clip else { return 0 };
            if clock < voice.start {
                return 0;
            }
            if voice.at >= c.samples {
                if voice.looped {
                    voice.at = 0
                } else {
                    voice.clip = None;
                    return 0;
                }
            }
            let s = decode_mulaw(data[c.offset + voice.at]) as i32;
            voice.at += 1;
            s * voice.gain as i32 / 1000
        }
        let bg = take(self.data, &mut self.music, self.samples);
        let mut fx = 0;
        for voice in &mut self.voices {
            fx += take(self.data, voice, self.samples);
        }
        self.samples = self.samples.wrapping_add(1);
        let mixed = (if self.music_on { bg } else { 0 }) + (if self.sound { fx } else { 0 });
        // Keep the prior single-effect ceiling even when several reference voices
        // overlap. Preserve the user's global 2%/10% setting without raising output.
        (mixed.clamp(-21845, 21845) * self.volume.min(100) as i32 / 100) as i16
    }
}

//! Independent contracts from the official sound-events/sequences/group JSON.
use wanted_round::{
    audio::{Clip, ExtraClips, Mixer, RATE, Tag, decode_mulaw},
    game::{Cue, Mode, Phase},
};
const BASE: [(usize, usize); 18] = [(0, 2); 18];
fn mixer(data: &[u8]) -> Mixer<'_> {
    let mut m = Mixer::new(data, &BASE);
    m.volume = 100;
    m.music_on = false;
    m
}
#[test]
fn g711_mulaw_matches_published_reference_extrema_and_zero_codes() {
    assert_eq!(decode_mulaw(0xff), 0);
    assert_eq!(decode_mulaw(0x7f), 0);
    assert_eq!(decode_mulaw(0x80), 32124);
    assert_eq!(decode_mulaw(0), -32124);
}
#[test]
fn reference_cue_gains_scale_source_amplitude_before_global_volume() {
    let data = [0x80; 2];
    for (cue, per_mille) in [
        (Cue::Spin, 100),
        (Cue::Stop, 115),
        (Cue::Vs, 200),
        (Cue::Button, 350),
        (Cue::Collect, 200),
        (Cue::Mult, 200),
        (Cue::Showdown, 200),
    ] {
        let mut m = mixer(&data);
        m.volume = 2;
        m.cue(cue);
        assert_eq!(
            m.next_sample(),
            ((32124 * per_mille / 1000) * 2 / 100) as i16,
            "{cue:?}"
        );
    }
}
#[test]
fn overlapping_effects_are_preserved_instead_of_restarting_one_voice() {
    let data = [0x80; 2];
    let mut m = mixer(&data);
    m.cue(Cue::Stop);
    m.cue(Cue::Collect);
    assert_eq!(m.active_voices(Tag::Effect), 2);
    assert_eq!(
        m.next_sample(),
        (32124 * 115 / 1000 + 32124 * 200 / 1000) as i16
    );
    assert_eq!(
        m.next_sample(),
        (32124 * 115 / 1000 + 32124 * 200 / 1000) as i16
    );
    assert_eq!(m.next_sample(), 0);
}
#[test]
fn mode_intro_uses_reference_half_second_delay_and_is_not_duplicated() {
    let data = [0x80; 2];
    let mut m = mixer(&data);
    let c = Clip {
        offset: 0,
        samples: 2,
    };
    m.set_extras(ExtraClips {
        fs_dialog: Some(c),
        train_intro: Some(c),
        ..ExtraClips::NONE
    });
    m.mode(Mode::Collect);
    m.mode(Mode::Collect);
    assert_eq!(m.active_voices(Tag::ModeEntry), 1);
    for _ in 0..RATE / 2 {
        assert_eq!(m.next_sample(), 0);
    }
    assert_eq!(m.next_sample(), (32124 * 200 / 1000) as i16);
    m.mode(Mode::Base);
    assert_eq!(m.active_voices(Tag::ModeEntry), 0);
}
#[test]
fn rumble_loops_during_spin_then_stops_on_reels_end() {
    let data = [0x80; 2];
    let mut m = mixer(&data);
    m.set_extras(ExtraClips {
        rumble: Some(Clip {
            offset: 0,
            samples: 2,
        }),
        ..ExtraClips::NONE
    });
    m.phase(Phase::Spin);
    m.cue(Cue::Spin);
    m.next_sample();
    m.next_sample();
    for _ in 0..20 {
        assert_eq!(m.next_sample(), (32124 * 15 / 1000) as i16);
    }
    assert_eq!(m.active_voices(Tag::Rumble), 1);
    m.phase(Phase::Award);
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.active_voices(Tag::Rumble), 0);
}
#[test]
fn win_count_loop_stops_when_award_is_skipped_or_completed() {
    let data = [0x80; 2];
    let mut m = mixer(&data);
    m.phase(Phase::Award);
    m.cue(Cue::Win);
    for _ in 0..20 {
        assert_eq!(m.next_sample(), (32124 * 50 / 1000) as i16);
    }
    m.phase(Phase::Ready);
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.active_voices(Tag::WinCount), 0);
}
#[test]
fn delayed_flute_requires_explicit_cancel_not_a_phase_change() {
    let data = [0x80; 2];
    let mut m = mixer(&data);
    m.set_extras(ExtraClips {
        duel_flute: Some(Clip {
            offset: 0,
            samples: 2,
        }),
        ..ExtraClips::NONE
    });
    m.phase(Phase::Duel);
    m.cue(Cue::DuelTrigger);
    assert_eq!(m.active_voices(Tag::DuelFlute), 1);
    m.phase(Phase::Award);
    assert_eq!(m.active_voices(Tag::DuelFlute), 1);
    m.cue(Cue::DuelCancel);
    for _ in 0..RATE {
        m.next_sample();
    }
    assert_eq!(m.active_voices(Tag::DuelFlute), 0);
}
#[test]
fn polyphony_cannot_raise_the_prior_output_ceiling_or_resume_muted_old_effects() {
    let data = [0x80; 2];
    let mut m = mixer(&data);
    m.volume = 2;
    for _ in 0..8 {
        m.play(
            Clip {
                offset: 0,
                samples: 2,
            },
            666,
            0,
            false,
            Tag::Effect,
        );
    }
    assert_eq!(m.next_sample(), (21845i32 * 2 / 100) as i16);
    m.volume = 0;
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.next_sample(), 0);
    m.volume = 10;
    assert_eq!(m.next_sample(), 0);
}
#[test]
fn invalid_clips_are_rejected_and_voice_pressure_preserves_looping_rumble() {
    let data = [0x80; 32];
    let mut m = mixer(&data);
    m.play(
        Clip {
            offset: usize::MAX,
            samples: 2,
        },
        100,
        0,
        false,
        Tag::Effect,
    );
    m.play(
        Clip {
            offset: 0,
            samples: 0,
        },
        100,
        0,
        false,
        Tag::Effect,
    );
    assert_eq!(m.active_voices(Tag::Effect), 0);
    let clip = Clip {
        offset: 0,
        samples: 32,
    };
    m.play(clip, 15, 0, true, Tag::Rumble);
    for _ in 0..32 {
        m.play(clip, 100, 0, false, Tag::Effect);
    }
    assert_eq!(m.active_voices(Tag::Rumble), 1);
    assert_eq!(m.active_voices(Tag::Effect), 7);
}

#[path = "../firmware/src/extra_audio.rs"]
mod extra_audio;
const PACKED: &[u8] = include_bytes!("../assets/wanted-assets.bin");
const FX_TAIL: &[u8] = include_bytes!("../assets/extra-audio.bin");
#[test]
fn appended_reference_fx_are_byte_exact_in_bounds_and_match_asset_header() {
    use wanted_round::assets;
    assert_eq!(PACKED.len(), assets::ASSET_BYTES);
    assert_eq!(
        u32::from_le_bytes(PACKED[8..12].try_into().unwrap()) as usize,
        PACKED.len()
    );
    let c = extra_audio::EXTRA_CLIPS;
    let clips = [
        c.rumble,
        c.train_intro,
        c.fs_dialog,
        c.duel_flute,
        c.revolver_shot_2,
        c.revolver_shot_3,
        c.duel_skull,
        c.sticky_wild,
        c.multiply,
        c.counter_update,
        c.reload,
        c.win_end_bet_over,
        c.win_end_high,
        c.fs_dead_landed,
        c.fs_duel_landed,
        c.fs_train_landed,
        c.multiplier_cannon,
        c.wild_cannon,
        c.bullet,
        c.tier_change_2,
    ];
    let base = clips.iter().flatten().map(|c| c.offset).min().unwrap();
    assert_eq!(&PACKED[base..], FX_TAIL);
    let mut end = base;
    for clip in clips {
        let clip = clip.unwrap();
        assert_eq!(clip.offset, end);
        assert!(clip.samples > 0);
        end += clip.samples;
        assert!(end <= PACKED.len());
    }
    assert!(PACKED.len() - end < 4); // only final NOR word-alignment padding
    for image in assets::IMAGES {
        assert!(image.offset + image.w * image.h * 2 <= base);
    }
    for &(offset, samples) in assets::AUDIO {
        assert!(offset + samples <= base);
    }
}
#[test]
fn actual_appended_clips_mix_without_exceeding_user_two_percent_peak() {
    use wanted_round::{assets, game::Game};
    let mut m = Mixer::new(PACKED, assets::AUDIO);
    m.volume = 2;
    m.set_extras(extra_audio::EXTRA_CLIPS);
    let mut game = Game::new(381);
    game.spin(0);
    let rng = game.rng;
    m.phase(game.phase);
    while let Some(c) = game.take_cue() {
        m.cue(c);
    }
    let mut nonzero = 0;
    for _ in 0..RATE {
        let sample = m.next_sample();
        assert!((sample as i32).abs() <= 21845 * 2 / 100);
        if sample != 0 {
            nonzero += 1;
        }
    }
    assert!(nonzero > 1000);
    assert_eq!(game.rng, rng);
    m.phase(Phase::Award);
    assert_eq!(m.active_voices(Tag::Rumble), 0);
}

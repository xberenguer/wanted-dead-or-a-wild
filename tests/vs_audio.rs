//! Original 1.75.1 VS event/pool contracts, independent of animation duration.
use wanted_round::{
    audio::{Clip, ExtraClips, Mixer, RATE, Tag, decode_mulaw},
    game::{Cue, Mode},
};
const BASE: [(usize, usize); 18] = [
    (0, 1),
    (1, 1),
    (2, 1),
    (3, 1),
    (4, 1),
    (5, 1),
    (6, 1),
    (7, 1),
    (8, 1),
    (9, 1),
    (10, 1),
    (11, 1),
    (12, 1),
    (13, 1),
    (14, 1),
    (15, 1),
    (16, 1),
    (17, 1),
];
const DATA: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x80, 0x90, 0x82, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0x83, 0x84, 0x85, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0xff, 0xff, 0xff,
];
fn mixer() -> Mixer<'static> {
    let mut m = Mixer::new(&DATA, &BASE);
    m.music_on = false;
    m.volume = 100;
    m.set_extras(ExtraClips {
        duel_flute: Some(Clip {
            offset: 21,
            samples: 8,
        }),
        revolver_shot_2: Some(Clip {
            offset: 18,
            samples: 1,
        }),
        revolver_shot_3: Some(Clip {
            offset: 19,
            samples: 1,
        }),
        duel_skull: Some(Clip {
            offset: 20,
            samples: 1,
        }),
        ..ExtraClips::NONE
    });
    m
}
fn amplitude(offset: usize, gain: i32) -> i16 {
    (i32::from(decode_mulaw(DATA[offset])) * gain / 1000) as i16
}
fn advance(m: &mut Mixer<'_>, target: u64) {
    while m.samples < target {
        m.next_sample();
    }
}
fn gun_id(sample: i16) -> usize {
    [amplitude(8, 300), amplitude(18, 210), amplitude(19, 300)]
        .iter()
        .position(|&v| v == sample)
        .expect("a genuine gunshot variant with original gain")
}
#[test]
fn base_seven_is_the_current_packed_original_gun_cocking_clip() {
    let manifest = include_str!("../assets/manifest.json");
    let entry = manifest.split("\"gun_cocking\",").nth(1).unwrap();
    let numbers = entry
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .take(2)
        .map(|s| s.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(wanted_round::assets::AUDIO[7], (numbers[0], numbers[1]));
    assert_eq!(numbers[1], 8666);
}
#[test]
fn landed_vs_has_only_landed_sound_and_a_100ms_wall_rate_limit() {
    let mut m = mixer();
    m.cue(Cue::Vs);
    assert_eq!(m.active_voices(Tag::DuelFlute), 0);
    assert_eq!(m.next_sample(), amplitude(6, 200));
    m.cue(Cue::Vs);
    assert_eq!(m.next_sample(), 0);
    advance(&mut m, RATE / 10 - 1);
    m.cue(Cue::Vs);
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.samples, RATE / 10);
    m.cue(Cue::Vs);
    assert_eq!(m.next_sample(), amplitude(6, 200));
}
#[test]
fn trigger_has_no_landing_sound_and_flute_starts_after_700ms() {
    let mut m = mixer();
    m.cue(Cue::DuelTrigger);
    assert_eq!(m.active_voices(Tag::Effect), 0);
    assert_eq!(m.active_voices(Tag::DuelFlute), 1);
    for _ in 0..RATE * 700 / 1000 {
        assert_eq!(m.next_sample(), 0);
    }
    assert_eq!(m.next_sample(), amplitude(21, 300));
}
#[test]
fn cancel_stops_pending_and_playing_flute_without_other_vs_sounds() {
    for started in [false, true] {
        let mut m = mixer();
        m.cue(Cue::DuelTrigger);
        if started {
            advance(&mut m, RATE * 700 / 1000);
            assert_eq!(m.next_sample(), amplitude(21, 300));
        }
        m.cue(Cue::DuelCancel);
        assert_eq!(m.active_voices(Tag::DuelFlute), 0);
        for _ in 0..RATE {
            assert_eq!(m.next_sample(), 0);
        }
    }
}
#[test]
fn source_cocking_waits_1000ms_and_survives_cancel_phase_and_mode() {
    let mut m = mixer();
    m.volume = 3;
    m.cue(Cue::DuelTrigger);
    m.cue(Cue::DuelCocking);
    m.cue(Cue::DuelCancel);
    m.phase(wanted_round::game::Phase::Award);
    m.mode(Mode::Train);
    assert_eq!(m.active_voices(Tag::DuelCocking), 1);
    assert_eq!(m.volume, 3);
    for _ in 0..RATE {
        assert_eq!(m.next_sample(), 0);
    }
    assert_eq!(
        m.next_sample(),
        (i32::from(amplitude(7, 500)) * 3 / 100) as i16
    );
}
#[test]
fn separately_queued_cocking_callbacks_do_not_replace_each_other() {
    let mut m = mixer();
    m.cue(Cue::DuelCocking);
    advance(&mut m, RATE / 2);
    m.cue(Cue::DuelCocking);
    assert_eq!(m.active_voices(Tag::DuelCocking), 2);
    advance(&mut m, RATE);
    assert_eq!(m.next_sample(), amplitude(7, 500));
    advance(&mut m, RATE + RATE / 2);
    assert_eq!(m.next_sample(), amplitude(7, 500));
}
#[test]
fn gun_pool_uses_each_of_three_original_variants_once_per_shuffled_cycle() {
    let mut m = mixer();
    let interval = (RATE * 150).div_ceil(1000);
    let mut now = 0;
    for _ in 0..10 {
        let mut seen = 0;
        for _ in 0..3 {
            advance(&mut m, now);
            m.cue(Cue::Gun);
            let id = gun_id(m.next_sample());
            assert_eq!(seen & (1 << id), 0);
            seen |= 1 << id;
            now += interval;
        }
        assert_eq!(seen, 7);
    }
    assert_eq!(m.active_voices(Tag::DuelFlute), 0);
    assert_eq!(m.active_voices(Tag::DuelCocking), 0);
}
#[test]
fn rate_limited_gun_events_do_not_consume_pool_items_or_rng() {
    let (mut clean, mut noisy) = (mixer(), mixer());
    clean.cue(Cue::Gun);
    noisy.cue(Cue::Gun);
    assert_eq!(clean.next_sample(), noisy.next_sample());
    advance(&mut noisy, 1000);
    noisy.cue(Cue::Gun);
    advance(&mut noisy, 3307);
    noisy.cue(Cue::Gun);
    // 150ms is 3307.5 samples: 3307 is still blocked, 3308 is accepted.
    for now in [3308, 6616, 9924, 13232] {
        advance(&mut clean, now);
        advance(&mut noisy, now);
        clean.cue(Cue::Gun);
        noisy.cue(Cue::Gun);
        assert_eq!(clean.next_sample(), noisy.next_sample());
    }
}
#[test]
fn skull_uses_210gain_and_its_own_150ms_pool_limit() {
    let mut m = mixer();
    m.cue(Cue::DuelSkull);
    assert_eq!(m.next_sample(), amplitude(20, 210));
    m.cue(Cue::DuelSkull);
    assert_eq!(m.next_sample(), 0);
    advance(&mut m, 3307);
    m.cue(Cue::DuelSkull);
    assert_eq!(m.next_sample(), 0);
    m.cue(Cue::DuelSkull);
    assert_eq!(m.next_sample(), amplitude(20, 210));
    m.cue(Cue::Gun);
    assert_eq!(m.active_voices(Tag::GunShot), 1); // different pool, not blocked by skull
}

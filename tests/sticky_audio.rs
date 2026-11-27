//! Literal original stickWild event: one immediate .15-gain sticky_wild sound,
//! per-sound 100 ms rate limit, independent of the delayed visual loop.
use wanted_round::{
    audio::{Clip, ExtraClips, Mixer, RATE, Tag, decode_mulaw},
    game::{Cue, Game, Mode, Phase},
};
const BASE: [(usize, usize); 18] = [(0, 1); 18];
fn mixer(data: &[u8]) -> Mixer<'_> {
    let mut m = Mixer::new(data, &BASE);
    m.music_on = false;
    m.volume = 1;
    m.set_extras(ExtraClips {
        sticky_wild: Some(Clip {
            offset: 0,
            samples: data.len(),
        }),
        ..ExtraClips::NONE
    });
    m
}
fn expected(code: u8, voices: i32, volume: i32) -> i16 {
    ((i32::from(decode_mulaw(code)) * 150 / 1000 * voices).clamp(-21845, 21845) * volume / 100)
        as i16
}
fn advance(m: &mut Mixer<'_>, at: u64) {
    while m.samples < at {
        m.next_sample();
    }
}
#[test]
fn frozen_original_event_has_the_verified_clip_gain_and_rate_without_a_pool_or_visual_delay() {
    let proof = include_str!("fixtures/winfx/sticky-audio-source.json");
    assert!(proof.contains("2969517f8f4272203d75409aacaca7a0cfd9a343416a0566f9a5e043d8c9907d"));
    assert!(proof.contains("\"id\": \"stickWild\""));
    assert!(proof.contains("\"id\": \"sticky_wild\""));
    assert!(proof.contains("\"volume\": 0.15"));
    assert!(proof.contains("\"maxrate\": 100"));
    assert!(proof.contains("\"accepted_simultaneous_25\": 1"));
    assert!(proof.contains("\"accepted_at_exact_100ms\": true"));
    assert!(proof.contains(
        "ng.Action(ed,new td(function(e){return n.publish(\\\"game\\\",\\\"stickWild\\\")"
    ));
}
#[test]
fn reference_sound_starts_immediately_at_gain_point15_without_changing_quiet_volume() {
    let data = [0x80; 32];
    let mut m = mixer(&data);
    m.cue(Cue::StickyWild);
    assert_eq!(m.active_voices(Tag::StickyWild), 1);
    assert_eq!(m.active_voices(Tag::Effect), 0);
    assert_eq!(m.next_sample(), expected(0x80, 1, 1));
    assert_eq!(m.volume, 1);
    for _ in 1..data.len() {
        assert_eq!(m.next_sample(), expected(0x80, 1, 1));
    }
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.active_voices(Tag::StickyWild), 0);
}
#[test]
fn twenty_five_simultaneous_stickies_make_one_voice_and_rate_limit_accepts_exact_100ms() {
    let data = [0x80; 32];
    let mut m = mixer(&data);
    for _ in 0..25 {
        m.cue(Cue::StickyWild);
    }
    assert_eq!(m.active_voices(Tag::StickyWild), 1);
    assert_eq!(m.next_sample(), expected(0x80, 1, 1));
    advance(&mut m, RATE / 10 - 1);
    m.cue(Cue::StickyWild);
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.samples, RATE / 10);
    m.cue(Cue::StickyWild);
    assert_eq!(m.next_sample(), expected(0x80, 1, 1));
    assert_eq!(m.active_voices(Tag::StickyWild), 1);
}
#[test]
fn accepted_later_one_shots_overlap_naturally_and_survive_phase_or_mode_changes() {
    let data = vec![0x80; RATE as usize];
    let mut m = mixer(&data);
    m.cue(Cue::StickyWild);
    advance(&mut m, RATE / 10);
    m.cue(Cue::StickyWild);
    assert_eq!(m.active_voices(Tag::StickyWild), 2);
    assert_eq!(m.next_sample(), expected(0x80, 2, 1));
    m.phase(Phase::Award);
    m.phase(Phase::Ready);
    m.mode(Mode::Train);
    m.mode(Mode::Base);
    assert_eq!(m.active_voices(Tag::StickyWild), 2);
    assert_eq!(m.next_sample(), expected(0x80, 2, 1));
}
#[test]
fn sticky_rate_is_independent_from_vs_rate_and_unrelated_effects_remain_queued() {
    let data = [0x80; 32];
    let mut m = mixer(&data);
    m.volume = 100;
    m.cue(Cue::Vs);
    m.cue(Cue::StickyWild);
    m.cue(Cue::Stop);
    assert_eq!(m.active_voices(Tag::StickyWild), 1);
    assert_eq!(m.active_voices(Tag::Effect), 2);
    assert_eq!(
        m.next_sample(),
        (32124 * 200 / 1000 + 32124 * 150 / 1000 + 32124 * 115 / 1000) as i16
    );
    m.cue(Cue::StickyWild);
    assert_eq!(m.active_voices(Tag::StickyWild), 1);
}
#[test]
fn missing_invalid_muted_clips_do_not_fallback_or_raise_global_controls() {
    let data = [0x80; 32];
    for clip in [
        None,
        Some(Clip {
            offset: usize::MAX,
            samples: 1,
        }),
        Some(Clip {
            offset: 0,
            samples: 0,
        }),
    ] {
        let mut m = mixer(&data);
        m.set_extras(ExtraClips {
            sticky_wild: clip,
            ..ExtraClips::NONE
        });
        m.cue(Cue::StickyWild);
        assert_eq!(m.active_voices(Tag::StickyWild), 0);
        assert_eq!(m.next_sample(), 0);
        assert_eq!(m.volume, 1);
    }
    for sound in [false, true] {
        let mut m = mixer(&data);
        m.sound = sound;
        if sound {
            m.volume = 0;
        }
        m.cue(Cue::StickyWild);
        for _ in 0..33 {
            assert_eq!(m.next_sample(), 0);
        }
        m.sound = true;
        m.volume = 1;
        assert_eq!(m.next_sample(), 0);
    }
}
#[test]
fn one_public_presentation_cue_preserves_outcomes_credits_and_existing_queue_order() {
    let mut game = Game::new(377);
    game.emit_cue(Cue::Stop);
    let before = (game.rng, game.credits, game.grid, game.sticky, game.spins);
    game.emit_cue(Cue::StickyWild);
    game.emit_cue(Cue::Win);
    assert_eq!(game.take_cue(), Some(Cue::Stop));
    assert_eq!(game.take_cue(), Some(Cue::StickyWild));
    assert_eq!(game.take_cue(), Some(Cue::Win));
    assert_eq!(game.take_cue(), None);
    assert_eq!(game.cue_overflows, 0);
    assert_eq!(
        (game.rng, game.credits, game.grid, game.sticky, game.spins),
        before
    );
}
#[path = "../firmware/src/extra_audio.rs"]
mod extra_audio;
#[test]
fn installed_original_sticky_clip_is_bounded_and_the_complete_playback_keeps_the_one_percent_ceiling()
 {
    let packed = include_bytes!("../assets/wanted-assets.bin");
    let clip = extra_audio::EXTRA_CLIPS.sticky_wild.unwrap();
    let tail = include_bytes!("../assets/extra-audio.bin");
    let tail_start = extra_audio::EXTRA_CLIPS.rumble.unwrap().offset;
    assert_eq!((clip.offset - tail_start, clip.samples), (695518, 13936));
    assert_eq!(
        &packed[clip.offset..clip.offset + clip.samples],
        &tail[695518..695518 + 13936]
    );
    assert!(clip.offset + clip.samples <= packed.len());
    let mut m = Mixer::new(packed, wanted_round::assets::AUDIO);
    m.music_on = false;
    m.volume = 1;
    m.set_extras(extra_audio::EXTRA_CLIPS);
    m.cue(Cue::StickyWild);
    for code in &packed[clip.offset..clip.offset + clip.samples] {
        assert_eq!(m.next_sample(), expected(*code, 1, 1));
    }
    assert_eq!(m.next_sample(), 0);
    assert_eq!(m.volume, 1);
}

#[test]
fn native_batch_emits_one_immediate_action_before_the_separate_visual_delay() {
    let mut app = wanted_round::app::App::new(722);
    app.game.mode = wanted_round::game::Mode::Train;
    app.game.sticky = (1 << 25) - 1;
    app.advance_effects(0.001).unwrap();
    assert_eq!(app.sticky_clocks.draw_mask(), 0);
    assert_eq!(
        app.game.take_cue(),
        Some(wanted_round::game::Cue::StickyWild)
    );
    assert_eq!(
        app.game.take_cue(),
        None,
        "25 simultaneous starts must not fill the16-entry queue"
    );
    for _ in 0..25 {
        app.advance_effects(0.03).unwrap();
    }
    assert_eq!(
        app.game.take_cue(),
        None,
        "paint/loop progress cannot retrigger the action"
    );
}
#[test]
fn native_resume_preserves_quiet_settings_without_replaying_sticky_start_actions() {
    let mut app = wanted_round::app::App::new(483);
    app.game.mode = wanted_round::game::Mode::Train;
    app.game.sticky = 1;
    app.volume = 1;
    app.advance_effects(0.025).unwrap();
    assert_eq!(
        app.game.take_cue(),
        Some(wanted_round::game::Cue::StickyWild)
    );
    let mut restored = wanted_round::save::decode(&wanted_round::save::encode(&app), 4000).unwrap();
    restored.advance_effects(0.03).unwrap();
    assert_eq!(restored.game.take_cue(), None);
    assert_eq!(restored.volume, 1);
}

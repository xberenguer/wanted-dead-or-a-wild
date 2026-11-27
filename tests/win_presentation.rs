use wanted_round::win_presentation::*;
fn word(b: &[u8], at: &mut usize) -> u16 {
    let v = u16::from_le_bytes(b[*at..*at + 2].try_into().unwrap());
    *at += 2;
    v
}
fn dword(b: &[u8], at: &mut usize) -> u32 {
    let v = u32::from_le_bytes(b[*at..*at + 4].try_into().unwrap());
    *at += 4;
    v
}
fn double(b: &[u8], at: &mut usize) -> f64 {
    let v = f64::from_le_bytes(b[*at..*at + 8].try_into().unwrap());
    *at += 8;
    v
}
#[test]
fn tile_clock_matches_literal_symbol_queue_and_animator_cadence() {
    let b = include_bytes!("fixtures/winfx/tile-clocks.bin");
    let mut at = 0;
    assert_eq!(dword(b, &mut at), 6);
    for case in 0..6 {
        let frames = word(b, &mut at);
        let fps = word(b, &mut at);
        let looping = b[at] != 0;
        at += 2;
        let n = word(b, &mut at);
        let delay = double(b, &mut at);
        let mut c = TileClock::new(frames, fps, looping, delay).unwrap();
        for sample in 0..n {
            let delta = double(b, &mut at);
            let frame = i16::from_le_bytes(b[at..at + 2].try_into().unwrap());
            at += 2;
            let active = b[at] != 0;
            at += 2;
            let loops = dword(b, &mut at);
            c.advance(delta).unwrap();
            assert_eq!(
                c.frame().map(|f| f as i16).unwrap_or(-1),
                frame,
                "case{case} sample{sample}"
            );
            assert_eq!(c.active(), active);
            assert_eq!(c.loops(), loops);
            // Exact native accumulator restore must preserve subsequent frame choices.
            c = TileClock::restore(c.snapshot()).unwrap();
        }
    }
    assert_eq!(at, b.len());
}
#[test]
fn ordinary_turbo_flash_matches_original_nt_update_at_four_cadences() {
    let b = include_bytes!("fixtures/winfx/flash-clocks.bin");
    let mut at = 0;
    assert_eq!(dword(b, &mut at), 4);
    for case in 0..4 {
        let rgb = core::array::from_fn(|_| double(b, &mut at));
        let scale = core::array::from_fn(|_| double(b, &mut at));
        let n = dword(b, &mut at);
        let mut f = FlashState::new(rgb, scale).unwrap();
        for sample in 0..n {
            let dt = double(b, &mut at);
            let expected_rgb: [f64; 3] = core::array::from_fn(|_| double(b, &mut at));
            let expected_scale: [f64; 2] = core::array::from_fn(|_| double(b, &mut at));
            let active = b[at] != 0;
            at += 8;
            f.advance(dt).unwrap();
            for (a, b) in f.rgb().into_iter().zip(expected_rgb) {
                assert!(
                    (a - b).abs() < 1e-12,
                    "rgb case{case} sample{sample}: {a} vs {b}"
                );
            }
            for (a, b) in f.scale().into_iter().zip(expected_scale) {
                assert!(
                    (a - b).abs() < 1e-12,
                    "scale case{case} sample{sample}: {a} vs {b}"
                );
            }
            assert_eq!(f.active(), active, "active case{case} sample{sample}");
        }
    }
    assert_eq!(at, b.len());
}
#[test]
fn future_gate_and_reveal_completion_are_independent_and_end_is_once() {
    let mut line = LineLifecycle::default();
    line.completion_gate();
    assert!(line.gate_ready());
    assert!(!line.revealed());
    assert!(!line.request_end().begin_erase);
    assert!(!line.erasing());
    assert!(line.start_effects_complete(false).begin_erase);
    assert!(line.erasing());
    assert!(!line.request_end().begin_erase);
    assert!(line.end_effects_complete().remove_instances);
    assert!(line.removed());
    assert!(!line.end_effects_complete().remove_instances);
    assert_eq!(LineLifecycle::restore(line.snapshot()).unwrap(), line);
    assert!(LineLifecycle::restore(16).is_none());
    assert!(LineLifecycle::restore(8).is_none());
    assert!(LineLifecycle::restore(255).is_none());
}
#[test]
fn natural_line_gate_resolves_at_reveal_not_at_an_arbitrary_award_age() {
    let mut line = LineLifecycle::default();
    assert!(!line.gate_ready());
    line.start_effects_complete(true);
    assert!(line.gate_ready());
    assert!(line.request_end().begin_erase);
    let cfg = LineVariant::Normal.config();
    assert_eq!(cfg.completion_override, Some(0.1));
    assert!((cfg.reveal_bound() - 0.4).abs() < 1e-12);
    assert!((cfg.erase_bound() - 0.4).abs() < 1e-12);
    let cfg = LineVariant::TurboResult.config();
    assert_eq!(cfg.start_gate_bound(), 0.1);
    assert_eq!(cfg.reveal_bound(), 0.2);
    assert_eq!(cfg.erase_bound(), 0.2);
    let cfg = LineVariant::ManualIdle.config();
    assert_eq!(cfg.completion_override, None);
    assert!((cfg.start_gate_bound() - 0.45).abs() < 1e-12);
}
#[test]
fn ordinary_showwin_dispatches_end_then_completes_while_idle_waits() {
    for idle in [false, true] {
        let mut s = ShowWinGate::new(3, idle, false);
        assert_eq!(s.complete_start(0), ShowEffects::default());
        let e = s.complete_start(1);
        assert!(e.dispatch_end);
        assert_eq!(e.presentation_complete, !idle);
        assert!(!s.poll().presentation_complete);
        assert!(!s.complete_end(0).presentation_complete);
        let e = s.complete_end(1);
        assert_eq!(e.presentation_complete, idle);
        assert!(s.complete());
        assert_eq!(s.poll(), ShowEffects::default());
    }
    let mut none = ShowWinGate::new(0, false, false);
    assert_eq!(
        none.poll(),
        ShowEffects {
            dispatch_end: false,
            presentation_complete: true
        }
    );
    let mut suppress = ShowWinGate::new(1, true, true);
    assert_eq!(
        suppress.complete_start(0),
        ShowEffects {
            dispatch_end: false,
            presentation_complete: true
        }
    );
}
#[test]
fn frame_selection_and_inputs_cannot_restart_or_corrupt_a_clip() {
    assert!(TileClock::regular(6, 5, false).is_none());
    assert!(TileClock::regular(0, 0, false).is_none());
    let mut c = TileClock::regular(6, 0, false).unwrap();
    assert_eq!(c.frame(), None);
    c.advance(0.).unwrap();
    assert_eq!(c.frame(), Some(0));
    c.advance(1.2).unwrap();
    assert!(!c.active());
    assert_eq!(c.frame(), None);
    assert!(!c.advance(0.1).unwrap());
    assert!(c.advance(f64::NAN).is_err());
    let mut state = TileClock::sticky(false).snapshot();
    state.frames = 0;
    assert!(TileClock::restore(state).is_err());
    let f = FlashState::new([0.3; 3], [1.; 2]).unwrap();
    assert_eq!(f.rgb(), [0.3; 3]);
    assert_eq!(FlashState::PRESENTATION_GATE_SECONDS, 0.1);
}

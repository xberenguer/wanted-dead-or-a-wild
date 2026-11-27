#[path = "../src/win_sequence.rs"]
mod s;
use s::*;
fn ctx(mode: Mode, mult: bool) -> Context {
    Context {
        mode,
        turbo: false,
        super_turbo: false,
        any_win_multipliers: mult,
    }
}
fn start_wins(seq: &mut Sequence) -> Vec<Command> {
    let mut out = Vec::new();
    loop {
        match seq.next_command() {
            Some(
                c @ Command::Show {
                    phase: Phase::Wins, ..
                },
            ) => {
                out.push(c);
                return out;
            }
            Some(Command::Show { token, .. }) | Some(Command::After { token, .. }) => {
                seq.resolve(token).unwrap()
            }
            Some(_) => {}
            None => panic!("unexpected blocked setup"),
        }
    }
}
fn token(c: Command) -> Token {
    match c {
        Command::Show { token, .. } | Command::After { token, .. } => token,
        _ => panic!(),
    }
}
fn finish_ordinary(seq: &mut Sequence) {
    for _ in 0..30 {
        match seq.next_command() {
            Some(Command::Show { token, .. }) | Some(Command::After { token, .. }) => {
                seq.resolve(token).unwrap()
            }
            Some(Command::Complete) => return,
            Some(_) => {}
            None => panic!("unexpected unresolved gate"),
        }
    }
    panic!("no completion")
}
#[test]
fn summarized_source_order_and_join() {
    let mut q = Sequence::ordinary(7, ctx(Mode::Base, false), 2).unwrap();
    let a = start_wins(&mut q)[0];
    let b = q.next_command().unwrap();
    let total = q.next_command().unwrap();
    assert!(matches!(
        a,
        Command::Show {
            selection: Selection::Win(0),
            summary: SummaryBehavior::Individual,
            ..
        }
    ));
    assert!(matches!(
        b,
        Command::Show {
            selection: Selection::Win(1),
            summary: SummaryBehavior::Individual,
            ..
        }
    ));
    assert!(matches!(
        total,
        Command::Show {
            selection: Selection::Summary,
            summary: SummaryBehavior::Summary,
            ..
        }
    ));
    assert_eq!(q.next_command(), None);
    q.resolve(token(total)).unwrap();
    assert_eq!(q.next_command(), None);
    q.resolve(token(b)).unwrap();
    assert_eq!(q.next_command(), None);
    q.resolve(token(a)).unwrap();
    finish_ordinary(&mut q);
    assert!(q.finished());
    assert_eq!(q.next_command(), None);
}
#[test]
fn serial_source_starts_next_only_after_real_future() {
    let mut q = Sequence::ordinary(1, ctx(Mode::Base, true), 2).unwrap();
    let a = start_wins(&mut q)[0];
    assert_eq!(q.next_command(), None);
    q.resolve(token(a)).unwrap();
    let b = q.next_command().unwrap();
    assert!(matches!(
        b,
        Command::Show {
            selection: Selection::Win(1),
            summary: SummaryBehavior::None,
            ..
        }
    ));
    assert_eq!(q.next_command(), None);
    q.resolve(token(b)).unwrap();
    finish_ordinary(&mut q);
}
#[test]
fn init_is_parallel_and_zero_phases_require_future() {
    let mut q = Sequence::ordinary(2, ctx(Mode::Base, true), 2).unwrap();
    assert_eq!(q.next_command(), Some(Command::HalfColor { seconds: 0.25 }));
    let grid = q.next_command().unwrap();
    assert!(matches!(
        grid,
        Command::After {
            phase: Phase::GridInit,
            seconds: 0.,
            ..
        }
    ));
    assert_eq!(q.next_command(), None);
    q.resolve(token(grid)).unwrap();
    let a = q.next_command().unwrap();
    let b = q.next_command().unwrap();
    assert!(matches!(
        a,
        Command::Show {
            phase: Phase::Init,
            selection: Selection::Win(0),
            ..
        }
    ));
    assert!(matches!(
        b,
        Command::Show {
            phase: Phase::Init,
            selection: Selection::Win(1),
            ..
        }
    ));
    assert_eq!(q.next_command(), None);
    q.resolve(token(b)).unwrap();
    assert_eq!(q.next_command(), None);
    q.resolve(token(a)).unwrap();
    assert!(matches!(
        q.next_command(),
        Some(Command::Show {
            phase: Phase::Wins,
            ..
        })
    ));
}
#[test]
fn train_minimum_is_constructed_concurrently_not_trailing() {
    let mut q = Sequence::ordinary(3, ctx(Mode::Train, false), 1).unwrap();
    q.next_command();
    let minimum = q.next_command().unwrap();
    assert!(matches!(
        minimum,
        Command::After {
            phase: Phase::TrainMinimum,
            seconds: 0.25,
            ..
        }
    ));
    q.resolve(token(minimum)).unwrap();
    // It has already completed before any win actor finishes; no extra .25 timer.
    finish_ordinary(&mut q);
    assert!(q.finished());
    let mut empty = Sequence::ordinary(5, ctx(Mode::Train, false), 0).unwrap();
    empty.next_command();
    let m = empty.next_command().unwrap();
    assert_eq!(empty.next_command(), None);
    empty.resolve(token(m)).unwrap();
    assert_eq!(empty.next_command(), Some(Command::Complete));
}
#[test]
fn cancellation_does_not_fake_visual_tail_completion() {
    let mut q = Sequence::ordinary(4, ctx(Mode::Base, true), 2).unwrap();
    let a = start_wins(&mut q)[0];
    q.reveal_started(false, false);
    assert_eq!(
        q.next_command(),
        Some(Command::Cancelled {
            cleanup: Cleanup::AfterActivePresentations
        })
    );
    assert!(!q.finished());
    assert_eq!(q.next_command(), None);
    assert_eq!(q.resolve(token(a)), Err(Error::UnknownToken));
    let mut fast = ctx(Mode::Base, false);
    fast.super_turbo = true;
    let mut q = Sequence::ordinary(5, fast, 1).unwrap();
    q.reveal_started(false, true);
    assert_eq!(
        q.next_command(),
        Some(Command::Cancelled {
            cleanup: Cleanup::Immediate
        })
    );
}
#[test]
fn distinct_runs_reject_late_tokens_and_capacity_bounds() {
    let mut a = Sequence::ordinary(10, ctx(Mode::Base, false), 1).unwrap();
    a.next_command();
    let t = token(a.next_command().unwrap());
    let mut b = Sequence::ordinary(11, ctx(Mode::Base, false), 1).unwrap();
    b.next_command();
    b.next_command();
    assert_eq!(b.resolve(t), Err(Error::UnknownToken));
    assert!(matches!(
        Sequence::ordinary(0, ctx(Mode::Base, false), 16),
        Err(Error::TooManyWins)
    ));
}
#[test]
fn idle_uses_end_futures_real_initial_gate_and_gap() {
    let mut q = Sequence::idle(8, ctx(Mode::Base, false), 2, false, false).unwrap();
    let init = q.next_command().unwrap();
    assert!(matches!(
        init,
        Command::After {
            phase: Phase::IdleGridInit,
            seconds: 1.6,
            ..
        }
    ));
    q.resolve(token(init)).unwrap();
    let zero = q.next_command().unwrap();
    assert!(matches!(
        zero,
        Command::After {
            phase: Phase::IdleInit,
            seconds: 0.,
            ..
        }
    ));
    q.resolve(token(zero)).unwrap();
    let a = q.next_command().unwrap();
    assert!(matches!(
        a,
        Command::Show {
            phase: Phase::Idle,
            wait_for_end_effects: true,
            selection: Selection::Win(0),
            ..
        }
    ));
    assert_eq!(q.next_command(), None);
    q.resolve(token(a)).unwrap();
    let b = q.next_command().unwrap();
    q.resolve(token(b)).unwrap();
    let gap = q.next_command().unwrap();
    assert!(matches!(
        gap,
        Command::After {
            phase: Phase::IdleGap,
            seconds: 1.,
            ..
        }
    ));
    assert_eq!(q.next_command(), None);
    q.resolve(token(gap)).unwrap();
    assert!(matches!(
        q.next_command(),
        Some(Command::Show {
            selection: Selection::Win(0),
            ..
        })
    ));
    assert!(!q.finished());
    assert!(!Context::idle_allowed(true, false, true));
    assert!(!Context::idle_allowed(false, true, false));
    assert!(Context::idle_allowed(false, true, true));
}
#[test]
fn registration_filters_preserve_wild_and_super_reduced_factor() {
    assert!(ordinary_flash_eligible(true, false, false));
    assert!(!ordinary_flash_eligible(true, true, false));
    assert!(!ordinary_flash_eligible(true, false, true));
    let mut f = TextFilters {
        context: ctx(Mode::Base, false),
        autoplay: false,
        large_win: false,
        reduced_total_factor: 1.,
        multiplier_presentation: false,
        full_duel: false,
        idle: false,
    };
    assert_eq!(
        f.select(SummaryBehavior::None)
            .iter()
            .flatten()
            .map(|b| b.variant)
            .collect::<Vec<_>>(),
        vec![TextVariant::BaseManual]
    );
    assert!(
        f.select(SummaryBehavior::Individual)
            .iter()
            .all(Option::is_none)
    );
    f.context.super_turbo = true;
    f.large_win = true;
    f.reduced_total_factor = 19.;
    assert_eq!(
        f.select(SummaryBehavior::Summary)
            .iter()
            .flatten()
            .map(|b| b.variant)
            .collect::<Vec<_>>(),
        vec![TextVariant::SuperLow]
    );
    f.reduced_total_factor = 19.0001;
    assert!(
        f.select(SummaryBehavior::Summary)
            .iter()
            .all(Option::is_none)
    );
}

fn f64at(data: &[u8], p: &mut usize) -> f64 {
    let v = f64::from_le_bytes(data[*p..*p + 8].try_into().unwrap());
    *p += 8;
    v
}
#[test]
fn original_evaluated_text_constructor_goldens() {
    let bytes = include_bytes!("fixtures/win_sequence/text-configs.bin");
    assert_eq!(&bytes[..8], b"WTXC\x01\0\0\0");
    let mut p = 8;
    use TextVariant::*;
    for v in [
        BaseManual,
        SuperLow,
        BaseAutoplayNormal,
        BaseAutoplayTurbo,
        TrainTurbo,
        TrainNormal,
        MultiplierNormal,
        MultiplierTurbo,
        IdleNormal,
        IdleTurbo,
        IdleSuper,
    ] {
        let b = v.binding();
        let off = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap());
        p += 4;
        assert_eq!(b.source_offset, off);
        assert_eq!(b.delay, f64at(bytes, &mut p));
        let gate = f64at(bytes, &mut p);
        if gate.is_nan() {
            assert_eq!(b.completion_override, None)
        } else {
            assert_eq!(b.completion_override, Some(gate))
        }
        assert_eq!(b.digits == Digits::Winline, bytes[p] == 1);
        p += 1;
        let count_kind = bytes[p];
        p += 1;
        let duration = f64at(bytes, &mut p);
        assert_eq!(
            b.countup,
            if count_kind == 1 {
                CountupStyle::MultiplyAdd(duration)
            } else {
                CountupStyle::Instant(duration)
            }
        );
        let kind = bytes[p];
        p += 1;
        let duration = f64at(bytes, &mut p);
        assert_eq!(
            b.multiplied_countup,
            if kind == 1 {
                CountupStyle::MultiplyAdd(duration)
            } else {
                CountupStyle::Instant(duration)
            }
        );
        assert_eq!(b.start_tween_duration, f64at(bytes, &mut p));
        assert_eq!(b.end_tween_delay, f64at(bytes, &mut p));
        assert_eq!(b.end_tween_duration, f64at(bytes, &mut p));
    }
    assert_eq!(p, bytes.len());
}
fn drain_phase(
    q: &mut Sequence,
    phase: Phase,
    events: &mut Vec<[u8; 4]>,
    tokens: &mut Vec<Token>,
    begun: &mut bool,
) -> bool {
    loop {
        match q.next_command() {
            Some(Command::Show {
                token,
                phase: p,
                selection,
                summary,
                ..
            }) if p == phase => {
                *begun = true;
                tokens.push(token);
                events.push([
                    1,
                    match selection {
                        Selection::Win(i) => i,
                        Selection::Summary => 255,
                    },
                    match summary {
                        SummaryBehavior::None => 0,
                        SummaryBehavior::Individual => 1,
                        SummaryBehavior::Summary => 2,
                    },
                    0,
                ]);
            }
            Some(_) if *begun => {
                events.push([3, 0, 0, 0]);
                return true;
            }
            Some(Command::Show { token, .. }) | Some(Command::After { token, .. }) => {
                q.resolve(token).unwrap()
            }
            Some(_) => {}
            None => return false,
        }
    }
}
#[test]
fn literal_original_sequence_future_traces() {
    let bytes = include_bytes!("fixtures/win_sequence/sequence-traces.bin");
    assert_eq!(&bytes[..8], b"WSEQ\x01\0\0\0");
    let mut p = 8;
    for case in 0..3 {
        let n = bytes[p] as usize;
        p += 1;
        let expected = bytes[p..p + 4 * n]
            .chunks_exact(4)
            .map(|b| <[u8; 4]>::try_from(b).unwrap())
            .collect::<Vec<_>>();
        p += 4 * n;
        let mut q = Sequence::ordinary(case, ctx(Mode::Base, case != 0), 2).unwrap();
        let phase = if case == 2 { Phase::Init } else { Phase::Wins };
        let mut actual = Vec::new();
        let mut tokens = Vec::new();
        let mut begun = false;
        drain_phase(&mut q, phase, &mut actual, &mut tokens, &mut begun);
        for e in expected.iter().filter(|e| e[0] == 2) {
            actual.push(*e);
            q.resolve(tokens[e[1] as usize]).unwrap();
            drain_phase(&mut q, phase, &mut actual, &mut tokens, &mut begun);
        }
        assert_eq!(actual, expected, "original sequence case {case}");
    }
    assert_eq!(p, bytes.len());
}

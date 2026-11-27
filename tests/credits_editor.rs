use wanted_round::credits::{Editor, Effect, INSERT, Identity, Input, Notice};
fn next_to(e: &mut Editor, focus: u8) {
    while e.focus() != focus {
        e.input(Input::Next, |_| panic!("navigation cannot fund"));
    }
}
#[test]
fn source_default_digit_places_wrap_and_leading_zero_visibility() {
    let mut e = Editor::new();
    let mut s = [0; 16];
    assert_eq!(e.focus(), 3);
    assert_eq!(e.amount_ascii(&mut s), "$0,000.00");
    for _ in 0..4 {
        e.input(Input::Next, |_| false);
    }
    assert_eq!(e.focus(), 7);
    assert_eq!(e.amount_ascii(&mut s), "$0.00");
    e.input(Input::Select, |_| panic!());
    assert_eq!(e.amount_minor(), 10);
    assert_eq!(e.amount_ascii(&mut s), "$0.10");
    for _ in 0..9 {
        e.input(Input::Select, |_| false);
    }
    assert_eq!(e.amount_minor(), 0);
    e.input(Input::HoldSelect, |_| false);
    assert_eq!(e.focus(), 6);
    e.input(Input::Select, |_| false);
    assert_eq!(e.amount_ascii(&mut s), "$1.00");
    next_to(&mut e, 0);
    assert_eq!(e.amount_ascii(&mut s), "$0,000,001.00");
    for _ in 0..12 {
        e.input(Input::HoldSelect, |_| false);
    }
    assert_eq!(e.focus(), 0);
    next_to(&mut e, 10);
    e.input(Input::HoldSelect, |_| false);
    assert_eq!(e.focus(), 8);
}
#[test]
fn insert_is_additive_once_consumes_event_and_rejections_stay_open() {
    let mut e = Editor::new();
    let mut calls = 0;
    next_to(&mut e, INSERT);
    let reply = e.input(Input::Select, |_| {
        calls += 1;
        true
    });
    assert!(reply.consumed);
    assert_eq!(calls, 0);
    assert_eq!(e.notice(), Notice::AboveZero);
    e.input(Input::HoldSelect, |_| false);
    e.input(Input::Select, |_| false);
    assert_eq!(e.amount_minor(), 1);
    next_to(&mut e, INSERT);
    let saved = e;
    e.input(Input::Select, |_| {
        calls += 1;
        false
    });
    assert!(e.is_open());
    assert_eq!(e.notice(), Notice::AdditionUnavailable);
    assert_eq!(e.amount_minor(), saved.amount_minor());
    let mut balance = 9123;
    let reply = e.input(Input::Select, |minor| {
        calls += 1;
        balance += minor;
        true
    });
    assert!(reply.consumed);
    assert_eq!(reply.effect, Effect::Inserted { amount_minor: 1 });
    assert_eq!(balance, 9124);
    assert_eq!(calls, 2);
    for _ in 0..20 {
        assert!(
            !e.input(Input::Select, |_| panic!("closed editor cannot fund again"))
                .consumed
        );
    }
    assert_eq!(balance, 9124);
}
#[test]
fn highest_amount_and_cancel_never_touch_balance() {
    let mut e = Editor::new();
    next_to(&mut e, 0);
    for digit in 0..9 {
        next_to(&mut e, digit);
        for _ in 0..9 {
            e.input(Input::Select, |_| panic!());
        }
    }
    assert_eq!(e.amount_minor(), 999999999);
    let mut out = [0; 16];
    assert_eq!(e.amount_ascii(&mut out), "$9,999,999.99");
    let reply = e.input(Input::HoldNext, |_| panic!());
    assert_eq!(reply.effect, Effect::Cancelled);
    assert!(!e.is_open());
    let mut e = Editor::new();
    next_to(&mut e, 10);
    assert_eq!(
        e.input(Input::Select, |_| panic!()).effect,
        Effect::Cancelled
    );
}
#[test]
fn identity_is_stable_while_editing_changes_on_open_and_has_no_rng_input() {
    let a = Identity::open(
        12345,
        1,
        250,
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4],
    );
    let mut e = Editor::new();
    for _ in 0..100 {
        e.input(Input::Select, |_| false);
        e.input(Input::Next, |_| false);
    }
    assert_eq!(
        a,
        Identity::open(
            12345,
            1,
            250,
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4]
        )
    );
    assert_ne!(
        a.code,
        Identity::open(
            12345,
            a.sequence,
            250,
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4]
        )
        .code
    );
    assert!((b'1'..=b'9').contains(&a.code[0]));
    assert!(a.code.iter().all(u8::is_ascii_digit));
}

#[test]
fn exact_current_public_source_40_cases_7529_snapshots() {
    use wanted_round::credits::Cue;
    let mut editor = Editor::new();
    let mut case = usize::MAX;
    let (mut balance, mut revision, mut last_added) = (0u64, 0u32, 1_000_000u32);
    let mut rows = 0;
    for line in include_str!("fixtures/credits/phoenix-6de826e.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 15);
        let c: usize = f[0].parse().unwrap();
        let event = f[2].as_bytes()[0];
        let mask: u32 = f[14].parse().unwrap();
        let mut cue = Cue::None;
        if c != case {
            case = c;
            editor = Editor::new();
            balance = f[8].parse().unwrap();
            revision = 0;
            last_added = 1_000_000;
            let symbols: Vec<_> = (0..15).map(|i| ((i + c) % 10) as u8).collect();
            let id = Identity::open(12345 + c as u32 * 1000, 1, 250 + c as u32, &symbols);
            assert_eq!(core::str::from_utf8(&id.code).unwrap(), f[13]);
            assert_eq!(event, b'O');
        } else if event != b'G' {
            let input = match event {
                b'S' => Input::Select,
                b'N' => Input::Next,
                b'L' => Input::HoldSelect,
                b'H' => Input::HoldNext,
                _ => panic!("event"),
            };
            let reply = editor.input(input, |amount| {
                if mask != 0 || u64::from(amount) > 1_000_000_000_000_000 - balance {
                    return false;
                }
                balance += u64::from(amount);
                revision += 1;
                last_added = amount;
                true
            });
            assert!(reply.consumed);
            cue = reply.cue;
        }
        assert_eq!(
            editor.amount_minor(),
            f[3].parse::<u32>().unwrap(),
            "{case}/{rows} amount"
        );
        assert_eq!(
            editor.focus(),
            f[4].parse::<u8>().unwrap(),
            "{case}/{rows} focus"
        );
        assert_eq!(
            u8::from(editor.is_open()),
            f[5].parse::<u8>().unwrap(),
            "{case}/{rows} open"
        );
        let notice = match editor.notice() {
            Notice::None => 0,
            Notice::AboveZero => 1,
            Notice::AdditionUnavailable => 2,
        };
        assert_eq!(notice, f[6].parse::<u8>().unwrap(), "{case}/{rows} notice");
        let actual_cue = match cue {
            Cue::None => "-",
            Cue::Button => "B",
            Cue::Selection => "S",
            Cue::CashIn => "C",
        };
        assert_eq!(actual_cue, f[7], "{case}/{rows} cue");
        assert_eq!(balance, f[8].parse::<u64>().unwrap());
        assert_eq!(revision, f[9].parse::<u32>().unwrap());
        assert_eq!(last_added, f[10].parse::<u32>().unwrap());
        let mut text = [0; 16];
        assert_eq!(
            editor.amount_ascii(&mut text),
            f[11],
            "{case}/{rows} digits"
        );
        let mut words = [0; 128];
        assert_eq!(
            editor.amount_words(&mut words),
            f[12],
            "{case}/{rows} words"
        );
        rows += 1;
    }
    assert_eq!((case, rows), (39, 7529));
}

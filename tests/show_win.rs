use wanted_round::show_win::{Actor, Callback, Event, Future, Invocation, Phase, Summary};

fn phase(n: u8) -> Phase {
    [
        Phase::Reveal,
        Phase::React,
        Phase::GridInit,
        Phase::Init,
        Phase::Wins,
        Phase::Exit,
        Phase::GridExit,
        Phase::IdleGridInit,
        Phase::IdleInit,
        Phase::Idle,
        Phase::IdleExit,
        Phase::IdleGridExit,
        Phase::Special,
        Phase::Lock,
    ][n as usize]
}
fn futures(pattern: u8) -> ([Future; 3], [Future; 3]) {
    use Future::*;
    match pattern {
        1 => ([Ready; 3], [Ready; 3]),
        2 => ([Null, Ready, Pending], [Null, Pending, Ready]),
        3 => ([Null; 3], [Pending; 3]),
        5 => ([Pending; 3], [Null, Pending, Ready]),
        6 => ([Pending; 3], [Null; 3]),
        _ => ([Pending; 3], [Pending; 3]),
    }
}
fn ids(p: &Invocation<3>) -> String {
    (0..3)
        .filter_map(|i| p.result_actor(i))
        .map(|a| a.0.to_string())
        .collect::<Vec<_>>()
        .join(",")
}
struct Driver {
    parent: Invocation<3>,
    start: [Option<Callback>; 3],
    end: [Option<Callback>; 3],
    starts: [Future; 3],
    ends: [Future; 3],
    pattern: u8,
    child: bool,
}
impl Driver {
    fn new(p: u8, summary: u8, suppress: bool, pattern: u8, stick: bool, child: bool) -> Self {
        let actors = [
            Actor(10),
            Actor(11),
            Actor(if pattern == 5 { 10 } else { 12 }),
        ];
        let actors = if child || pattern == 4 || p < 2 {
            &actors[..0]
        } else {
            &actors[..]
        };
        let (starts, ends) = futures(pattern);
        Self {
            parent: Invocation::new(
                if child { 2 } else { 1 },
                phase(p),
                [Summary::None, Summary::Individual, Summary::Summary][summary as usize],
                suppress,
                stick,
                actors,
            )
            .unwrap(),
            start: [None; 3],
            end: [None; 3],
            starts,
            ends,
            pattern,
            child,
        }
    }
    fn drain(&mut self, log: &mut Vec<String>, p: u8, summary: u8, suppress: bool) {
        let name = if self.child { "child" } else { "parent" };
        while let Some(event) = self.parent.next_event() {
            let value = match event {
                Event::Stick => "stick".to_string(),
                Event::PresentWin { summary } => format!("present|{}", u8::from(summary)),
                Event::Start {
                    actor,
                    callback,
                    whole_grid,
                    symbol_publications,
                } => {
                    let i = callback.index();
                    let mask = if whole_grid {
                        "1111111111111111111111111"
                    } else {
                        "1111100000000000000000000"
                    };
                    log.push(format!(
                        "{name}:start|{}|{mask}|{}|{}",
                        actor.0,
                        if whole_grid { "-" } else { "3" },
                        u8::from(symbol_publications)
                    ));
                    if self.pattern == 6 && i == 1 {
                        self.parent.start_ready(self.start[0].unwrap()).unwrap();
                    }
                    self.parent.start_return(callback, self.starts[i]).unwrap();
                    self.start[i] = Some(callback);
                    continue;
                }
                Event::HideSymbols => "hide".to_string(),
                Event::ShowLine => "line".to_string(),
                Event::End { actor, callback } => {
                    let i = callback.index();
                    self.parent.end_return(callback, self.ends[i]).unwrap();
                    self.end[i] = Some(callback);
                    format!("end|{}", actor.0)
                }
                Event::Signal => format!("signal|{}", ids(&self.parent)),
                Event::ShowSymbols => "show".to_string(),
                Event::Returned => {
                    self.parent.begin_observe().unwrap();
                    "returned".to_string()
                }
                Event::Complete => {
                    log.push(format!("{name}:complete|{}", ids(&self.parent)));
                    if self.pattern == 7 && !self.child {
                        let mut child = Self::new(p, summary, suppress, 4, true, true);
                        child.drain(log, p, summary, suppress);
                        assert!(child.parent.completed());
                    }
                    continue;
                }
            };
            log.push(format!("{name}:{value}"));
        }
    }
}
#[test]
fn original_show_win_parent_futures_and_reentrant_return_boundaries_match_every_trace() {
    let fixture = include_str!("fixtures/show_win/expected.txt");
    let mut cases = 0;
    let mut observations = 0;
    for case in fixture.split("case|").skip(1) {
        let (header, expected) = case.split_once('\n').unwrap();
        let n: Vec<u8> = header.split(',').map(|v| v.parse().unwrap()).collect();
        let (p, summary, suppress, pattern, stick) = (n[0], n[1], n[2] != 0, n[3], n[4] != 0);
        let mut driver = Driver::new(p, summary, suppress, pattern, stick, false);
        let mut log = Vec::new();
        driver.drain(&mut log, p, summary, suppress);
        for action in ["s2", "s0", "s1", "e1", "e2", "e0", "s0", "e0"] {
            let i = (action.as_bytes()[1] - b'0') as usize;
            if action.starts_with('s') {
                if let Some(c) = driver.start[i].filter(|_| driver.starts[i] != Future::Null) {
                    driver.parent.start_ready(c).unwrap();
                }
            } else if let Some(c) = driver.end[i].filter(|_| driver.ends[i] != Future::Null) {
                driver.parent.end_ready(c).unwrap();
            }
            driver.drain(&mut log, p, summary, suppress);
            log.push(format!("parent:action|{action}"));
        }
        assert_eq!(log.join("\n") + "\n", expected, "{header}");
        assert!(driver.parent.completed());
        assert!(driver.parent.returned());
        assert!(driver.parent.signalled());
        assert!(driver.parent.next_event().is_none());
        observations += log.len();
        cases += 1;
    }
    assert_eq!((cases, observations), (672, 11104));
}

#[test]
fn callback_generations_and_call_boundaries_reject_unrelated_futures_without_completing() {
    let mut p =
        Invocation::<3>::new(91, Phase::Idle, Summary::None, false, false, &[Actor(100)]).unwrap();
    assert!(p.begin_observe().is_err());
    let Some(Event::Start {
        callback: start, ..
    }) = p.next_event()
    else {
        panic!()
    };
    assert!(p.next_event().is_none());
    assert!(p.start_ready(start).is_err());
    assert!(p.end_return(start, Future::Ready).is_err());
    p.start_return(start, Future::Pending).unwrap();
    assert!(p.start_return(start, Future::Ready).is_err());
    assert_eq!(p.next_event(), Some(Event::HideSymbols));
    assert_eq!(p.next_event(), Some(Event::Returned));
    p.begin_observe().unwrap();
    assert!(p.begin_observe().is_err());
    let mut other =
        Invocation::<3>::new(92, Phase::Idle, Summary::None, false, false, &[Actor(100)]).unwrap();
    let Some(Event::Start {
        callback: wrong, ..
    }) = other.next_event()
    else {
        panic!()
    };
    assert!(p.start_ready(wrong).is_err());
    assert!(!p.signalled());
    assert!(p.next_event().is_none());
    assert!(p.start_ready(start).unwrap());
    assert!(!p.start_ready(start).unwrap());
    let Some(Event::End { callback: end, .. }) = p.next_event() else {
        panic!()
    };
    assert!(p.start_ready(end).is_err());
    assert!(p.end_ready(end).is_err());
    p.end_return(end, Future::Null).unwrap();
    assert!(p.end_ready(end).is_err());
    assert_eq!(p.next_event(), Some(Event::Signal));
    assert_eq!(p.next_event(), Some(Event::Complete));
    assert_eq!(p.next_event(), Some(Event::ShowSymbols));
    assert!(p.next_event().is_none());
    assert_eq!(p.result_actor(0), Some(Actor(100)));
    assert_eq!(p.result_actor(1), None);
}

#[test]
fn source_phase_mapping_and_explicit_capacity_admission_do_not_guess_timer_or_actor_futures() {
    assert!(Invocation::<0>::new(0, Phase::Wins, Summary::None, false, false, &[]).is_err());
    assert!(Invocation::<129>::new(0, Phase::Wins, Summary::None, false, false, &[]).is_err());
    assert!(
        Invocation::<1>::new(
            0,
            Phase::Wins,
            Summary::None,
            false,
            false,
            &[Actor(1), Actor(2)]
        )
        .is_err()
    );
    assert!(Phase::ordinary(wanted_round::win_sequence::Phase::TrainMinimum).is_none());
    assert!(Phase::ordinary(wanted_round::win_sequence::Phase::IdleGap).is_none());
    for p in [
        Phase::GridInit,
        Phase::GridExit,
        Phase::IdleGridInit,
        Phase::IdleGridExit,
    ] {
        assert!(p.whole_grid());
    }
    for p in [Phase::Init, Phase::Wins, Phase::Idle] {
        assert!(!p.whole_grid());
    }
}

#[test]
fn all_32_callback_bits_and_ordered_results_survive_reversed_completion() {
    let actors: Vec<_> = (0..32).map(|i| Actor(1000 + i)).collect();
    let mut p =
        Invocation::<32>::new(501, Phase::Wins, Summary::None, false, false, &actors).unwrap();
    assert_eq!(p.next_event(), Some(Event::PresentWin { summary: false }));
    let mut callbacks = Vec::new();
    for &actor in &actors {
        let Some(Event::Start {
            actor: got,
            callback,
            ..
        }) = p.next_event()
        else {
            panic!()
        };
        assert_eq!(got, actor);
        p.start_return(callback, Future::Pending).unwrap();
        callbacks.push(callback);
    }
    assert_eq!(p.next_event(), Some(Event::HideSymbols));
    assert_eq!(p.next_event(), Some(Event::ShowLine));
    assert_eq!(p.next_event(), Some(Event::Returned));
    p.begin_observe().unwrap();
    for &c in callbacks.iter().rev() {
        p.start_ready(c).unwrap();
    }
    for &actor in &actors {
        let Some(Event::End {
            actor: got,
            callback,
        }) = p.next_event()
        else {
            panic!()
        };
        assert_eq!(got, actor);
        p.end_return(callback, Future::Ready).unwrap();
    }
    assert_eq!(p.next_event(), Some(Event::Signal));
    assert_eq!(p.next_event(), Some(Event::Complete));
    assert_eq!(p.next_event(), Some(Event::ShowSymbols));
    assert!(p.next_event().is_none());
    for (i, &actor) in actors.iter().enumerate() {
        assert_eq!(p.result_actor(i), Some(actor));
    }
    assert_eq!(p.result_actor(32), None);
    assert!(
        Invocation::<1>::new(0, Phase::Reveal, Summary::None, false, false, &[Actor(1)]).is_err()
    );
}

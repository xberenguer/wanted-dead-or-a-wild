use wanted_round::tile_animation::*;
#[derive(Clone)]
struct Surface {
    tiles: [Option<Tile>; 2],
    widths: [Option<f64>; 2],
    heights: [Option<f64>; 2],
}
impl Material for Surface {
    fn targets(&self) -> usize {
        2
    }
    fn diffuse(&self, t: u8) -> Option<Tile> {
        self.tiles[t as usize]
    }
    fn width(&self, t: u8) -> Option<f64> {
        self.widths[t as usize]
    }
    fn height(&self, t: u8) -> Option<f64> {
        self.heights[t as usize]
    }
    fn set_diffuse(&mut self, t: u8, v: Option<Tile>) {
        self.tiles[t as usize] = v
    }
    fn set_width(&mut self, t: u8, v: Option<f64>) {
        self.widths[t as usize] = v
    }
    fn set_height(&mut self, t: u8, v: Option<f64>) {
        self.heights[t as usize] = v
    }
}
fn frames(variant: usize) -> [Vec<Option<Tile>>; 5] {
    core::array::from_fn(|i| {
        let count = [42 - variant % 2, 25, 9, 4, 3][i];
        (0..count)
            .map(|n| {
                if variant % 2 == 1 && i == 2 && n == 3 {
                    None
                } else {
                    Some(Tile((100 + i * 100 + n) as u32))
                }
            })
            .collect()
    })
}
fn animations(variant: usize, frames: &[Vec<Option<Tile>>; 5]) -> [Animation<'_>; 5] {
    core::array::from_fn(|i| Animation {
        frames: &frames[i],
        width: (71 + i * 13) as f64,
        height: (62 + i * 9) as f64,
        fps: [35., 30., 25., 40., 15.][i],
        looping: i == 1 || i == 4,
        start: if i == 2 {
            2
        } else if i == 3 {
            1
        } else {
            0
        },
        end: if i == 2 {
            Some(6)
        } else if i == 4 {
            Some(1)
        } else {
            None
        },
        reset: match i {
            2 => Some(Reset::Last),
            3 => Some(Reset::Frame(1)),
            4 => Some(Reset::First),
            _ => None,
        },
        target: u8::from(variant % 2 == 1 && i == 3),
    })
}
fn float(v: Option<f64>) -> String {
    v.map_or_else(|| "-".into(), |v| format!("{:016x}", v.to_bits()))
}
fn optional<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "-".into(), |v| v.to_string())
}
fn tile(t: Option<Tile>) -> String {
    optional(t.map(|t| t.0))
}
fn future(f: Option<Future>) -> String {
    match f {
        None => "-".into(),
        Some(Future::Silent) => "s".into(),
        Some(Future::Observed(t)) => t.to_string(),
    }
}
fn snapshot<const C: usize>(a: &Animator<C>, configs: &[Animation<'_>], m: &Surface) -> String {
    let s = a.snapshot();
    let mut out = vec![
        optional(s.animation),
        optional(s.transition.map(|t| t.0)),
        optional(s.transition.and_then(|t| t.1)),
        s.current.to_string(),
        s.start.to_string(),
        s.end.to_string(),
        optional(s.end_override),
        tile(s.original),
        tile(s.reset),
        float(s.width_before),
        float(s.height_before),
        float(Some(s.time)),
        float(Some(s.duration)),
        s.loops.to_string(),
        future(s.play),
        future(s.stop),
    ];
    for i in 0..2 {
        out.extend([tile(m.tiles[i]), float(m.widths[i]), float(m.heights[i])])
    }
    out.push(
        configs
            .iter()
            .enumerate()
            .fold(0u32, |v, (i, c)| v | u32::from(c.looping) << i)
            .to_string(),
    );
    out.push(tile(a.current_frame(configs)));
    out.join("/")
}
fn reset(n: i32) -> Option<Reset> {
    match n {
        -1 => None,
        0 => Some(Reset::Last),
        1 => Some(Reset::First),
        2 => Some(Reset::Current),
        3 => Some(Reset::Frame(1)),
        4 => Some(Reset::Original),
        5 => Some(Reset::Frame(-5)),
        6 => Some(Reset::Frame(99)),
        _ => panic!(),
    }
}
fn capture<const C: usize>(
    stage: &str,
    tag: Option<u32>,
    a: &Animator<C>,
    configs: &[Animation<'_>],
    m: &Surface,
    trace: &mut Vec<String>,
) {
    trace.push(format!(
        "{}|{}|{}",
        stage,
        optional(tag),
        snapshot(a, configs, m)
    ))
}
fn drain<const C: usize>(
    scope: Scope,
    a: &mut Animator<C>,
    configs: &mut [Animation<'_>],
    m: &mut Surface,
    trace: &mut Vec<String>,
) {
    while let Some(Event::Complete(tag)) = a.next_event(scope, configs, m).unwrap() {
        capture("enter", Some(tag), a, configs, m, trace);
        let commands: &[&str] = match tag {
            1001 => &["p,1,1,-1,-1,1002"],
            2001 => &["p,0,0,-1,-1,2002"],
            3001 => &["p,2,-1,-1,-1,3002"],
            5001 => &["s,0,-1,5002"],
            8001 => &["p,0,0,-1,-1,8002"],
            6001 => &["s,1,4,6002"],
            6002 => &["p,0,0,-1,-1,6003"],
            7001 => &["c", "p,0,0,-1,-1,7002"],
            9001 => &["p,2,-1,-1,-1,9002", "c"],
            9002 => &["p,0,0,-1,-1,9003"],
            10001 => &["u,0.03"],
            11001 => &["p,0,0,-1,-1,11002", "s,0,-1,11003"],
            _ => &[],
        };
        for command in commands {
            exec(command, a, configs, m, trace)
        }
        capture("leave", Some(tag), a, configs, m, trace)
    }
}
fn exec<const C: usize>(
    command: &str,
    a: &mut Animator<C>,
    configs: &mut [Animation<'_>],
    m: &mut Surface,
    trace: &mut Vec<String>,
) {
    let f: Vec<_> = command.split(',').collect();
    let n = |i: usize| f[i].parse::<i32>().unwrap();
    match f[0] {
        "p" => a
            .play(
                configs,
                n(1) as usize,
                match n(2) {
                    -1 => None,
                    v => Some(v != 0),
                },
                reset(n(3)),
                match n(4) {
                    -1 => None,
                    0 => Some(Transition::Immediate),
                    1 => Some(Transition::Frame(3)),
                    2 => Some(Transition::Last),
                    _ => panic!(),
                },
                Future::Observed(n(5) as u32),
                m,
            )
            .unwrap(),
        "u" => {
            if let Some(scope) = a.begin_update(f[1].parse().unwrap(), configs, m).unwrap() {
                drain(scope, a, configs, m, trace)
            }
        }
        "c" => {
            let scope = a.begin_cancel(configs, m).unwrap();
            drain(scope, a, configs, m, trace)
        }
        "s" => {
            if let Some(scope) = a
                .stop(
                    configs,
                    match n(1) {
                        0 => Stop::Default,
                        1 => Stop::Immediate,
                        2 => Stop::Frame(2),
                        3 => Stop::Last,
                        4 => Stop::Frame(99),
                        _ => panic!(),
                    },
                    reset(n(2)),
                    Future::Observed(n(3) as u32),
                )
                .unwrap()
            {
                drain(scope, a, configs, m, trace)
            }
        }
        _ => panic!("{command}"),
    }
}
#[test]
fn literal_tile_animator_materials_frames_callbacks_and_reentrancy_match() {
    let mut cases = 0;
    let mut samples = 0;
    let mut groups = include_str!("fixtures/symbol_animation/goldens.txt").split("case|");
    assert!(groups.next().unwrap().starts_with('#'));
    for group in groups {
        let (head, body) = group.split_once('\n').unwrap();
        let variant = head.split(',').next().unwrap().parse().unwrap();
        let frames = frames(variant);
        let mut configs = animations(variant, &frames);
        let mut m = Surface {
            tiles: [
                match variant % 3 {
                    0 => None,
                    1 => frames[0][0],
                    _ => Some(Tile(9000)),
                },
                Some(Tile(9001)),
            ],
            widths: [Some(57.), None],
            heights: [Some(63.), Some(97.)],
        };
        let mut a = Animator::<8>::new(&m).unwrap();
        let expected: Vec<_> = body.lines().filter(|l| !l.is_empty()).collect();
        let mut actual = Vec::new();
        capture("initial", None, &a, &configs, &m, &mut actual);
        for line in &expected {
            let command = line.split('|').next().unwrap();
            if matches!(command.as_bytes().first(), Some(b'p' | b'u' | b's' | b'c')) {
                exec(command, &mut a, &mut configs, &mut m, &mut actual);
                capture(command, None, &a, &configs, &m, &mut actual)
            }
        }
        assert_eq!(actual.len(), expected.len(), "case{head}");
        for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(a, b, "case{head} sample{i}")
        }
        samples += actual.len();
        cases += 1;
    }
    assert_eq!(cases, 252);
    assert_eq!(samples, 35220);
}
#[test]
fn shared_material_and_descriptor_writes_match_original_update_order() {
    let bytes = include_str!("fixtures/symbol_animation/shared-goldens.txt");
    let mut groups = bytes.split("case|");
    groups.next().unwrap();
    let mut cases = 0;
    let mut snapshots = 0;
    for group in groups {
        let (head, body) = group.split_once('\n').unwrap();
        let variant: usize = head.split(',').next().unwrap().parse().unwrap();
        let frames = frames(variant);
        let mut configs = animations(variant, &frames);
        let mut m = Surface {
            tiles: [Some(Tile(9000)), Some(Tile(9001))],
            widths: [Some(57.), None],
            heights: [Some(63.), Some(97.)],
        };
        let mut actors = [
            Animator::<8>::new(&m).unwrap(),
            Animator::<8>::new(&m).unwrap(),
        ];
        let expected: Vec<_> = body.lines().filter(|v| !v.is_empty()).collect();
        let both = |actors: &[Animator<8>; 2], configs: &[Animation<'_>], m: &Surface| {
            format!(
                "{}~{}",
                snapshot(&actors[0], configs, m),
                snapshot(&actors[1], configs, m)
            )
        };
        let mut actual = vec![format!("initial|{}", both(&actors, &configs, &m))];
        for line in &expected {
            let command = line.split('|').next().unwrap();
            if !matches!(command.as_bytes().first(), Some(b'0' | b'1')) {
                continue;
            }
            let f: Vec<_> = command.split(',').collect();
            let who = f[0].parse::<usize>().unwrap();
            let scope = match f[1] {
                "p" => {
                    actors[who]
                        .play(
                            &mut configs,
                            f[2].parse().unwrap(),
                            Some(f[3] == "1"),
                            None,
                            None,
                            Future::Observed(f[4].parse().unwrap()),
                            &mut m,
                        )
                        .unwrap();
                    None
                }
                "u" => actors[who]
                    .begin_update(f[2].parse().unwrap(), &configs, &mut m)
                    .unwrap(),
                "c" => Some(actors[who].begin_cancel(&configs, &mut m).unwrap()),
                "s" => actors[who]
                    .stop(
                        &mut configs,
                        Stop::Default,
                        None,
                        Future::Observed(f[2].parse().unwrap()),
                    )
                    .unwrap(),
                _ => panic!(),
            };
            if let Some(scope) = scope {
                while let Some(Event::Complete(tag)) =
                    actors[who].next_event(scope, &mut configs, &mut m).unwrap()
                {
                    actual.push(format!("event,{who},{tag}|{}", both(&actors, &configs, &m)))
                }
            }
            actual.push(format!("{command}|{}", both(&actors, &configs, &m)));
        }
        assert_eq!(actual.len(), expected.len(), "case{head}");
        for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(a, b, "case{head} sample{i}")
        }
        cases += 1;
        snapshots += actual.len();
    }
    assert_eq!(cases, 9);
    assert_eq!(snapshots, 102);
}
#[test]
fn bounds_fail_before_mutation_and_scoped_callbacks_cannot_be_crossed() {
    let frames = frames(0);
    let mut configs = animations(0, &frames);
    let mut m = Surface {
        tiles: [Some(Tile(9000)), None],
        widths: [Some(57.), None],
        heights: [Some(63.), None],
    };
    assert!(matches!(Animator::<0>::new(&m), Err(Error::Capacity)));
    let mut a = Animator::<1>::new(&m).unwrap();
    a.play(
        &mut configs,
        0,
        None,
        None,
        None,
        Future::Observed(1),
        &mut m,
    )
    .unwrap();
    let scope = a.begin_cancel(&configs, &mut m).unwrap();
    assert_eq!(
        a.next_event(scope, &mut configs, &mut m).unwrap(),
        Some(Event::Complete(1))
    );
    let before = snapshot(&a, &configs, &m);
    assert_eq!(a.begin_cancel(&configs, &mut m), Err(Error::Capacity));
    assert_eq!(a.begin_update(0.1, &configs, &mut m), Err(Error::Capacity));
    assert_eq!(snapshot(&a, &configs, &m), before);
    assert!(a.next_event(scope, &mut configs, &mut m).unwrap().is_none());
    assert_eq!(a.next_event(scope, &mut configs, &mut m), Err(Error::Scope));
    let before = snapshot(&a, &configs, &m);
    assert_eq!(
        a.begin_update(f64::NAN, &configs, &mut m),
        Err(Error::Input)
    );
    assert_eq!(a.begin_update(-0.1, &configs, &mut m), Err(Error::Input));
    assert_eq!(
        a.play(&mut configs, 99, None, None, None, Future::Silent, &mut m),
        Err(Error::Animation)
    );
    assert_eq!(
        a.play(
            &mut configs,
            0,
            None,
            None,
            Some(Transition::Immediate),
            Future::Silent,
            &mut m
        ),
        Err(Error::Animation)
    );
    assert_eq!(snapshot(&a, &configs, &m), before);
    let mut nested = Animator::<8>::new(&m).unwrap();
    nested
        .play(
            &mut configs,
            0,
            None,
            None,
            None,
            Future::Observed(2),
            &mut m,
        )
        .unwrap();
    let parent = nested.begin_cancel(&configs, &mut m).unwrap();
    assert_eq!(
        nested.next_event(parent, &mut configs, &mut m).unwrap(),
        Some(Event::Complete(2))
    );
    let child = nested
        .stop(&mut configs, Stop::Default, None, Future::Observed(3))
        .unwrap()
        .unwrap();
    assert_eq!(
        nested.next_event(parent, &mut configs, &mut m),
        Err(Error::Scope)
    );
    assert_eq!(
        nested.next_event(child, &mut configs, &mut m).unwrap(),
        Some(Event::Complete(3))
    );
    assert!(
        nested
            .next_event(child, &mut configs, &mut m)
            .unwrap()
            .is_none()
    );
    assert!(
        nested
            .next_event(parent, &mut configs, &mut m)
            .unwrap()
            .is_none()
    );
}

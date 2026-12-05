use wanted_round::{
    presentation_instances::*,
    presentation_timers::{Cursor, TimerPool},
    win_key::Key,
};
type Owner = Instances<64, 16, 32, 16, 192, 4, 16>;
fn key(k: u8) -> Key<192> {
    Key::native(Some(k + 1), 31, 3, 100, None, None, None).unwrap()
}
fn bits(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(v) if v.is_nan() => "nan".into(),
        Some(v) => format!("{:016x}", v.to_bits()),
    }
}
fn optional<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "-".into(), |v| v.to_string())
}
struct Context {
    handles: Vec<Handle>,
    timers: TimerPool<128, 4>,
    trace: Vec<String>,
    policy: u8,
    acted: bool,
}
fn snapshot(o: &Owner, c: &Context) -> String {
    let entries = c
        .handles
        .iter()
        .map(|&h| {
            let v = o.view(h).unwrap();
            vec![
                h.value().to_string(),
                v.reg.to_string(),
                v.win.0.to_string(),
                optional(v.phase),
                u8::from(v.gate_alive).to_string(),
                u8::from(v.gate).to_string(),
                u8::from(v.shown).to_string(),
                u8::from(v.complete).to_string(),
                u8::from(v.active).to_string(),
                u8::from(v.mapped).to_string(),
                bits(v.metrics.run),
                bits(v.metrics.max),
                bits(v.metrics.end),
                bits(Some(v.metrics.delay)),
            ]
            .join(":")
        })
        .collect::<Vec<_>>()
        .join(",");
    let regs = (0..4)
        .map(|r| {
            let mut ids = Vec::new();
            let mut after = 0;
            while let Some(h) = o.mapped_after(r, after).unwrap() {
                ids.push(h.value().to_string());
                after = h.value()
            }
            format!(
                "{}:{}:{}:{}",
                u8::from(o.config(r).unwrap().indefinite),
                bits(Some(o.max_duration(r).unwrap())),
                if ids.is_empty() {
                    "-".into()
                } else {
                    ids.join(",")
                },
                c.timers.live_bank(r).unwrap()
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    let mut active = Vec::new();
    let mut after = 0;
    while let Some(h) = o.active_after(after) {
        active.push(h.value().to_string());
        after = h.value()
    }
    format!(
        "{}#{regs}#{}",
        if entries.is_empty() {
            "-".into()
        } else {
            entries
        },
        if active.is_empty() {
            "-".into()
        } else {
            active.join(",")
        }
    )
}
fn capture(stage: &str, n: Option<u32>, o: &Owner, c: &mut Context) {
    c.trace
        .push(format!("{stage}|{}|{}", optional(n), snapshot(o, c)))
}
fn callback(kind: &str, h: Handle, o: &mut Owner, c: &mut Context) {
    capture(kind, Some(h.value()), o, c);
    let token = o.view(h).unwrap().win.0;
    if c.acted || token != 1001 {
        return;
    }
    let ops: &[&str] = match (c.policy, kind) {
        (1, "complete") => &["n,0,0,2001,9"],
        (2, "complete") => &["n,0,1,2001,9"],
        (3, "complete") => &["x,0", "n,0,2,2001,9"],
        (4, "gate") => &["e,0,0"],
        (5, "show") => &["i,0,1"],
        (7, "complete") => &["e,0,1", "n,0,1,2001,9"],
        _ => &[],
    };
    if !ops.is_empty() {
        c.acted = true;
        for op in ops {
            exec(op, o, c)
        }
    }
}
fn drain(scope: Scope, o: &mut Owner, c: &mut Context) {
    while let Some(event) = o.next_event(scope).unwrap() {
        match event {
            Event::Created(h) => {
                c.handles.push(h);
                assert_eq!(c.handles.len(), h.value() as usize);
                capture("created", Some(h.value()), o, c)
            }
            Event::Gate(h) => callback("gate", h, o, c),
            Event::Show(h) => callback("show", h, o, c),
            Event::Complete(h) => callback("complete", h, o, c),
            Event::EndResult(h) => capture("end", h.map(|h| h.value()), o, c),
            Event::ClearBody(reg) => {
                capture("body", Some(reg as u32), o, c);
                if c.policy == 6 && reg == 0 && !c.acted {
                    c.acted = true;
                    exec("n,0,2,2001,9", o, c)
                }
            }
            Event::EndBody(_) => panic!("base end must not dispatch a custom body"),
            Event::EndDelay { handle, seconds } => {
                let reg = o.view(handle).unwrap().reg;
                c.timers.schedule(reg, seconds, handle.value()).unwrap()
            }
        }
    }
}
fn exec(op: &str, o: &mut Owner, c: &mut Context) {
    let f: Vec<_> = op.split(',').collect();
    let n = |i: usize| f[i].parse::<u32>().unwrap();
    let scope = match f[0] {
        "n" => Some(
            o.begin_create(
                n(1) as u8,
                &key(n(2) as u8),
                Win(f[3].parse().unwrap()),
                if n(4) == 255 { None } else { Some(n(4) as u8) },
            )
            .unwrap(),
        ),
        "g" => Some(o.begin_gate(c.handles[n(1) as usize - 1]).unwrap()),
        "s" => Some(o.begin_show(c.handles[n(1) as usize - 1]).unwrap()),
        "c" => Some(o.begin_complete(c.handles[n(1) as usize - 1]).unwrap()),
        "e" => Some(o.begin_end(n(1) as u8, &key(n(2) as u8)).unwrap()),
        "x" => Some(o.begin_clear(n(1) as u8).unwrap()),
        "i" => {
            o.set_indefinite(n(1) as u8, n(2) != 0).unwrap();
            None
        }
        "m" => {
            let value = |i: usize| {
                if f[i] == "-" {
                    None
                } else {
                    Some(f[i].parse::<f64>().unwrap())
                }
            };
            o.set_metrics(
                c.handles[n(1) as usize - 1],
                Metrics {
                    run: value(2),
                    max: value(3),
                    end: value(4),
                    delay: f[5].parse().unwrap(),
                },
            )
            .unwrap();
            None
        }
        "u" => {
            let bank = n(1) as u8;
            let mut cursor = Cursor::new(bank, f[2].parse().unwrap()).unwrap();
            while let Some(tag) = c.timers.next_expired(&mut cursor) {
                let h = c.handles[tag as usize - 1];
                let scope = o.begin_finish_end(h).unwrap();
                drain(scope, o, c)
            }
            None
        }
        _ => panic!("{op}"),
    };
    if let Some(scope) = scope {
        drain(scope, o, c)
    }
}
#[test]
fn literal_instance_prefix_signals_end_clear_and_reentrant_dictionary_views_match() {
    let mut cases = 0;
    let mut snapshots = 0;
    let mut groups = include_str!("fixtures/presentation_instances/goldens.txt").split("case|");
    assert!(groups.next().unwrap().starts_with('#'));
    for group in groups {
        let (head, body) = group.split_once('\n').unwrap();
        let policy = head.split(',').next().unwrap().parse().unwrap();
        let mut storage = Box::<Owner>::new_uninit();
        let o = Owner::initialize(&mut storage).unwrap();
        for r in 0..4 {
            o.register(
                r,
                Config {
                    duration: if r == 2 { Some(0.8) } else { None },
                    has_end_duration: r == 3,
                    indefinite: false,
                },
            )
            .unwrap()
        }
        let mut c = Context {
            handles: Vec::new(),
            timers: TimerPool::new(),
            trace: Vec::new(),
            policy,
            acted: false,
        };
        let expected: Vec<_> = body.lines().filter(|l| !l.is_empty()).collect();
        capture("initial", None, o, &mut c);
        for line in &expected {
            let command = line.split('|').next().unwrap();
            if matches!(
                command.as_bytes().first(),
                Some(b'n' | b'g' | b's' | b'c' | b'e' | b'x' | b'i' | b'm' | b'u')
            ) && command.contains(',')
            {
                exec(command, o, &mut c);
                capture(command, None, o, &mut c)
            }
        }
        assert_eq!(c.trace.len(), expected.len(), "case{head}");
        for (i, (a, b)) in c.trace.iter().zip(&expected).enumerate() {
            assert_eq!(a, b, "case{head} snapshot{i}")
        }
        cases += 1;
        snapshots += c.trace.len();
    }
    assert_eq!(cases, 80);
    assert_eq!(snapshots, 1726);
}
#[test]
fn full_parallel_native_registration_projection_leases_keys_once_per_distinct_win() {
    use wanted_round::{
        renderer_admission::{Catalog, Dispatcher, Kind, Phase, Win as DispatchWin},
        win_sequence::SummaryBehavior,
    };
    type Large = Instances<768, 64, 128, 16, 192, 147, 32>;
    let mut storage = Box::<Large>::new_uninit();
    let o = Large::initialize(&mut storage).unwrap();
    let mut dispatcher = Dispatcher::new(Catalog {
        wild: 1,
        scatter: 15 << 11,
    })
    .unwrap();
    let mut cursor = dispatcher
        .begin(
            Phase::Wins,
            SummaryBehavior::Individual,
            DispatchWin {
                symbol: Some(1),
                mask: 31,
                count: 3,
                cents: 100,
                position: None,
            },
        )
        .unwrap();
    let mut regs = Vec::new();
    while let Some(r) = dispatcher.next(&mut cursor) {
        if matches!(
            r.spec().kind,
            Kind::Animation { .. } | Kind::Tween { .. } | Kind::GlobalTween(_)
        ) {
            o.register(
                r.index(),
                Config {
                    duration: r.spec().completion_override,
                    has_end_duration: false,
                    indefinite: false,
                },
            )
            .unwrap();
            regs.push(r.index());
        }
    }
    assert_eq!(regs.len(), 48);
    let keys: Vec<_> = (0..15)
        .map(|i| Key::native(Some(1), 31, 3, 100 + i, None, None, None).unwrap())
        .collect();
    let mut handles = Vec::new();
    for &reg in &regs {
        for (i, k) in keys.iter().enumerate() {
            let call = o
                .begin_create(reg, k, Win(0x1_0000_0000 + i as u64), Some(4))
                .unwrap();
            let mut h = None;
            while let Some(e) = o.next_event(call).unwrap() {
                if let Event::Created(v) = e {
                    h = Some(v)
                }
            }
            let h = h.unwrap();
            handles.push(h);
            for call in [o.begin_gate(h).unwrap()] {
                while let Some(e) = o.next_event(call).unwrap() {
                    assert_eq!(e, Event::Gate(h))
                }
            }
            let call = o.begin_show(h).unwrap();
            while let Some(e) = o.next_event(call).unwrap() {
                assert_eq!(e, Event::Show(h))
            }
        }
    }
    assert_eq!(handles.len(), 720);
    assert_eq!(o.key_count(), 15);
    assert_eq!(o.next_releasable(), None);
    assert!(o.view(handles[0]).unwrap().win.0 > u32::MAX as u64);
    let mut ended = 0;
    for &reg in &regs {
        for k in &keys {
            let expected = o.lookup(reg, k).unwrap().unwrap();
            let call = o.begin_end(reg, k).unwrap();
            let mut events = Vec::new();
            while let Some(e) = o.next_event(call).unwrap() {
                events.push(e)
            }
            assert_eq!(
                events,
                [Event::Complete(expected), Event::EndResult(Some(expected))]
            );
            o.release(expected).unwrap();
            ended += 1;
        }
    }
    assert_eq!(ended, 720);
    assert_eq!(o.key_count(), 0);
    assert!(o.active_after(0).is_none());
}
#[test]
fn callback_leases_scopes_and_sparse_metrics_survive_clear_without_eviction() {
    type Small = Instances<8, 8, 2, 8, 192, 1, 4>;
    let mut storage = Box::<Small>::new_uninit();
    let o = Small::initialize(&mut storage).unwrap();
    o.register(
        0,
        Config {
            duration: None,
            has_end_duration: false,
            indefinite: false,
        },
    )
    .unwrap();
    let mut hs = Vec::new();
    for k in 0..3 {
        let scope = o.begin_create(0, &key(k), Win(k as u64), Some(4)).unwrap();
        while let Some(e) = o.next_event(scope).unwrap() {
            if let Event::Created(h) = e {
                hs.push(h)
            }
        }
    }
    o.set_metrics(
        hs[0],
        Metrics {
            run: Some(1.),
            ..Metrics::default()
        },
    )
    .unwrap();
    o.set_metrics(
        hs[1],
        Metrics {
            run: Some(2.),
            ..Metrics::default()
        },
    )
    .unwrap();
    assert_eq!(
        o.set_metrics(
            hs[2],
            Metrics {
                run: Some(3.),
                ..Metrics::default()
            }
        ),
        Err(Error::Capacity)
    );
    assert_eq!(o.metrics(hs[2]).unwrap().run, None);
    assert_eq!(o.max_duration(0).unwrap(), 2.);
    o.retain(hs[0]).unwrap();
    let parent = o.begin_gate(hs[0]).unwrap();
    assert_eq!(o.next_event(parent).unwrap(), Some(Event::Gate(hs[0])));
    let child = o.begin_complete(hs[0]).unwrap();
    assert_eq!(o.next_event(parent), Err(Error::Scope));
    assert_eq!(o.next_event(child).unwrap(), Some(Event::Complete(hs[0])));
    assert!(o.next_event(child).unwrap().is_none());
    assert!(o.next_event(parent).unwrap().is_none());
    assert_eq!(o.next_event(parent), Err(Error::Scope));
    let clear = o.begin_clear(0).unwrap();
    while o.next_event(clear).unwrap().is_some() {}
    assert_eq!(o.release(hs[0]), Err(Error::Referenced));
    assert_eq!(o.view(hs[0]).unwrap().gate, true);
    assert_eq!(o.key(hs[0]).unwrap(), &key(0));
    o.unretain(hs[0]).unwrap();
    for h in hs {
        o.release(h).unwrap()
    }
    assert_eq!(o.key_count(), 0);
}

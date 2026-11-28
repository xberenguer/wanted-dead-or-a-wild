use wanted_round::{
    animation_presentation as ap, presentation_instances as pi,
    presentation_timers::{Cursor, TimerPool},
    symbol_animation::{Name, Symbol},
    win_key::Key,
};
type Owner = pi::Instances<16, 8, 16, 16, 192, 1, 8>;
type Flow = ap::Presentations<16, 16>;
fn key() -> Key<192> {
    Key::native(Some(1), 31, 3, 100, None, None, None).unwrap()
}
fn bits(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(v) if v.is_nan() => "nan".into(),
        Some(v) => format!("{:016x}", v.to_bits()),
    }
}
struct Context {
    mode: u8,
    policy: u8,
    acted: bool,
    refs: [i32; 2],
    handles: Vec<pi::Handle>,
    cells: Vec<ap::Cell>,
    timers: TimerPool<32, 1>,
    callbacks: Vec<ap::Callback>,
    trace: Vec<String>,
}
fn snapshot(o: &Owner, c: &Context) -> String {
    let entries = c
        .handles
        .iter()
        .map(|&h| {
            let v = o.view(h).unwrap();
            vec![
                h.value().to_string(),
                u8::from(v.mapped).to_string(),
                u8::from(v.active).to_string(),
                u8::from(v.gate_alive).to_string(),
                u8::from(v.shown).to_string(),
                u8::from(v.complete).to_string(),
                bits(v.metrics.run),
                bits(v.metrics.max),
                bits(Some(v.metrics.delay)),
            ]
            .join(":")
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{}#{entries}#{}#{},{}",
        u8::from(o.config(0).unwrap().indefinite),
        c.timers.live(),
        c.refs[0],
        c.refs[1]
    )
}
fn capture(name: &str, id: Option<u32>, o: &Owner, c: &mut Context) {
    let state = snapshot(o, c);
    c.trace.push(format!(
        "{name}|{}|{state}",
        id.map_or_else(|| "-".into(), |v| v.to_string())
    ))
}
fn create(o: &mut Owner, c: &mut Context) {
    let call = o
        .begin_create(0, &key(), pi::Win(4294967301), Some(4))
        .unwrap();
    while let Some(e) = o.next_event(call).unwrap() {
        if let pi::Event::Created(h) = e {
            c.handles.push(h)
        }
    }
}
fn end(o: &mut Owner) {
    let call = o.begin_end(0, &key()).unwrap();
    while o.next_event(call).unwrap().is_some() {}
}
fn action(kind: &str, f: &mut Flow, o: &mut Owner, c: &mut Context) {
    if c.acted {
        return;
    }
    if (c.policy == 1 && kind == "activate") || (c.policy == 3 && kind == "play") {
        c.acted = true;
        end(o)
    } else if (c.policy == 2 && kind == "activate")
        || (c.policy == 4 && kind == "play")
        || (c.policy == 6 && kind == "publish")
    {
        c.acted = true;
        create(o, c)
    } else if c.policy == 5 && kind == "deactivate" {
        c.acted = true;
        o.set_indefinite(0, true).unwrap()
    } else if c.policy == 8 && kind == "deactivate" {
        c.acted = true;
        update(0., f, o, c)
    } else if c.policy == 7 && kind == "complete" {
        c.acted = true;
        if let Some(s) = f.begin_symbol_done(c.cells[0]).unwrap() {
            drain(s, f, o, c)
        }
    }
}
fn drain(s: ap::Scope, f: &mut Flow, o: &mut Owner, c: &mut Context) {
    while let Some(e) = f.next_event(s, o).unwrap() {
        match e {
            ap::Event::Activate { cell, symbol, .. } => {
                c.refs[symbol.0 as usize] += 1;
                capture("activate", Some(cell.value()), o, c);
                action("activate", f, o, c)
            }
            ap::Event::Play { cell, .. } => {
                capture("play", Some(cell.value()), o, c);
                action("play", f, o, c);
                if c.policy == 9 {
                    if let Some(child) = f.begin_symbol_done(cell).unwrap() {
                        drain(child, f, o, c)
                    }
                }
                let duration = if cell.value() == 1 {
                    [Some(1.2), Some(0.), None][usize::from(c.mode / 4 % 3)]
                } else {
                    Some(0.3)
                };
                let looped = if cell.value() == 1 {
                    c.mode >= 12
                } else {
                    c.mode < 12
                };
                f.play_result(s, duration, looped).unwrap()
            }
            ap::Event::Schedule {
                callback,
                reg,
                seconds,
            } => {
                c.callbacks.push(callback);
                c.timers
                    .schedule_source(reg, seconds, c.callbacks.len() as u32)
                    .unwrap();
                capture(
                    &format!("after:{}", bits(Some(seconds))),
                    Some(callback.cell.value()),
                    o,
                    c,
                )
            }
            ap::Event::Publish { cell, .. } => {
                capture("publish", Some(cell.value()), o, c);
                action("publish", f, o, c)
            }
            ap::Event::Deactivate { cell, symbol, .. } => {
                c.refs[symbol.0 as usize] -= 1;
                capture("deactivate", Some(cell.value()), o, c);
                action("deactivate", f, o, c)
            }
            ap::Event::Returned(cell) => capture("return", Some(cell.value()), o, c),
            ap::Event::Complete(cell) => {
                capture("complete", Some(cell.value()), o, c);
                action("complete", f, o, c)
            }
        }
    }
}
fn update(dt: f64, f: &mut Flow, o: &mut Owner, c: &mut Context) {
    let mut cursor = Cursor::new(0, dt).unwrap();
    while let Some(id) = c.timers.next_expired(&mut cursor) {
        let callback = c.callbacks[id as usize - 1];
        if let Some(s) = f.begin_timer(callback).unwrap() {
            drain(s, f, o, c)
        }
    }
}
fn run(mode: u8, policy: u8) -> Vec<String> {
    let mut storage = Box::<Owner>::new_uninit();
    let o = Owner::initialize(&mut storage).unwrap();
    let duration = match mode % 4 {
        0 => ap::Duration::Undefined,
        1 => ap::Duration::Null,
        2 => ap::Duration::Seconds(0.8),
        _ => ap::Duration::Seconds(0.),
    };
    o.register(
        0,
        pi::Config {
            duration: if mode % 4 == 2 {
                Some(0.8)
            } else if mode % 4 == 3 {
                Some(0.)
            } else {
                None
            },
            has_end_duration: false,
            indefinite: false,
        },
    )
    .unwrap();
    let mut storage_f = Box::<Flow>::new_uninit();
    let f = Flow::initialize(&mut storage_f).unwrap();
    let mut c = Context {
        mode,
        policy,
        acted: false,
        refs: [0, 0],
        handles: vec![],
        cells: vec![],
        timers: TimerPool::new(),
        callbacks: vec![],
        trace: vec![],
    };
    create(o, &mut c);
    capture("initial", None, o, &mut c);
    for i in 0..2 {
        let (cell, s) = f
            .begin_present(
                o,
                c.handles[0],
                Symbol(i),
                i as u8,
                if mode % 2 != 0 { 0.05 } else { 0. },
                ap::Config {
                    duration,
                    name: Name(1),
                    bring_to_front: mode % 2 == 0,
                },
                mode % 3 != 0,
            )
            .unwrap();
        c.cells.push(cell);
        drain(s, f, o, &mut c)
    }
    for cell in c.cells.clone() {
        let s = f.begin_observe(cell).unwrap();
        drain(s, f, o, &mut c)
    }
    capture("observed", None, o, &mut c);
    for op in [
        "u,0", "s,1", "u,0.02", "u,0.05", "s,2", "u,0.4", "h", "e", "u,1.3", "u,0", "s,1",
    ] {
        let parts: Vec<_> = op.split(',').collect();
        match parts[0] {
            "u" => update(parts[1].parse().unwrap(), f, o, &mut c),
            "s" => {
                let cell = c.cells[parts[1].parse::<usize>().unwrap() - 1];
                if let Some(s) = f.begin_symbol_done(cell).unwrap() {
                    drain(s, f, o, &mut c)
                }
            }
            "h" => {
                for h in c.handles.clone() {
                    let s = o.begin_show(h).unwrap();
                    while o.next_event(s).unwrap().is_some() {}
                }
            }
            "e" => end(o),
            _ => unreachable!(),
        }
        capture(op, None, o, &mut c)
    }
    c.trace
}
#[test]
fn original_present_symbol_metrics_activity_races_and_reentrant_callbacks_match() {
    let golden = include_str!("fixtures/animation_presentation/goldens.txt");
    let mut expected = Vec::new();
    let mut name = String::new();
    let mut cases = 0;
    let mut snapshots = 0;
    for line in golden.lines().chain(["case|end"]) {
        if line.starts_with('#') {
            continue;
        }
        if let Some(next) = line.strip_prefix("case|") {
            if !name.is_empty() {
                let p: Vec<_> = name.split(',').map(|v| v.parse::<u8>().unwrap()).collect();
                let actual = run(p[0], p[1]);
                assert_eq!(actual, expected, "mode/policy {name}");
                cases += 1;
                snapshots += actual.len();
                expected.clear()
            }
            name = next.into()
        } else {
            expected.push(line.to_string())
        }
    }
    assert_eq!((cases, snapshots), (240, 6244));
}
#[test]
fn timers_survive_early_symbol_resolution_and_stale_tokens_cannot_complete_a_new_cell() {
    let mut owner_storage = Box::<Owner>::new_uninit();
    let o = Owner::initialize(&mut owner_storage).unwrap();
    o.register(
        0,
        pi::Config {
            duration: None,
            has_end_duration: false,
            indefinite: false,
        },
    )
    .unwrap();
    let mut c = Context {
        mode: 1,
        policy: 9,
        acted: false,
        refs: [0, 0],
        handles: vec![],
        cells: vec![],
        timers: TimerPool::new(),
        callbacks: vec![],
        trace: vec![],
    };
    create(o, &mut c);
    let mut fs = Box::<Flow>::new_uninit();
    let f = Flow::initialize(&mut fs).unwrap();
    let (cell, s) = f
        .begin_present(
            o,
            c.handles[0],
            Symbol(0),
            0,
            0.05,
            ap::Config {
                duration: ap::Duration::Undefined,
                name: Name(1),
                bring_to_front: false,
            },
            true,
        )
        .unwrap();
    c.cells.push(cell);
    drain(s, f, o, &mut c);
    assert!(f.view(cell).unwrap().settled);
    assert_eq!(c.timers.live(), 2);
    assert_eq!(f.release(cell), Err(ap::Error::Referenced));
    update(2., f, o, &mut c);
    // Source removal skips the shifted race timer on the first update.
    assert_eq!(c.timers.live(), 1);
    update(2., f, o, &mut c);
    assert_eq!(c.timers.live(), 0);
    f.release(cell).unwrap();
    assert!(f.begin_symbol_done(cell).unwrap().is_none());
    let (next, s) = f
        .begin_present(
            o,
            c.handles[0],
            Symbol(0),
            0,
            0.,
            ap::Config {
                duration: ap::Duration::Undefined,
                name: Name(1),
                bring_to_front: false,
            },
            false,
        )
        .unwrap();
    assert_ne!(cell, next);
    assert!(f.begin_symbol_done(cell).unwrap().is_none());
    assert_eq!(
        f.next_event(s, o).unwrap(),
        Some(ap::Event::Activate {
            cell: next,
            symbol: Symbol(0),
            front: false
        })
    );
}

#[test]
fn literal_component_after_nonfinite_and_negative_delays_match() {
    let mut timers = TimerPool::<8, 1>::new();
    for (i, seconds) in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.25, 0., -0.]
        .into_iter()
        .enumerate()
    {
        timers.schedule_source(0, seconds, i as u32 + 1).unwrap()
    }
    let mut trace = vec![format!("initial|{}", timers.live())];
    for delta in [0., 0.25, 1., 100.] {
        let mut cursor = Cursor::new(0, delta).unwrap();
        while let Some(tag) = timers.next_expired(&mut cursor) {
            trace.push(format!("callback|{tag}|{}", timers.live()))
        }
        trace.push(format!("updated|{delta}|{}", timers.live()))
    }
    assert_eq!(
        trace.join("\n") + "\n",
        include_str!("fixtures/animation_presentation/timer-edges.txt")
    );
    assert_eq!(timers.live(), 2);
    assert_eq!(
        timers.schedule(0, f64::NAN, 99),
        Err(wanted_round::presentation_timers::Error::Delay)
    );
}

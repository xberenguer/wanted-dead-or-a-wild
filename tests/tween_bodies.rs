use core::mem::MaybeUninit;
use wanted_round::{
    presentation_grid::Timing,
    presentation_instances as pi,
    presentation_timers::{Cursor, TimerPool},
    renderer_admission::Registration,
    symbol_animation::Symbol,
    symbol_tween, tween_ends as te, tween_presentation as tp,
    win_key::Key,
};
type Owner = pi::Instances<16, 8, 16, 24, 192, 147, 8>;
type Flow = tp::Presentations<32, 24>;
type Ends = te::Ends<16, 24>;
const IDS: [u8; 10] = [4, 5, 6, 119, 120, 121, 122, 123, 124, 125];
fn key() -> Key<192> {
    Key::native(Some(1), 23, 3, 100, None, None, None).unwrap()
}
fn bits(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(v) if v.is_nan() => "nan".into(),
        Some(v) => format!("{:016x}", v.to_bits()),
    }
}
struct Cell {
    id: tp::Cell,
    end: Option<te::End>,
    raw: bool,
    ready: bool,
    observed: bool,
}
struct Context {
    mode: u8,
    policy: u8,
    acted: bool,
    registration: Registration,
    phase: Option<u8>,
    handles: Vec<pi::Handle>,
    cells: Vec<Cell>,
    timers: TimerPool<64, 147>,
    trace: Vec<String>,
    refs: [i32; 4],
    draws: usize,
    grids: Vec<[Option<Symbol>; 25]>,
    visible: usize,
    settled: usize,
    selected: usize,
    end_grids: Vec<(te::End, [Option<f64>; 25])>,
    ends: Vec<te::End>,
}
fn snapshot(o: &Owner, c: &Context) -> String {
    let entries = c
        .handles
        .iter()
        .map(|&h| {
            let v = o.view(h).unwrap();
            [
                h.value().to_string(),
                v.win.0.to_string(),
                u8::from(v.mapped).to_string(),
                u8::from(v.active).to_string(),
                u8::from(v.gate_alive).to_string(),
                u8::from(v.shown).to_string(),
                u8::from(v.complete).to_string(),
                bits(v.metrics.run),
                bits(v.metrics.max),
                bits(v.metrics.end),
                bits(Some(v.metrics.delay)),
            ]
            .join(":")
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{entries}#{}#{},{},{},{}#{}",
        c.timers.live(),
        c.refs[0],
        c.refs[1],
        c.refs[2],
        c.refs[3],
        c.draws
    )
}
fn note(name: &str, id: Option<u32>, o: &Owner, c: &mut Context) {
    c.trace.push(format!(
        "{name}|{}|{}",
        id.map_or_else(|| "-".into(), |n| n.to_string()),
        snapshot(o, c)
    ))
}
fn create(o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    let s = o
        .begin_create(
            c.registration.index(),
            &key(),
            pi::Win(4294967301 + c.handles.len() as u64),
            c.phase,
        )
        .unwrap();
    drain_owner(s, o, f, e, c)
}
fn end(o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    let s = o.begin_custom_end(c.registration.index(), &key()).unwrap();
    drain_owner(s, o, f, e, c)
}
fn drain_owner(s: pi::Scope, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    while let Some(event) = o.next_event(s).unwrap() {
        owner_event(event, o, f, e, c)
    }
}
fn owner_event(event: pi::Event, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    match event {
        pi::Event::Created(h) => {
            c.handles.push(h);
            note("created", Some(h.value()), o, c)
        }
        pi::Event::Gate(h) => note("gate", Some(h.value()), o, c),
        pi::Event::Show(h) => note("show", Some(h.value()), o, c),
        pi::Event::Complete(h) => note("ownercomplete", Some(h.value()), o, c),
        pi::Event::EndResult(h) => note("end", h.map(|h| h.value()), o, c),
        pi::Event::EndBody(h) => {
            let (id, s) = e
                .begin_body(o, h, c.registration, pi::Win(4294967301), 23)
                .unwrap();
            c.ends.push(id);
            drain_end(s, o, f, e, c)
        }
        _ => panic!("unexpected owner event {event:?}"),
    }
}
fn action(kind: &str, is_end: bool, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    if c.acted {
        return;
    }
    if c.policy == 1 && kind == "activate" && !is_end {
        c.acted = true;
        create(o, f, e, c)
    } else if c.policy == 2 && kind == "activate" && !is_end {
        c.acted = true;
        end(o, f, e, c)
    } else if c.policy == 3 && kind == "activate" && is_end {
        c.acted = true;
        c.grids[c.selected][1] = Some(Symbol(3));
        c.grids.push([Some(Symbol(4)); 25]);
        c.visible = c.grids.len() - 1;
        c.settled = c.visible
    } else if c.policy == 5 && kind == "target" && !is_end {
        c.acted = true;
        create(o, f, e, c)
    } else if c.policy == 6 && kind == "tween" && !is_end {
        c.acted = true;
        end(o, f, e, c)
    } else if c.policy == 7 && kind == "deactivate" {
        c.acted = true;
        update(0., o, f, e, c)
    } else if c.policy == 8 && kind == "publish" {
        c.acted = true;
        create(o, f, e, c)
    } else if c.policy == 9 && kind == "complete" {
        c.acted = true;
        end(o, f, e, c)
    }
}
fn cell_done(id: tp::Cell, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    if let Some(s) = f.begin_tween_done(id).unwrap() {
        drain_flow(s, o, f, e, c)
    }
}
fn drain_flow(s: tp::Scope, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    while let Some(event) = f.next_event(s, o).unwrap() {
        match event {
            tp::Event::Schedule {
                cell,
                registration,
                seconds,
            } => {
                c.timers
                    .schedule(registration, seconds, cell.value())
                    .unwrap();
                note(
                    &format!("after:{}", bits(Some(seconds))),
                    Some(cell.value()),
                    o,
                    c,
                )
            }
            tp::Event::Publish { cell, win, .. } => {
                note(&format!("publish:{}", win.0), Some(cell.value()), o, c);
                action("publish", false, o, f, e, c)
            }
            tp::Event::Activate { cell, symbol, .. } => {
                c.refs[symbol.0 as usize - 1] += 1;
                note("activate", Some(cell.value()), o, c);
                let is_end = c.cells[cell.value() as usize - 1].end.is_some();
                action("activate", is_end, o, f, e, c)
            }
            tp::Event::ResolveTarget { cell, symbol, .. } => {
                note("target", Some(cell.value()), o, c);
                action(
                    "target",
                    c.cells[cell.value() as usize - 1].end.is_some(),
                    o,
                    f,
                    e,
                    c,
                );
                f.target_result(
                    cell,
                    if c.mode == 1 && symbol == Symbol(1) {
                        None
                    } else {
                        Some(tp::Target(symbol.0 as u32))
                    },
                )
                .unwrap()
            }
            tp::Event::Tween { cell, batch, .. } => {
                note(
                    &format!("tween:{}", batch.as_slice().len()),
                    Some(cell.value()),
                    o,
                    c,
                );
                action(
                    "tween",
                    c.cells[cell.value() as usize - 1].end.is_some(),
                    o,
                    f,
                    e,
                    c,
                );
                let info = &mut c.cells[cell.value() as usize - 1];
                info.raw = c.mode != 2;
                info.ready = c.mode == 3;
                f.play_return(
                    cell,
                    if c.mode == 2 {
                        tp::Playback::Missing
                    } else if c.mode == 3 {
                        tp::Playback::Ready
                    } else {
                        tp::Playback::Pending
                    },
                )
                .unwrap()
            }
            tp::Event::Subscribe(cell) => {
                if c.cells[cell.value() as usize - 1].ready {
                    cell_done(cell, o, f, e, c)
                }
            }
            tp::Event::Deactivate { cell, symbol, .. } => {
                c.refs[symbol.0 as usize - 1] -= 1;
                let v = f.view(cell).unwrap();
                let ready = if c.cells[cell.value() as usize - 1].end.is_none() && v.returned {
                    u8::from(v.ready).to_string()
                } else {
                    "-".into()
                };
                note(&format!("deactivate:{ready}"), Some(cell.value()), o, c);
                action("deactivate", false, o, f, e, c)
            }
            tp::Event::Returned { cell, ready } => {
                if c.cells[cell.value() as usize - 1].end.is_none() {
                    note(
                        &format!("return:{}", u8::from(ready)),
                        Some(cell.value()),
                        o,
                        c,
                    )
                }
            }
            tp::Event::Complete(cell) => {
                let end = c.cells[cell.value() as usize - 1].end;
                if let Some(end) = end {
                    if let Some(s) = e.begin_done(end, cell).unwrap() {
                        drain_end(s, o, f, e, c)
                    }
                } else {
                    note("complete", Some(cell.value()), o, c);
                    action("complete", false, o, f, e, c)
                }
            }
        }
    }
}
fn drain_end(s: te::Scope, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    while let Some(event) = e.next_event(s, o).unwrap() {
        match event {
            te::Event::Select {
                end,
                phase,
                registration,
                mask,
                ..
            } => {
                c.selected = if phase == Some(0) {
                    c.settled
                } else if c.mode == 1 {
                    c.grids.push(c.grids[c.visible]);
                    c.grids.len() - 1
                } else {
                    c.visible
                };
                note("grid", phase.map(u32::from), o, c);
                let delays = Timing::registration(registration)
                    .unwrap()
                    .delays(mask, || {
                        c.draws += 1;
                        0.75
                    })
                    .unwrap();
                c.end_grids.push((end, delays));
                e.grid_result(end, te::Grid(c.selected as u32)).unwrap()
            }
            te::Event::Read {
                end,
                grid,
                position,
            } => {
                let delay =
                    c.end_grids.iter().find(|x| x.0 == end).unwrap().1[position as usize].unwrap();
                let asset = c.grids[grid.0 as usize][position as usize];
                e.read_result(end, asset.map(|s| (s, delay))).unwrap()
            }
            te::Event::Present {
                end,
                instance,
                registration,
                win,
                symbol,
                position,
                delay,
            } => {
                let (cell, s) = f
                    .begin_end_cell(o, instance, registration, win, symbol, position, delay)
                    .unwrap();
                assert_eq!(cell.value() as usize, c.cells.len() + 1);
                c.cells.push(Cell {
                    id: cell,
                    end: Some(end),
                    raw: false,
                    ready: false,
                    observed: false,
                });
                drain_flow(s, o, f, e, c);
                e.cell_return(end, cell).unwrap()
            }
            te::Event::Observe { cell, .. } => {
                let s = f.begin_observe(cell).unwrap();
                drain_flow(s, o, f, e, c)
            }
            te::Event::Instance(event) => owner_event(event, o, f, e, c),
        }
    }
}
fn observe(o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    for i in 0..2 {
        if !c.cells[i].observed {
            c.cells[i].observed = true;
            let s = f.begin_observe(c.cells[i].id).unwrap();
            drain_flow(s, o, f, e, c)
        }
    }
    note("observed", None, o, c)
}
fn fire(i: usize, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    if c.cells[i].raw && !c.cells[i].ready {
        c.cells[i].ready = true;
        cell_done(c.cells[i].id, o, f, e, c)
    }
}
fn update(dt: f64, o: &mut Owner, f: &mut Flow, e: &mut Ends, c: &mut Context) {
    let mut cur = Cursor::new(c.registration.index(), dt).unwrap();
    while let Some(tag) = c.timers.next_expired(&mut cur) {
        let id = c.cells[tag as usize - 1].id;
        if let Some(s) = f.begin_timer(id).unwrap() {
            drain_flow(s, o, f, e, c)
        }
    }
}
#[test]
fn original_tween_bodies_match_shared_owners_maps_grid_end_joins_and_replacement() {
    let mut cases = 0;
    let mut events = 0;
    for group in include_str!("fixtures/tween_bodies/expected.txt")
        .split("case|")
        .skip(1)
    {
        let (header, expected) = group.split_once('\n').unwrap();
        let v: Vec<u8> = header.split(',').map(|s| s.parse().unwrap()).collect();
        let (index, mode, policy) = (v[0], v[1], v[2]);
        let mut os = Box::new(MaybeUninit::uninit());
        let o = Owner::initialize(&mut os).unwrap();
        let mut fs = Box::new(MaybeUninit::uninit());
        let f = Flow::initialize(&mut fs).unwrap();
        let mut es = Box::new(MaybeUninit::uninit());
        let e = Ends::initialize(&mut es).unwrap();
        let registration = Registration::from_index(IDS[index as usize]).unwrap();
        let duration = match symbol_tween::registration(registration).unwrap().duration {
            symbol_tween::Duration::Seconds(v) => Some(v),
            _ => None,
        };
        o.register(
            registration.index(),
            pi::Config {
                duration,
                has_end_duration: true,
                indefinite: policy == 4,
            },
        )
        .unwrap();
        let grid = core::array::from_fn(|i| {
            if i < 2 {
                Some(Symbol(1))
            } else if i == 2 || i == 4 {
                Some(Symbol(2))
            } else {
                None
            }
        });
        let mut c = Context {
            mode,
            policy,
            acted: false,
            registration,
            phase: if mode == 4 {
                Some(0)
            } else if mode == 5 {
                None
            } else {
                Some(4)
            },
            handles: vec![],
            cells: vec![],
            timers: TimerPool::new(),
            trace: vec![],
            refs: [0; 4],
            draws: 0,
            grids: vec![grid, grid],
            visible: 0,
            settled: 1,
            selected: 0,
            end_grids: vec![],
            ends: vec![],
        };
        create(o, f, e, &mut c);
        if mode == 4 {
            o.set_metrics(
                c.handles[0],
                pi::Metrics {
                    run: Some(f64::NAN),
                    ..Default::default()
                },
            )
            .unwrap()
        }
        if mode == 5 {
            end(o, f, e, &mut c)
        }
        for i in 0..2 {
            let (cell, s) = f
                .begin_present(
                    o,
                    c.handles[0],
                    registration,
                    pi::Win(4294967301),
                    Symbol(i + 1),
                    i as u8,
                    [0.05, 0.1][i as usize],
                    mode != 3,
                )
                .unwrap();
            c.cells.push(Cell {
                id: cell,
                end: None,
                raw: false,
                ready: false,
                observed: false,
            });
            drain_flow(s, o, f, e, &mut c)
        }
        if mode != 4 {
            observe(o, f, e, &mut c)
        }
        for command in [
            "u,0", "u,0.06", "s,1", "s,2", "o", "e", "h", "e", "all", "u,0.1", "u,1", "s,1",
        ] {
            match command {
                "u,0" => update(0., o, f, e, &mut c),
                "u,0.06" => update(0.06, o, f, e, &mut c),
                "u,0.1" => update(0.1, o, f, e, &mut c),
                "u,1" => update(1., o, f, e, &mut c),
                "s,1" => fire(0, o, f, e, &mut c),
                "s,2" => fire(1, o, f, e, &mut c),
                "o" => {
                    if mode == 4 {
                        observe(o, f, e, &mut c)
                    }
                }
                "e" => end(o, f, e, &mut c),
                "h" => {
                    for h in c.handles.clone() {
                        let s = o.begin_show(h).unwrap();
                        drain_owner(s, o, f, e, &mut c)
                    }
                }
                "all" => {
                    for i in 0..c.cells.len() {
                        fire(i, o, f, e, &mut c)
                    }
                }
                _ => unreachable!(),
            };
            note(command, None, o, &mut c)
        }
        let want: Vec<_> = expected.lines().collect();
        for (i, (got, want)) in c.trace.iter().zip(&want).enumerate() {
            assert_eq!(got, want, "case{header} event{i}")
        }
        assert_eq!(c.trace.len(), want.len(), "case{header} trace lengths");
        assert_eq!(c.refs, [0; 4]);
        for cell in &c.cells {
            f.release(cell.id, o).unwrap()
        }
        for end in &c.ends {
            assert!(e.finished(*end).unwrap());
            e.release(*end, o).unwrap()
        }
        while let Some(h) = o.next_releasable() {
            o.release(h).unwrap()
        }
        assert_eq!(o.active_after(0), None);
        events += c.trace.len();
        cases += 1;
    }
    assert_eq!((cases, events), (600, 22063));
}

#[test]
fn bounded_cells_keep_leases_until_return_observation_and_even_silent_publication_timer() {
    let mut os = Box::new(MaybeUninit::uninit());
    let o = Owner::initialize(&mut os).unwrap();
    o.register(
        4,
        pi::Config {
            duration: Some(0.1),
            has_end_duration: true,
            indefinite: false,
        },
    )
    .unwrap();
    let s = o.begin_create(4, &key(), pi::Win(1), Some(4)).unwrap();
    let mut h = None;
    while let Some(e) = o.next_event(s).unwrap() {
        if let pi::Event::Created(x) = e {
            h = Some(x)
        }
    }
    let h = h.unwrap();
    let mut storage = MaybeUninit::uninit();
    let f = tp::Presentations::<1, 4>::initialize(&mut storage).unwrap();
    let r = Registration::from_index(4).unwrap();
    let (cell, s) = f
        .begin_present(o, h, r, pi::Win(2), Symbol(1), 0, 0., false)
        .unwrap();
    assert_eq!(o.view(h).unwrap().leases, 1);
    assert_eq!(
        f.begin_present(o, h, r, pi::Win(2), Symbol(1), 0, 0., false),
        Err(tp::Error::Capacity)
    );
    assert_eq!(o.view(h).unwrap().leases, 1);
    while let Some(e) = f.next_event(s, o).unwrap() {
        match e {
            tp::Event::ResolveTarget { .. } => f.target_result(cell, None).unwrap(),
            tp::Event::Complete(_) => panic!("no caller has observed this future"),
            _ => {}
        }
    }
    assert!(f.view(cell).unwrap().done);
    assert!(f.view(cell).unwrap().publish_pending);
    assert_eq!(f.release(cell, o), Err(tp::Error::Referenced));
    let observe = f.begin_observe(cell).unwrap();
    assert!(matches!(f.next_event(observe,o).unwrap(),Some(tp::Event::Complete(x))if x==cell));
    assert!(f.next_event(observe, o).unwrap().is_none());
    assert_eq!(f.release(cell, o), Err(tp::Error::Referenced));
    let timer = f.begin_timer(cell).unwrap().unwrap();
    assert!(
        f.begin_timer(cell).unwrap().is_none(),
        "trigger consumption precedes callback dispatch"
    );
    assert!(f.next_event(timer, o).unwrap().is_none());
    f.release(cell, o).unwrap();
    assert_eq!(o.view(h).unwrap().leases, 0);
    assert!(f.begin_timer(cell).unwrap().is_none());
    assert!(f.begin_tween_done(cell).unwrap().is_none());
}

#[test]
fn wrong_class_and_premature_end_body_fail_before_retaining_or_running_effects() {
    let mut os = Box::new(MaybeUninit::uninit());
    let o = Owner::initialize(&mut os).unwrap();
    for (r, d) in [(4, Some(0.1)), (5, None)] {
        o.register(
            r,
            pi::Config {
                duration: d,
                has_end_duration: true,
                indefinite: true,
            },
        )
        .unwrap()
    }
    let s = o.begin_create(5, &key(), pi::Win(1), Some(4)).unwrap();
    let mut h = None;
    while let Some(e) = o.next_event(s).unwrap() {
        if let pi::Event::Created(x) = e {
            h = Some(x)
        }
    }
    let h = h.unwrap();
    let mut storage = MaybeUninit::uninit();
    let f = tp::Presentations::<2, 4>::initialize(&mut storage).unwrap();
    let r4 = Registration::from_index(4).unwrap();
    let r5 = Registration::from_index(5).unwrap();
    assert_eq!(
        f.begin_present(o, h, r4, pi::Win(1), Symbol(1), 0, 0., true),
        Err(tp::Error::Input)
    );
    assert_eq!(o.view(h).unwrap().leases, 0);
    let mut es = MaybeUninit::uninit();
    let ends = te::Ends::<1, 4>::initialize(&mut es).unwrap();
    assert_eq!(
        ends.begin_body(o, h, r5, pi::Win(1), 23),
        Err(te::Error::Input)
    );
    assert_eq!(o.view(h).unwrap().leases, 0);
    let s = o.begin_custom_end(5, &key()).unwrap();
    while let Some(e) = o.next_event(s).unwrap() {
        assert!(matches!(e,pi::Event::EndResult(Some(x))if x==h))
    }
    assert!(o.view(h).unwrap().end_waiting);
    assert_eq!(
        ends.begin_body(o, h, r5, pi::Win(1), 23),
        Err(te::Error::Input)
    );
    let s = o.begin_show(h).unwrap();
    let mut body = None;
    while let Some(event) = o.next_event(s).unwrap() {
        match event {
            pi::Event::Show(_) => assert_eq!(
                ends.begin_body(o, h, r5, pi::Win(1), 23),
                Err(te::Error::Input)
            ),
            pi::Event::EndBody(x) => {
                let (e, body_scope) = ends.begin_body(o, x, r5, pi::Win(1), 23).unwrap();
                body = Some((e, body_scope))
            }
            _ => panic!("unexpected event {event:?}"),
        }
    }
    let (e, body_scope) = body.unwrap();
    assert_eq!(o.view(h).unwrap().leases, 1);
    assert!(matches!(
        ends.next_event(body_scope, o).unwrap(),
        Some(te::Event::Select { .. })
    ));
    assert_eq!(ends.release(e, o), Err(te::Error::Referenced));
    assert_eq!(ends.next_event(body_scope, o), Err(te::Error::State));
    ends.grid_result(e, te::Grid(1)).unwrap();
    let mut completed = false;
    while let Some(event) = ends.next_event(body_scope, o).unwrap() {
        match event {
            te::Event::Read { .. } => ends.read_result(e, None).unwrap(),
            te::Event::Instance(pi::Event::Complete(x)) => {
                assert_eq!(x, h);
                completed = true
            }
            other => panic!("unexpected event {other:?}"),
        }
    }
    assert!(
        completed && o.view(h).unwrap().complete,
        "custom end completes despite indefinite=true"
    );
    ends.release(e, o).unwrap();
    assert_eq!(o.view(h).unwrap().leases, 0);
}

#[test]
fn full_owner_stack_does_not_consume_the_pending_custom_completion() {
    type Small = pi::Instances<4, 4, 4, 2, 192, 147, 4>;
    let mut os = Box::<Small>::new_uninit();
    let o = Small::initialize(&mut os).unwrap();
    o.register(
        4,
        pi::Config {
            duration: Some(0.1),
            has_end_duration: true,
            indefinite: true,
        },
    )
    .unwrap();
    let create = o.begin_create(4, &key(), pi::Win(1), Some(4)).unwrap();
    let mut h = None;
    while let Some(e) = o.next_event(create).unwrap() {
        if let pi::Event::Created(x) = e {
            h = Some(x)
        }
    }
    let h = h.unwrap();
    let show = o.begin_show(h).unwrap();
    while o.next_event(show).unwrap().is_some() {}
    let end = o.begin_custom_end(4, &key()).unwrap();
    assert!(matches!(o.next_event(end).unwrap(),Some(pi::Event::EndBody(x))if x==h));
    let held = o.begin_gate(h).unwrap();
    let mut storage = MaybeUninit::uninit();
    let e = te::Ends::<1, 4>::initialize(&mut storage).unwrap();
    let r = Registration::from_index(4).unwrap();
    let (id, s) = e.begin_body(o, h, r, pi::Win(1), 23).unwrap();
    loop {
        match e.next_event(s, o) {
            Ok(Some(te::Event::Select { .. })) => e.grid_result(id, te::Grid(1)).unwrap(),
            Ok(Some(te::Event::Read { .. })) => e.read_result(id, None).unwrap(),
            Err(te::Error::Owner(pi::Error::Capacity)) => break,
            other => panic!("unexpected event {other:?}"),
        }
    }
    assert!(!e.finished(id).unwrap());
    assert!(!o.view(h).unwrap().complete);
    while o.next_event(held).unwrap().is_some() {}
    assert!(
        matches!(e.next_event(s,o).unwrap(),Some(te::Event::Instance(pi::Event::Complete(x)))if x==h)
    );
    assert!(e.next_event(s, o).unwrap().is_none());
    assert!(e.finished(id).unwrap() && o.view(h).unwrap().complete);
    e.release(id, o).unwrap();
    while o.next_event(end).unwrap().is_some() {}
    assert_eq!(o.view(h).unwrap().leases, 0);
}

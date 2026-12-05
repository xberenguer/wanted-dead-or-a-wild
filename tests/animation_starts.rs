use wanted_round::{
    animation_presentation as f, animation_starts as a, presentation_instances as p,
    presentation_marks::Marks,
    presentation_timers::{Cursor, TimerPool},
    symbol_animation::{Name, Symbol},
    win_key::Key,
};
type Owner = p::Instances<64, 16, 64, 16, 192, 1, 16>;
type Starts = a::Starts<64, 128, 16>;
type Flow = f::Presentations<128, 16>;
#[derive(Clone, Copy)]
enum Timer {
    Parent(a::Callback),
    Cell(f::Callback),
}
struct Context {
    mode: u8,
    policy: u8,
    acted: bool,
    uid: u64,
    current: u64,
    wins: Vec<u64>,
    handles: Vec<p::Handle>,
    plays: Vec<f::Cell>,
    refs: [i32; 3],
    visible: [Option<Symbol>; 25],
    sticky: [Option<Symbol>; 25],
    timers: TimerPool<128, 1>,
    callbacks: Vec<Timer>,
    renderer: Vec<(p::Handle, u64, bool)>,
    trace: Vec<String>,
    returns: Vec<(a::Group, Option<p::Handle>)>,
}
struct Runtime<'a> {
    o: &'a mut Owner,
    a: &'a mut Starts,
    f: &'a mut Flow,
    marks: &'a mut Marks<3>,
    c: Context,
}
fn bits(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(v) if v.is_nan() => "nan".into(),
        Some(v) => format!("{:016x}", v.to_bits()),
    }
}
impl Runtime<'_> {
    fn variant(&self) -> u8 {
        self.c.mode / 4 % 6
    }
    fn mask(&self) -> u32 {
        if self.variant() == 1 {
            0
        } else if self.variant() >= 4 {
            39
        } else {
            7
        }
    }
    fn key(&self) -> Key<192> {
        Key::native(
            Some(1),
            self.mask(),
            3,
            100,
            None,
            if self.variant() == 5 {
                Some(["1", "0"])
            } else {
                None
            },
            None,
        )
        .unwrap()
    }
    fn snapshot(&self) -> String {
        let entries = self
            .c
            .handles
            .iter()
            .map(|&h| {
                let v = self.o.view(h).unwrap();
                vec![
                    h.value().to_string(),
                    v.win.0.to_string(),
                    u8::from(v.mapped).to_string(),
                    u8::from(v.active).to_string(),
                    u8::from(v.gate_alive).to_string(),
                    u8::from(v.gate).to_string(),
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
        let symbols = (1..=3)
            .map(|i| {
                u8::from(
                    self.marks
                        .contains(
                            Symbol(i),
                            wanted_round::presentation_marks::Type::SYMBOL_WIN,
                        )
                        .unwrap(),
                )
                .to_string()
            })
            .collect::<Vec<_>>()
            .join(",");
        let columns = (0..5)
            .map(|i| self.marks.column_len(i).unwrap().to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{}#{}#{symbols}#{columns}#{}#{},{},{}",
            if entries.is_empty() { "-" } else { &entries },
            u8::from(self.o.config(0).unwrap().indefinite),
            self.c.timers.live(),
            self.c.refs[0],
            self.c.refs[1],
            self.c.refs[2]
        )
    }
    fn capture(&mut self, s: &str, id: Option<u64>) {
        self.c.trace.push(format!(
            "{s}|{}|{}",
            id.map_or_else(|| "-".into(), |i| i.to_string()),
            self.snapshot()
        ))
    }
    fn action(&mut self, kind: &str, h: Option<p::Handle>) {
        if self.c.acted {
            return;
        }
        match (self.c.policy, kind) {
            (1, "symbolWin") => {
                self.c.acted = true;
                self.c.visible.fill(None);
                self.c.sticky.fill(None);
                for i in 1..=3 {
                    self.marks.reset_symbol(Symbol(i)).unwrap()
                }
            }
            (2, "gate") | (3, "show") => {
                self.c.acted = true;
                let win = self.o.view(h.unwrap()).unwrap().win.0;
                self.end(win)
            }
            (4, "symbolWin") => {
                self.c.acted = true;
                self.start()
            }
            (5, "play") => {
                self.c.acted = true;
                self.end(*self.c.wins.last().unwrap())
            }
            (6, "complete") => {
                self.c.acted = true;
                self.c.visible.fill(None);
                self.c.sticky.fill(None)
            }
            (7, "gate") => {
                self.c.acted = true;
                let s = self.o.begin_clear(0).unwrap();
                self.drain_owner(s)
            }
            (8, "publish") => {
                self.c.acted = true;
                if let Some(&cell) = self.c.plays.first() {
                    self.symbol(cell)
                }
            }
            (9, "deactivate") => {
                self.c.acted = true;
                self.update(0.)
            }
            _ => {}
        }
    }
    fn owner_event(&mut self, event: p::Event) {
        match event {
            p::Event::Created(h) => {
                self.c.handles.push(h);
                self.capture("created", Some(h.value() as u64))
            }
            p::Event::Gate(h) => {
                self.capture("gate", Some(h.value() as u64));
                self.action("gate", Some(h));
                let ids = self
                    .c
                    .renderer
                    .iter_mut()
                    .filter(|(v, _, f)| *v == h && !*f)
                    .map(|(_, id, f)| {
                        *f = true;
                        *id
                    })
                    .collect::<Vec<_>>();
                for id in ids {
                    self.capture("renderer-gate", Some(id))
                }
            }
            p::Event::Show(h) => {
                self.capture("show", Some(h.value() as u64));
                self.action("show", Some(h))
            }
            p::Event::Complete(h) => {
                self.capture("complete", Some(h.value() as u64));
                self.action("complete", Some(h))
            }
            p::Event::EndResult(_) | p::Event::ClearBody(_) => {}
            p::Event::EndDelay { .. } | p::Event::EndBody(_) => unreachable!(),
        }
    }
    fn drain_owner(&mut self, s: p::Scope) {
        while let Some(e) = self.o.next_event(s).unwrap() {
            self.owner_event(e)
        }
    }
    fn end(&mut self, _win: u64) {
        let s = self.o.begin_end(0, &self.key()).unwrap();
        self.drain_owner(s)
    }
    fn select(&self) -> Vec<a::Selected> {
        let mut selected = Vec::new();
        let mask = self.mask();
        let cols = (0..25)
            .filter(|i| mask & (1 << i) != 0)
            .fold(0u32, |v, i| v | (1 << (i % 5)));
        for i in 0..25 {
            if mask & (1 << i) == 0 || self.variant() == 2 || self.variant() == 5 && i != 1 {
                continue;
            }
            if let Some(symbol) = self.c.sticky[i].or(self.c.visible[i]) {
                if !selected.iter().any(|v: &a::Selected| v.symbol == symbol) {
                    let delay = if self.c.mode % 2 == 0 { 0. } else { 0.05 }
                        * f64::from((cols & ((1 << (i % 5 + 1)) - 1)).count_ones());
                    selected.push(a::Selected {
                        symbol,
                        position: i as u8,
                        delay,
                    })
                }
            }
        }
        selected
    }
    fn start(&mut self) {
        let saved = self.c.current;
        self.c.uid += 1;
        self.c.current = self.c.uid;
        let win = self.c.uid;
        self.c.wins.push(win);
        let phase = [Some(4), Some(9), None, Some(2)][usize::from(self.c.mode / 4 % 4)];
        let duration = match self.c.mode % 4 {
            0 => f::Duration::Undefined,
            1 => f::Duration::Null,
            2 => f::Duration::Seconds(0.8),
            _ => f::Duration::Seconds(0.),
        };
        let (_, s) = self
            .a
            .begin_start(
                self.o,
                0,
                &self.key(),
                p::Win(win),
                phase,
                f::Config {
                    duration,
                    name: Name(1),
                    bring_to_front: false,
                },
            )
            .unwrap();
        self.drain_parent(s);
        self.c.current = saved
    }
    fn schedule(&mut self, t: Timer, reg: u8, seconds: f64) {
        self.c.callbacks.push(t);
        self.c
            .timers
            .schedule_source(reg, seconds, self.c.callbacks.len() as u32)
            .unwrap();
        self.capture(
            &format!("after:{}", bits(Some(seconds))),
            Some(self.c.current),
        )
    }
    fn drain_parent(&mut self, s: a::Scope) {
        while let Some(e) = self.a.next_event(s, self.o, self.marks).unwrap() {
            match e {
                a::Event::Instance(e) => self.owner_event(e),
                a::Event::Select { .. } => {
                    let selected = self.select();
                    self.a.select_result(s, &selected).unwrap()
                }
                a::Event::SymbolWin {
                    win,
                    selected,
                    idle,
                    ..
                } => {
                    self.capture(
                        &format!(
                            "symbolWin:{}:{}:{}",
                            selected.position,
                            u8::from(idle),
                            bits(Some(selected.delay))
                        ),
                        Some(win.0),
                    );
                    self.action("symbolWin", None)
                }
                a::Event::Schedule {
                    callback,
                    reg,
                    seconds,
                } => self.schedule(Timer::Parent(callback), reg, seconds),
                a::Event::Present {
                    instance,
                    selected,
                    config,
                    ..
                } => {
                    let (cell, scope) = self
                        .f
                        .begin_present(
                            self.o,
                            instance,
                            selected.symbol,
                            selected.position,
                            selected.delay,
                            config,
                            self.c.mode % 3 != 0,
                        )
                        .unwrap();
                    self.drain_cell(scope);
                    self.a.presented_result(s, cell).unwrap()
                }
                a::Event::Observe { cell, .. } => {
                    let scope = self.f.begin_observe(cell).unwrap();
                    self.drain_cell(scope)
                }
                a::Event::Returned {
                    group,
                    instance,
                    gate,
                } => {
                    let win = self.o.view(instance).unwrap().win.0;
                    self.c.returns.push((group, gate));
                    self.capture(&format!("returned:{}", u8::from(gate.is_some())), Some(win));
                    if let Some(h) = gate {
                        if self.o.view(h).unwrap().gate {
                            self.capture("renderer-gate", Some(win))
                        } else {
                            self.c.renderer.push((h, win, false))
                        }
                    }
                }
            }
        }
    }
    fn drain_cell(&mut self, s: f::Scope) {
        while let Some(e) = self.f.next_event(s, self.o).unwrap() {
            match e {
                f::Event::Activate { symbol, .. } => {
                    self.c.refs[symbol.0 as usize - 1] += 1;
                    self.capture(&format!("activate:{}", symbol.0), None)
                }
                f::Event::Play { cell, symbol, .. } => {
                    self.c.plays.push(cell);
                    self.capture(&format!("play:{}", symbol.0), None);
                    self.action("play", None);
                    if self.c.mode % 5 == 0 {
                        self.symbol(cell)
                    }
                    self.f
                        .play_result(
                            s,
                            Some(f64::from(symbol.0) * 0.2),
                            symbol.0 == 1 && self.c.mode % 3 == 0,
                        )
                        .unwrap()
                }
                f::Event::Schedule {
                    callback,
                    reg,
                    seconds,
                } => self.schedule(Timer::Cell(callback), reg, seconds),
                f::Event::Publish { win, position, .. } => {
                    self.capture(&format!("publish:{position}"), Some(win.0));
                    self.action("publish", None)
                }
                f::Event::Deactivate { symbol, .. } => {
                    self.c.refs[symbol.0 as usize - 1] -= 1;
                    self.capture(&format!("deactivate:{}", symbol.0), None);
                    self.action("deactivate", None)
                }
                f::Event::Complete(cell) => {
                    if let Some(scope) = self.a.begin_cell_done(cell).unwrap() {
                        self.drain_parent(scope)
                    }
                }
                f::Event::Returned(_) => {}
            }
        }
    }
    fn symbol(&mut self, cell: f::Cell) {
        if let Some(s) = self.f.begin_symbol_done(cell).unwrap() {
            self.drain_cell(s)
        }
    }
    fn update(&mut self, dt: f64) {
        let mut cursor = Cursor::new(0, dt).unwrap();
        while let Some(id) = self.c.timers.next_expired(&mut cursor) {
            match self.c.callbacks[id as usize - 1] {
                Timer::Parent(callback) => {
                    if let Some(s) = self.a.begin_timer(callback).unwrap() {
                        self.drain_parent(s)
                    }
                }
                Timer::Cell(callback) => {
                    if let Some(s) = self.f.begin_timer(callback).unwrap() {
                        self.drain_cell(s)
                    }
                }
            }
        }
    }
}
fn with_runtime<R>(mode: u8, policy: u8, body: impl FnOnce(&mut Runtime<'_>) -> R) -> R {
    let mut os = Box::<Owner>::new_uninit();
    let o = Owner::initialize(&mut os).unwrap();
    o.register(
        0,
        p::Config {
            duration: match mode % 4 {
                2 => Some(0.8),
                3 => Some(0.),
                _ => None,
            },
            has_end_duration: false,
            indefinite: false,
        },
    )
    .unwrap();
    let mut as_ = Box::<Starts>::new_uninit();
    let a = Starts::initialize(&mut as_).unwrap();
    let mut fs = Box::<Flow>::new_uninit();
    let f = Flow::initialize(&mut fs).unwrap();
    let mut ms = Box::<Marks<3>>::new_uninit();
    let marks = Marks::initialize(&mut ms).unwrap();
    let mut visible = [None; 25];
    visible[0] = Some(Symbol(1));
    visible[1] = Some(Symbol(2));
    visible[2] = Some(Symbol(1));
    visible[5] = Some(Symbol(3));
    let mut sticky = [None; 25];
    if mode / 4 % 6 == 3 {
        sticky[1] = Some(Symbol(1))
    }
    let mut rt = Runtime {
        o,
        a,
        f,
        marks,
        c: Context {
            mode,
            policy,
            acted: false,
            uid: 4294967300,
            current: 0,
            wins: vec![],
            handles: vec![],
            plays: vec![],
            refs: [0; 3],
            visible,
            sticky,
            timers: TimerPool::new(),
            callbacks: vec![],
            renderer: vec![],
            trace: vec![],
            returns: vec![],
        },
    };
    body(&mut rt)
}
fn run(mode: u8, policy: u8) -> Vec<String> {
    with_runtime(mode, policy, |r| {
        r.capture("initial", None);
        r.start();
        r.start();
        for command in [
            "u,0", "u,0.1", "s,1", "u,0.2", "s,2", "u,0.8", "s,3", "u,0.5", "u,0", "end", "u,2",
            "u,0",
        ] {
            let p = command.split(',').collect::<Vec<_>>();
            match p[0] {
                "u" => r.update(p[1].parse().unwrap()),
                "s" => {
                    if let Some(&cell) = r.c.plays.get(p[1].parse::<usize>().unwrap() - 1) {
                        r.symbol(cell)
                    }
                }
                "end" => {
                    for w in r.c.wins.clone() {
                        r.end(w)
                    }
                }
                _ => unreachable!(),
            }
            r.capture(command, None)
        }
        r.c.trace.clone()
    })
}
#[test]
fn full_original_symbol_win_start_selection_markers_joins_and_reentrant_returns_match() {
    let mut name = String::new();
    let mut expected = Vec::new();
    let mut cases = 0;
    let mut snapshots = 0;
    for line in include_str!("fixtures/animation_starts/goldens.txt")
        .lines()
        .chain(["case|end"])
    {
        if line.starts_with('#') {
            continue;
        }
        if let Some(next) = line.strip_prefix("case|") {
            if !name.is_empty() {
                let v = name
                    .split(',')
                    .map(|v| v.parse::<u8>().unwrap())
                    .collect::<Vec<_>>();
                let actual = run(v[0], v[1]);
                assert_eq!(actual.len(), expected.len(), "case {name} trace lengths");
                for (i, (a, e)) in actual.iter().zip(&expected).enumerate() {
                    assert_eq!(a, e, "case {name} snapshot{i}")
                }
                cases += 1;
                snapshots += actual.len();
                expected.clear()
            }
            name = next.into()
        } else {
            expected.push(line.to_string())
        }
    }
    assert_eq!((cases, snapshots), (240, 9865));
}
#[test]
fn inline_gate_end_returns_null_and_column_timers_outlive_released_completed_groups() {
    with_runtime(0, 2, |r| {
        r.start();
        assert_eq!(r.c.returns.len(), 1);
        let (g, gate) = r.c.returns[0];
        assert!(gate.is_none());
        assert!(r.a.view(g).unwrap().finished);
        assert!(r.c.timers.live() > 0);
        r.a.release(g, r.o).unwrap();
        r.update(2.);
        r.update(2.);
        r.update(2.);
        assert_eq!(r.marks.busy_columns(), 0);
        assert!(r.a.begin_cell_done(r.c.plays[0]).unwrap().is_none());
    });
    with_runtime(6, 0, |r| {
        r.start();
        let (g, _) = r.c.returns[0];
        assert!(r.a.view(g).unwrap().finished);
        assert!(!r.a.view(g).unwrap().gate_pending);
        r.a.release(g, r.o).unwrap();
    });
}

#[test]
fn actual_retained_bindings_use_full_mask_delays_before_filtering_and_deduplication() {
    use wanted_round::{
        reel_objects::{Bindings, Fresh, Provenance, Registration, Retained},
        renderer_admission as r,
        win_sequence::SummaryBehavior,
    };
    let mut storage = Box::<Retained<8, 2>>::new_uninit();
    let model = Retained::initialize(
        &mut storage,
        &[
            Registration {
                kind: 0,
                preallocate: 2,
            },
            Registration {
                kind: 1,
                preallocate: 1,
            },
        ],
        Provenance::NativePolicy { sha256: [7; 32] },
    )
    .unwrap();
    let fresh = Fresh {
        x: 0.,
        y: 0.,
        z: 0.,
        resting_z: 0.,
        visible: true,
        layer: 0,
        flags: 2,
        stenciled: None,
    };
    let selected = model.checkout(0, fresh).unwrap();
    let other = model.checkout(1, fresh).unwrap();
    let mut bindings = Bindings { cells: [None; 25] };
    bindings.cells[0] = Some(other);
    bindings.cells[1] = Some(selected);
    bindings.cells[4] = Some(selected);
    let cells = r::bound_cells(model, &bindings).unwrap();
    let grids = r::Grids {
        visible: &cells,
        stickied: None,
        sticky_present: 0,
        result_present: None,
    };
    let mut dispatcher = r::Dispatcher::new(r::Catalog {
        wild: 0,
        scatter: 0,
    })
    .unwrap();
    let reg = (0..147)
        .map(|i| r::Registration::from_index(i).unwrap())
        .find(|r| {
            matches!(r.spec().kind, r::Kind::Animation { symbol: 0, .. })
                && r.spec().column_delay == 0.05
        })
        .unwrap();
    let win = r::Win {
        symbol: Some(0),
        mask: 1 | 2 | 16,
        count: 3,
        cents: 100,
        position: None,
    };
    let cursor = dispatcher
        .begin(r::Phase::Idle, SummaryBehavior::Individual, win)
        .unwrap();
    let ctx = r::Context {
        turbo: false,
        autoplay: false,
        super_turbo: false,
        state: r::State::Idle,
        reveal: r::Reveal::Other,
        large_win: false,
        total_factor: 1.,
        tier_offset: 0.,
    };
    let mut samples = 0;
    let frozen = a::select(&dispatcher, reg, &cursor, ctx, &grids, || {
        samples += 1;
        0.37
    })
    .unwrap();
    assert_eq!(samples, 3);
    assert_eq!(
        frozen.as_slice(),
        [a::Selected {
            symbol: Symbol::pooled(selected),
            position: 1,
            delay: 0.1
        }]
    );
    bindings.cells.fill(None);
    assert!(
        r::bound_cells(model, &bindings)
            .unwrap()
            .iter()
            .all(Option::is_none)
    );
    assert_eq!(frozen.as_slice()[0].symbol, Symbol::pooled(selected));
    let cursor = dispatcher
        .begin(r::Phase::Idle, SummaryBehavior::Summary, win)
        .unwrap();
    let mut samples = 0;
    assert!(matches!(
        a::select(&dispatcher, reg, &cursor, ctx, &grids, || {
            samples += 1;
            0.37
        }),
        Err(a::Error::Skipped)
    ));
    assert_eq!(samples, 0);
}

#[test]
fn parameterized_passed_types_keep_reference_identity_with_equal_group_ids() {
    use wanted_round::presentation_marks::Type;
    let mut storage = Box::<Marks<2>>::new_uninit();
    let m = Marks::initialize(&mut storage).unwrap();
    let a = m.passed(101).unwrap();
    let b = m.passed(102).unwrap();
    assert_ne!(a, b);
    assert_eq!(m.passed(101).unwrap(), a);
    assert_eq!(
        Type::singleton(11),
        Err(wanted_round::presentation_marks::Error::Kind)
    );
    let kinds = [Type::SYMBOL_WIN, a, b];
    let mut trace = Vec::new();
    let snapshot = |m: &Marks<2>| {
        let symbols = (1..=2)
            .map(|s| {
                kinds
                    .iter()
                    .map(|&k| u8::from(m.contains(Symbol(s), k).unwrap()).to_string())
                    .collect::<Vec<_>>()
                    .join("")
            })
            .collect::<Vec<_>>()
            .join(",");
        let cols = (0..5)
            .map(|c| m.column_len(c).unwrap().to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!("{symbols}#{cols}#{}", m.busy_columns())
    };
    trace.push(format!("initial|{}", snapshot(m)));
    for op in [
        "p,0,0,1", "p,0,0,2", "p,0,0,1", "p,1,1,0", "d,0,2", "d,0,2", "r,0", "p,0,4,2", "d,0,1",
        "d,0,1", "d,1,0", "d,4,2",
    ] {
        let p = op.split(',').collect::<Vec<_>>();
        let n = p[1..]
            .iter()
            .map(|s| s.parse::<u8>().unwrap())
            .collect::<Vec<_>>();
        match p[0] {
            "p" => m
                .push(Symbol(u16::from(n[0]) + 1), n[1], kinds[n[2] as usize])
                .unwrap(),
            "d" => m.remove_column(n[0], kinds[n[1] as usize]).unwrap(),
            "r" => m.reset_symbol(Symbol(u16::from(n[0]) + 1)).unwrap(),
            _ => unreachable!(),
        }
        trace.push(format!("{op}|{}", snapshot(m)))
    }
    assert_eq!(
        trace.join("\n") + "\n",
        include_str!("fixtures/animation_starts/mark-goldens.txt")
    );
}

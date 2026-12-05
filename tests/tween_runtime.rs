//! Diagnostic full Kc.start/body/end integration with actual property players.
//! Actual retained target transforms/materials, shared players and completion tickets.
//! Traversal/clock are explicit host inputs; not normal Game or native acceptance.
use wanted_round::{
    animation_starts as ast, cell_presentation as cp, presentation_instances as pi,
    presentation_marks::Marks,
    presentation_timers::{Cursor, TimerPool},
    renderer_admission as ra,
    symbol_animation::Symbol,
    symbol_animation::{Name, Scene as _},
    symbol_scene::{
        self as ss, Construction,
        targets::{
            Scene as _,
            pool::{Pool, Ticket},
        },
    },
    tween_ends as te, tween_presentation as tp,
    win_key::Key,
    win_sequence::SummaryBehavior,
};
type Owner = pi::Instances<16, 8, 16, 24, 192, 147, 8>;
type Flow = cp::Bodies<64, 64, 24>;
type Ends = te::Ends<16, 24>;
type Starts = ast::Starts<8, 32, 24, cp::Cell, ra::Registration>;
#[derive(Clone, Copy)]
enum Timer {
    Body(cp::Callback),
    Start(ast::Callback),
}
#[derive(Clone, Copy)]
enum Role {
    Start,
    End(te::End),
}
struct Cell {
    id: cp::Cell,
    role: Role,
    symbol: Symbol,
    group: Option<Ticket>,
    listening: bool,
    ready: bool,
}
struct Runtime {
    owner: Box<Owner>,
    flow: Box<Flow>,
    ends: Box<Ends>,
    starts: Box<Starts>,
    marks: Box<Marks<2>>,
    timers: TimerPool<128, 147>,
    callbacks: Vec<Timer>,
    scene: Box<ss::Graph<2, 8>>,
    named: Box<ss::animators::Animators<2, 16, 32, 24, 8, 8>>,
    players: Box<Pool<2, 2>>,
    cells: Vec<Cell>,
    handles: Vec<pi::Handle>,
    groups: Vec<ast::Group>,
    endings: Vec<te::End>,
    refs: [i32; 2],
    regs: Vec<ra::Registration>,
    events: Vec<(&'static str, u32)>,
    delays: Vec<(te::End, [Option<f64>; 25])>,
    dispatcher: ra::Dispatcher,
    mask: u32,
    grid: [Option<Symbol>; 25],
    early_gate: bool,
}
impl Runtime {
    fn new() -> Self {
        let mut o = Box::<Owner>::new_uninit();
        Owner::initialize(&mut o).unwrap();
        let mut f = Box::<Flow>::new_uninit();
        Flow::initialize(&mut f).unwrap();
        let mut e = Box::<Ends>::new_uninit();
        Ends::initialize(&mut e).unwrap();
        let mut a = Box::<Starts>::new_uninit();
        Starts::initialize(&mut a).unwrap();
        let mut m = Box::<Marks<2>>::new_uninit();
        Marks::initialize(&mut m).unwrap();
        let mut sm = Box::<ss::Graph<2, 8>>::new_uninit();
        let scene = ss::Graph::initialize(&mut sm).unwrap();
        let mut pm = Box::<Pool<2, 2>>::new_uninit();
        let players = Pool::initialize(&mut pm).unwrap();
        for symbol in [Symbol(1), Symbol(2)] {
            let e = scene
                .bind(symbol, Construction::original(Name(0)).unwrap())
                .unwrap();
            scene.set_scale(symbol, [0.8, 1.2, 1.]).unwrap();
            scene
                .material_mut(e)
                .unwrap()
                .set_color([0.2, 0.5, 0.7, 0.9])
                .unwrap();
            players.register(symbol, scene).unwrap();
            players.advance(symbol, 0., scene).unwrap();
        }
        let mut nm = Box::<ss::animators::Animators<2, 16, 32, 24, 8, 8>>::new_uninit();
        let named = ss::animators::Animators::initialize(&mut nm).unwrap();
        for s in [Symbol(1), Symbol(2)] {
            named.register(s).unwrap();
        }
        Self {
            owner: unsafe { o.assume_init() },
            flow: unsafe { f.assume_init() },
            ends: unsafe { e.assume_init() },
            starts: unsafe { a.assume_init() },
            marks: unsafe { m.assume_init() },
            timers: TimerPool::new(),
            callbacks: vec![],
            scene: unsafe { sm.assume_init() },
            players: unsafe { pm.assume_init() },
            named: unsafe { nm.assume_init() },
            cells: vec![],
            handles: vec![],
            groups: vec![],
            endings: vec![],
            refs: [0; 2],
            regs: vec![],
            events: vec![],
            delays: vec![],
            dispatcher: ra::Dispatcher::new(ra::Catalog {
                wild: 1,
                scatter: 15 << 11,
            })
            .unwrap(),
            mask: 23,
            grid: core::array::from_fn(|i| {
                if i < 2 {
                    Some(Symbol(1))
                } else if i == 2 || i == 4 {
                    Some(Symbol(2))
                } else {
                    None
                }
            }),
            early_gate: false,
        }
    }
    fn key(&self) -> Key<192> {
        Key::native(Some(1), self.mask, 3, 100, None, None, None).unwrap()
    }
    fn start(&mut self, index: u8) {
        let reg = ra::Registration::from_index(index).unwrap();
        self.owner
            .register(index, cp::instance_config(reg).unwrap())
            .unwrap();
        self.regs.push(reg);
        let key = self.key();
        let (g, s) = self
            .starts
            .begin_start(&mut *self.owner, index, &key, pi::Win(9001), Some(4), reg)
            .unwrap();
        self.groups.push(g);
        self.drain_start(s)
    }
    fn owner_event(&mut self, event: pi::Event) {
        match event {
            pi::Event::Created(h) => {
                self.handles.push(h);
                self.events.push(("created", h.value()))
            }
            pi::Event::Gate(h) => {
                let v = self.owner.view(h).unwrap();
                if !v.shown && self.owner.config(v.reg).unwrap().duration.is_some() {
                    assert!(self.refs.iter().any(|&n| n > 0));
                    self.early_gate = true
                }
                self.events.push(("gate", h.value()));
                let s = if matches!(
                    ra::Registration::from_index(v.reg).unwrap().spec().kind,
                    ra::Kind::Animation { .. }
                ) {
                    self.owner.begin_end(v.reg, &self.key()).unwrap()
                } else {
                    self.owner.begin_custom_end(v.reg, &self.key()).unwrap()
                };
                self.drain_owner(s)
            }
            pi::Event::Show(h) => self.events.push(("show", h.value())),
            pi::Event::Complete(h) => self.events.push(("complete", h.value())),
            pi::Event::EndBody(h) => {
                let r = ra::Registration::from_index(self.owner.view(h).unwrap().reg).unwrap();
                let (id, s) = self
                    .ends
                    .begin_body(&mut *self.owner, h, r, pi::Win(9001), self.mask)
                    .unwrap();
                self.endings.push(id);
                self.drain_end(s)
            }
            pi::Event::EndResult(Some(h)) => {
                assert!(!self.owner.view(h).unwrap().mapped)
            }
            other => panic!("{other:?}"),
        }
    }
    fn drain_owner(&mut self, s: pi::Scope) {
        while let Some(event) = self.owner.next_event(s).unwrap() {
            self.owner_event(event)
        }
    }
    fn schedule(&mut self, r: u8, seconds: f64, callback: Timer) {
        let tag = self.callbacks.len() as u32;
        self.callbacks.push(callback);
        self.timers.schedule(r, seconds, tag).unwrap()
    }
    fn drain_start(&mut self, s: ast::Scope) {
        while let Some(event) = self
            .starts
            .next_event(s, &mut *self.owner, &mut *self.marks)
            .unwrap()
        {
            match event {
                ast::Event::Instance(e) => self.owner_event(e),
                ast::Event::Select { instance, .. } => {
                    let reg = ra::Registration::from_index(self.owner.view(instance).unwrap().reg)
                        .unwrap();
                    let cells = self.grid.map(|s| {
                        s.map(|s| ra::Cell {
                            object: s.0,
                            symbol: 1,
                        })
                    });
                    let grids = ra::Grids {
                        visible: &cells,
                        stickied: None,
                        sticky_present: 0,
                        result_present: None,
                    };
                    let cursor = self
                        .dispatcher
                        .begin(
                            ra::Phase::Wins,
                            SummaryBehavior::Individual,
                            ra::Win {
                                symbol: Some(1),
                                mask: self.mask,
                                count: 3,
                                cents: 100,
                                position: None,
                            },
                        )
                        .unwrap();
                    let context = ra::Context {
                        turbo: !matches!(reg.index(), 119 | 122),
                        autoplay: false,
                        super_turbo: matches!(reg.index(), 121 | 124),
                        state: ra::State::Other,
                        reveal: if reg.spec().column_delay > 0. || reg.index() % 7 == 6 {
                            ra::Reveal::FullDuel
                        } else {
                            ra::Reveal::Other
                        },
                        large_win: false,
                        total_factor: 1.,
                        tier_offset: 0.,
                    };
                    let selected =
                        ast::select(&self.dispatcher, reg, &cursor, context, &grids, || 0.75)
                            .unwrap();
                    assert_eq!(
                        selected.as_slice().len(),
                        2,
                        "start deduplicates actual aliases"
                    );
                    self.starts.select_result(s, selected.as_slice()).unwrap();
                }
                ast::Event::SymbolWin { .. } => {}
                ast::Event::Schedule {
                    callback,
                    reg,
                    seconds,
                } => self.schedule(reg, seconds, Timer::Start(callback)),
                ast::Event::Present {
                    instance,
                    selected,
                    config,
                    ..
                } => {
                    let (cell, body) = self
                        .flow
                        .begin_present(
                            &mut *self.owner,
                            instance,
                            config,
                            pi::Win(9001),
                            selected.symbol,
                            selected.position,
                            selected.delay,
                            true,
                        )
                        .unwrap();
                    self.cells.push(Cell {
                        id: cell,
                        role: Role::Start,
                        symbol: selected.symbol,
                        group: None,
                        listening: false,
                        ready: false,
                    });
                    self.drain_body(body);
                    self.starts.presented_result(s, cell).unwrap()
                }
                ast::Event::Observe { cell, .. } => {
                    let body = self.flow.begin_observe(cell).unwrap();
                    self.drain_body(body)
                }
                ast::Event::Returned { gate, .. } => assert!(gate.is_some()),
            }
        }
    }
    fn cell_index(&self, c: cp::Cell) -> usize {
        self.cells.iter().position(|v| v.id == c).unwrap()
    }
    fn drain_named(&mut self, scope: wanted_round::symbol_animation::Scope) {
        while let Some(wanted_round::symbol_animation::Event::Complete(tag)) =
            self.named.next_event(scope, &mut *self.scene).unwrap()
        {
            let c = self.cells[tag as usize - 1].id;
            if let Some(s) = self.flow.begin_animation_done(c).unwrap() {
                self.drain_body(s)
            }
        }
    }
    fn drain_completions(&mut self, target: usize) {
        while let Some(done) = self
            .players
            .next_completion(Symbol(target as u16 + 1))
            .unwrap()
        {
            let i = self
                .cells
                .iter()
                .position(|c| c.symbol.0 as usize == target + 1 && c.group == Some(done.ticket))
                .unwrap();
            self.cells[i].ready = true;
            if self.cells[i].listening {
                if let Some(s) = self.flow.begin_tween_done(self.cells[i].id).unwrap() {
                    self.drain_body(s)
                }
            }
        }
    }
    fn drain_body(&mut self, s: cp::Scope) {
        while let Some(event) = self.flow.next_event(s, &mut *self.owner).unwrap() {
            match event {
                cp::Event::Schedule {
                    callback,
                    reg,
                    seconds,
                } => self.schedule(reg, seconds, Timer::Body(callback)),
                cp::Event::Publish { cell, .. } => self
                    .events
                    .push(("publish", self.cell_index(cell) as u32 + 1)),
                cp::Event::Activate { symbol, .. } => self.refs[symbol.0 as usize - 1] += 1,
                cp::Event::Play {
                    cell,
                    symbol,
                    name,
                    delay,
                } => {
                    let tag = self.cell_index(cell) as u32 + 1;
                    let call = self
                        .named
                        .begin_play(
                            symbol,
                            name,
                            delay,
                            wanted_round::tile_animation::Future::Observed(tag),
                        )
                        .unwrap();
                    self.drain_named(call);
                    let duration = self.named.symbols().state(symbol).unwrap().duration;
                    let looping = self.named.requested_loop(symbol, name).unwrap();
                    self.flow.animation_result(s, duration, looping).unwrap();
                }
                cp::Event::ResolveTarget { cell, symbol, .. } => self
                    .flow
                    .target_result(cell, Some(tp::Target(u32::from(symbol.0))))
                    .unwrap(),
                cp::Event::Tween {
                    cell,
                    target,
                    batch,
                } => {
                    let index = target.0 as usize - 1;
                    let group = self
                        .players
                        .begin_unarmed(Symbol(index as u16 + 1), batch.as_slice(), &mut *self.scene)
                        .unwrap();
                    let at = self.cell_index(cell);
                    self.cells[at].group = Some(group);
                    self.drain_completions(index);
                    self.players.arm_begin(group).unwrap();
                    let playback = if self.cells[self.cell_index(cell)].ready {
                        tp::Playback::Ready
                    } else {
                        tp::Playback::Pending
                    };
                    self.flow.play_return(cell, playback).unwrap()
                }
                cp::Event::Subscribe(cell) => {
                    let at = self.cell_index(cell);
                    self.cells[at].listening = true;
                    if self.cells[self.cell_index(cell)].ready {
                        if let Some(s) = self.flow.begin_tween_done(cell).unwrap() {
                            self.drain_body(s)
                        }
                    }
                }
                cp::Event::Deactivate { symbol, .. } => self.refs[symbol.0 as usize - 1] -= 1,
                cp::Event::Returned { .. } => {}
                cp::Event::Complete(cell) => match self.cells[self.cell_index(cell)].role {
                    Role::Start => {
                        if let Some(s) = self.starts.begin_cell_done(cell).unwrap() {
                            self.drain_start(s)
                        }
                    }
                    Role::End(end) => {
                        if let Some(s) = self
                            .ends
                            .begin_done(
                                end,
                                match cell {
                                    cp::Cell::Tween(c) => c,
                                    _ => panic!(),
                                },
                            )
                            .unwrap()
                        {
                            self.drain_end(s)
                        }
                    }
                },
            }
        }
    }
    fn drain_end(&mut self, s: te::Scope) {
        while let Some(event) = self.ends.next_event(s, &mut *self.owner).unwrap() {
            match event {
                te::Event::Select {
                    end,
                    registration,
                    phase,
                    mask,
                    ..
                } => {
                    assert_eq!(phase, Some(4));
                    let delays =
                        wanted_round::presentation_grid::Timing::registration(registration)
                            .unwrap()
                            .delays(mask, || 0.75)
                            .unwrap();
                    self.delays.push((end, delays));
                    self.ends.grid_result(end, te::Grid(1)).unwrap()
                }
                te::Event::Read { end, position, .. } => {
                    let delay = self.delays.iter().find(|v| v.0 == end).unwrap().1
                        [position as usize]
                        .unwrap();
                    self.ends
                        .read_result(
                            end,
                            self.grid[position as usize].map(|symbol| (symbol, delay)),
                        )
                        .unwrap()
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
                    let (cell, body) = self
                        .flow
                        .tweens
                        .begin_end_cell(
                            &mut *self.owner,
                            instance,
                            registration,
                            win,
                            symbol,
                            position,
                            delay,
                        )
                        .unwrap();
                    let raw = cell;
                    let cell = cp::Cell::Tween(raw);
                    self.cells.push(Cell {
                        id: cell,
                        role: Role::End(end),
                        symbol,
                        group: None,
                        listening: false,
                        ready: false,
                    });
                    self.drain_body(cp::Scope::Tween(body));
                    self.ends.cell_return(end, raw).unwrap()
                }
                te::Event::Observe { cell, .. } => {
                    let body = self.flow.begin_observe(cp::Cell::Tween(cell)).unwrap();
                    self.drain_body(body)
                }
                te::Event::Instance(e) => self.owner_event(e),
            }
        }
    }
    fn tick(&mut self, dt: f64) {
        for reg in self.regs.clone() {
            let mut cur = Cursor::new(reg.index(), dt).unwrap();
            while let Some(tag) = self.timers.next_expired(&mut cur) {
                match self.callbacks[tag as usize] {
                    Timer::Body(cell) => {
                        if let Some(s) = self.flow.begin_timer(cell).unwrap() {
                            self.drain_body(s)
                        }
                    }
                    Timer::Start(callback) => {
                        if let Some(s) = self.starts.begin_timer(callback).unwrap() {
                            self.drain_start(s)
                        }
                    }
                }
            }
        }
        for target in 0..2 {
            let scope = self
                .named
                .begin_update(Symbol(target as u16 + 1), dt)
                .unwrap();
            self.drain_named(scope);
            self.players
                .advance(Symbol(target as u16 + 1), dt, &mut *self.scene)
                .unwrap();
            self.drain_completions(target);
            self.players.park(Symbol(target as u16 + 1)).unwrap();
        }
    }
    fn verify_release(&mut self) {
        assert_eq!(self.refs, [0; 2]);
        for cell in &self.cells {
            self.flow.release(cell.id, &mut *self.owner).unwrap()
        }
        for end in &self.endings {
            assert!(self.ends.finished(*end).unwrap());
            self.ends.release(*end, &mut *self.owner).unwrap()
        }
        for group in &self.groups {
            self.starts.release(*group, &mut *self.owner).unwrap()
        }
        while let Some(h) = self.owner.next_releasable() {
            self.owner.release(h).unwrap()
        }
        assert_eq!(self.owner.active_after(0), None);
        assert_eq!(self.marks.busy_columns(), 0);
    }
}
#[test]
fn pulse_override_opens_gate_before_show_but_empty_end_waits_for_actual_updates() {
    let mut r = Runtime::new();
    r.start(11);
    let h = r.handles[0];
    assert!(!r.owner.view(h).unwrap().shown);
    // Both frozen selections share their real targets with the four end visits.
    assert_eq!(r.cells.len(), 2);
    for _ in 0..8 {
        r.tick(0.016)
    }
    assert!(r.early_gate);
    let v = r.owner.view(h).unwrap();
    assert!(v.gate && !v.gate_alive && v.end_waiting && !v.shown && !v.complete);
    assert!(r.players.active_players() > 0);
    let mut saw_end_wait = false;
    for _ in 0..80 {
        r.tick(0.016);
        let v = r.owner.view(h).unwrap();
        if v.shown && !v.complete {
            saw_end_wait = true;
            assert!(r.refs.iter().any(|&n| n > 0));
            r.tick(0.);
        }
    }
    assert!(
        saw_end_wait,
        "empty end waits for an actual subsequent object update"
    );
    assert!(r.owner.view(h).unwrap().complete);
    assert_eq!(
        r.cells.len(),
        6,
        "end visits aliases without start deduplication"
    );
    for symbol in [Symbol(1), Symbol(2)] {
        let s = r.players.state(symbol).unwrap();
        assert_eq!(s.scale, [0.8, 1.2, 1., 1.]);
        assert_eq!(s.color, [1., 1., 1., 0.9]);
        assert!(r.players.park(symbol).unwrap())
    }
    r.verify_release();
}
#[test]
fn overlapping_full_duel_classes_share_real_targets_and_keep_independent_tails() {
    let mut r = Runtime::new();
    r.start(12);
    r.start(13);
    assert_eq!(r.cells.len(), 4);
    assert_eq!(r.players.active_players(), 2);
    let h = r.handles.clone();
    for _ in 0..50 {
        r.tick(0.016)
    }
    assert!(r.owner.view(h[0]).unwrap().complete);
    assert!(
        !r.owner.view(h[1]).unwrap().complete,
        "late glow has its own actual property future"
    );
    assert!(r.players.active_players() > 0);
    for _ in 0..130 {
        r.tick(0.016)
    }
    assert!(h.iter().all(|&h| r.owner.view(h).unwrap().complete));
    assert_eq!(r.cells.len(), 12);
    for symbol in [Symbol(1), Symbol(2)] {
        assert_eq!(r.players.state(symbol).unwrap().color, [1., 1., 1., 0.9]);
        assert!(r.players.park(symbol).unwrap())
    }
    r.verify_release();
}

#[test]
fn every_global_color_tween_uses_real_selection_properties_and_null_end() {
    for reg in 119..=125 {
        let mut r = Runtime::new();
        r.start(reg);
        let h = r.handles[0];
        assert!(
            !r.owner.view(h).unwrap().gate,
            "even duration-zero tweens await an object update"
        );
        assert_eq!(r.cells.len(), 2);
        for _ in 0..50 {
            r.tick(0.016)
        }
        assert!(r.owner.view(h).unwrap().complete);
        assert_eq!(r.cells.len(), 2, "null end has no cell traversal");
        let rgb = if (122..=124).contains(&reg) { 0.3 } else { 1. };
        for symbol in [Symbol(1), Symbol(2)] {
            assert_eq!(r.players.state(symbol).unwrap().color, [rgb, rgb, rgb, 0.9]);
            assert_eq!(r.players.state(symbol).unwrap().scale, [0.8, 1.2, 1., 1.]);
            assert!(r.players.park(symbol).unwrap())
        }
        r.verify_release();
    }
}

#[test]
fn named_animation_and_tween_share_one_start_owner_but_keep_independent_real_futures() {
    let mut r = Runtime::new();
    r.start(7);
    r.start(11);
    let hs = r.handles.clone();
    assert_eq!(r.cells.len(), 4);
    assert!(
        r.cells
            .iter()
            .any(|c| matches!(c.id, cp::Cell::Animation(_)))
    );
    assert!(r.cells.iter().any(|c| matches!(c.id, cp::Cell::Tween(_))));
    for _ in 0..40 {
        r.tick(0.016)
    }
    assert!(r.owner.view(hs[1]).unwrap().complete);
    assert!(
        !r.owner.view(hs[0]).unwrap().complete,
        "actual42-frame35fps clip still running"
    );
    assert!(r.refs.iter().any(|&n| n > 0));
    for _ in 0..100 {
        r.tick(0.016)
    }
    assert!(hs.iter().all(|&h| r.owner.view(h).unwrap().complete));
    r.verify_release();
}

#[test]
fn requested_loop_policy_stays_independent_of_an_effective_looping_override() {
    let mut r = Runtime::new();
    r.named.set_override(Symbol(1), Some(Name(21))).unwrap();
    r.start(7);
    assert!(!r.named.requested_loop(Symbol(1), Name(1)).unwrap());
    for _ in 0..100 {
        r.tick(0.016)
    }
    assert!(r.owner.view(r.handles[0]).unwrap().complete);
    assert_eq!(r.refs, [0, 0]);
    let mut handles = [wanted_round::symbol_animation::Handle::EMPTY; 16];
    let count = r
        .named
        .symbols()
        .mapped_handles(Symbol(1), &mut handles)
        .unwrap();
    assert_eq!(count, 1);
    let before = r.named.symbols().tile_snapshot(handles[0]).unwrap();
    for _ in 0..10 {
        r.tick(0.016)
    }
    let after = r.named.symbols().tile_snapshot(handles[0]).unwrap();
    assert_ne!(
        format!("{before:?}"),
        format!("{after:?}"),
        "actual looping artwork continues after the request's independent gate"
    );
    r.verify_release();
}

use wanted_round::{
    line_presentation::{
        Event as ActorEvent,
        owners::{Event, Handle, Material, OwnerStore, Owners, SharedOwners},
        storage::{Dense, Shared, Storage},
    },
    win_key::Key,
    win_presentation::LineVariant,
};
type Owner<P> = OwnerStore<16, 16, 32, 192, P>;
const VARIANTS: [LineVariant; 7] = [
    LineVariant::Normal,
    LineVariant::SuperTurbo,
    LineVariant::TurboResult,
    LineVariant::TurboTrain,
    LineVariant::NormalMultiplier,
    LineVariant::TurboMultiplier,
    LineVariant::ManualIdle,
];
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        let x = self.0[0];
        self.0 = &self.0[1..];
        x
    }
    fn short(&mut self) -> u16 {
        let x = u16::from_le_bytes(self.0[..2].try_into().unwrap());
        self.0 = &self.0[2..];
        x
    }
    fn long(&mut self) -> u64 {
        let x = u64::from_le_bytes(self.0[..8].try_into().unwrap());
        self.0 = &self.0[8..];
        x
    }
    fn float(&mut self) -> f64 {
        f64::from_bits(self.long())
    }
    fn ids(&mut self) -> Vec<u16> {
        let n = self.short();
        (0..n).map(|_| self.short()).collect()
    }
    fn state(&mut self) -> Snapshot {
        let n = self.byte();
        let instances = (0..n)
            .map(|_| {
                (
                    self.byte(),
                    self.long(),
                    self.long(),
                    if self.byte() != 0 {
                        Some(self.float())
                    } else {
                        None
                    },
                )
            })
            .collect();
        let durations = std::array::from_fn(|_| self.float());
        let lists = std::array::from_fn(|_| self.ids());
        let count = self.short();
        let unique = self.short();
        let values: Vec<[f64; 4]> = (0..unique)
            .map(|_| std::array::from_fn(|_| self.float()))
            .collect();
        let poses = (0..count).map(|_| values[self.short() as usize]).collect();
        Snapshot {
            instances,
            durations,
            lists,
            poses,
        }
    }
    fn frame(&mut self) -> Frame {
        let updates = self.ids();
        let n = self.short();
        let events = (0..n)
            .map(|_| Expected {
                kind: self.byte(),
                id: self.byte(),
                path: self.byte(),
                where_: self.short(),
                state: self.state(),
            })
            .collect();
        Frame {
            updates,
            events,
            state: self.state(),
        }
    }
}
#[derive(Clone, Debug)]
struct Snapshot {
    instances: Vec<(u8, u64, u64, Option<f64>)>,
    durations: [f64; 2],
    lists: [Vec<u16>; 4],
    poses: Vec<[f64; 4]>,
}
struct Expected {
    kind: u8,
    id: u8,
    path: u8,
    where_: u16,
    state: Snapshot,
}
struct Frame {
    updates: Vec<u16>,
    events: Vec<Expected>,
    state: Snapshot,
}
struct Record {
    handle: Handle,
    cache: (u8, u64, u64, Option<f64>),
}
struct Harness<P: Storage> {
    owners: Box<Owner<P>>,
    peak_materials: usize,
    full_grid: bool,
    variants: [LineVariant; 2],
    paths: usize,
    policy: u8,
    ledger: Vec<Record>,
    poses: Vec<[f64; 4]>,
    events: Vec<Expected>,
    at: usize,
    updates: Vec<u16>,
    gate_action: bool,
    remove_action: bool,
    nested: bool,
    label: String,
}
impl<P: Storage> Harness<P> {
    fn new(v: usize, paths: usize, policy: u8) -> Self {
        let mut storage = Box::<Owner<P>>::new_uninit();
        Owner::<P>::initialize(&mut storage).unwrap();
        let owners = unsafe { storage.assume_init() };
        Self {
            owners,
            peak_materials: 0,
            full_grid: false,
            variants: [VARIANTS[v], VARIANTS[(v + 1) % 7]],
            paths,
            policy,
            ledger: vec![],
            poses: vec![],
            events: vec![],
            at: 0,
            updates: vec![],
            gate_action: false,
            remove_action: false,
            nested: false,
            label: String::new(),
        }
    }
    fn key(&self, bank: usize, role: u8) -> Key<192> {
        Key::native(
            Some(3),
            if self.full_grid { (1 << 25) - 1 } else { 31 },
            if bank == 0 && role == 0 {
                match self.policy {
                    7 => 0,
                    8 => 75,
                    _ => 5,
                }
            } else {
                5
            },
            if role == 1 { 101 } else { 100 },
            None,
            None,
            Some(&[]),
        )
        .unwrap()
    }
    fn id(&self, h: Handle) -> u16 {
        self.ledger.iter().position(|r| r.handle == h).unwrap() as u16
    }
    fn sample(&mut self) -> Snapshot {
        let mut instances = vec![];
        for r in &mut self.ledger {
            if let Some(v) = self.owners.view(r.handle) {
                r.cache = (
                    1 | u8::from(v.state.shown) * 2
                        | u8::from(v.state.gate_ready) * 4
                        | u8::from(v.state.removed) * 8
                        | u8::from(v.mapped) * 16
                        | u8::from(v.active) * 32
                        | u8::from(!v.creating) * 64,
                    v.attached,
                    v.members,
                    v.run_duration,
                );
                for path in 0..15 {
                    for segment in 0..4 {
                        let m = Material {
                            handle: r.handle,
                            path,
                            segment,
                        };
                        if let Some(rank) = self.owners.material_rank(m) {
                            let i = rank as usize - 1;
                            if self.poses.len() <= i {
                                self.poses.resize(i + 1, [f64::NAN; 4])
                            }
                            let t = v
                                .actor
                                .tween_values(path as usize, segment as usize)
                                .unwrap();
                            let p = v.actor.pose(path as usize, segment as usize).unwrap();
                            self.poses[i] = [t[0], t[1], p.progress, f64::from(p.direction)]
                        }
                    }
                }
            }
            instances.push(r.cache);
        }
        let mut lists: [Vec<u16>; 4] = std::array::from_fn(|_| vec![]);
        for bank in 0..2 {
            let mut rank = 0;
            while let Some((_, next)) = self.owners.next_member_after(self.variants[bank], rank) {
                lists[bank].push(next as u16 - 1);
                rank = next
            }
        }
        let mut rank = 0;
        while let Some((h, next)) = self.owners.next_active_after(rank) {
            lists[2].push(self.id(h));
            rank = next
        }
        rank = 0;
        while let Some((_, next)) = self.owners.next_attached_after(rank) {
            lists[3].push(next as u16 - 1);
            rank = next
        }
        Snapshot {
            instances,
            durations: self.variants.map(|v| self.owners.max_duration(v)),
            lists,
            poses: self.poses.clone(),
        }
    }
    fn compare(&mut self, expected: &Snapshot) {
        let actual = self.sample();
        assert_eq!(
            actual.durations, expected.durations,
            "{} mapped max duration",
            self.label
        );
        assert_eq!(
            actual.instances, expected.instances,
            "{} instances",
            self.label
        );
        assert_eq!(
            actual.lists, expected.lists,
            "{} membership/active/attachment order",
            self.label
        );
        assert_eq!(
            actual.poses.len(),
            expected.poses.len(),
            "{} material count",
            self.label
        );
        for (i, (a, b)) in actual.poses.iter().zip(&expected.poses).enumerate() {
            for (j, (a, b)) in a.iter().zip(b).enumerate() {
                assert!(
                    (a - b).abs() < 1e-12,
                    "{} material{i} component{j}: {a} vs {b}",
                    self.label
                )
            }
        }
    }
    fn event(&mut self, event: Event) {
        let (kind, h, path) = match event {
            Event::Area { handle, path } => (2, handle, path),
            Event::Actor { handle, event } => (
                if event == ActorEvent::GateReady { 0 } else { 1 },
                handle,
                255,
            ),
        };
        let id = self.id(h) as u8;
        let where_ = self
            .owners
            .location()
            .and_then(|m| self.owners.material_rank(m))
            .map_or(65535, |r| r as u16 - 1);
        assert!(
            self.at < self.events.len(),
            "{} unexpected event {kind}/{id}/{path}/{where_}",
            self.label
        );
        let e = &self.events[self.at];
        assert_eq!(
            (kind, id, path, where_),
            (e.kind, e.id, e.path, e.where_),
            "{} callback {}",
            self.label,
            self.at
        );
        let state = e.state.clone();
        self.at += 1;
        self.compare(&state);
        if self.policy == 2 && id == 0 && kind == 0 && !self.gate_action {
            self.gate_action = true;
            self.start(0, 0)
        }
        if (self.policy == 2 || self.policy == 3) && id == 0 && kind == 1 && !self.remove_action {
            self.remove_action = true;
            self.start(0, 0)
        }
        if self.policy == 6 && id == 0 && kind == 0 && !self.gate_action {
            self.gate_action = true;
            self.owners.clear(self.variants[0]).unwrap();
            self.start(0, 1)
        }
        if self.policy == 5
            && id == 0
            && kind == 2
            && path == if self.paths == 1 { 0 } else { 1 }
            && !self.nested
        {
            self.nested = true;
            self.start(0, 1);
            self.start(1, 1)
        }
    }
    fn commands(&mut self) {
        let scope = self.owners.current_call().unwrap();
        while let Some(e) = self.owners.next_call_event(scope).unwrap() {
            self.event(e)
        }
    }
    fn start(&mut self, bank: usize, role: u8) {
        let key = self.key(bank, role);
        let mut rows = [[4; 5]; 15];
        rows[..self.paths].fill([0; 5]);
        if self.full_grid {
            rows = wanted_round::game::LINES.map(|r| r.map(|v| v as u8));
        }
        let count = if bank == 0 && role == 0 {
            match self.policy {
                7 => 0,
                8 => 75,
                _ => 5,
            }
        } else {
            5
        };
        let h = self
            .owners
            .start(
                self.variants[bank],
                &key,
                if self.full_grid { (1 << 25) - 1 } else { 31 },
                count,
                rows,
            )
            .unwrap();
        self.peak_materials = self.peak_materials.max(self.owners.material_leases());
        self.ledger.push(Record {
            handle: h,
            cache: (0, 0, 0, None),
        });
        self.commands()
    }
    fn end(&mut self, role: u8) {
        let key = self.key(0, role);
        if self
            .owners
            .end_key(self.variants[0], &key)
            .unwrap()
            .is_some()
        {
            self.commands()
        }
    }
    fn update(&mut self, bank: usize, delta: f64) {
        self.owners
            .begin_update(self.variants[bank], delta)
            .unwrap();
        loop {
            let e = self
                .owners
                .next_event_with_materials(|_, rank| self.updates.push(rank as u16 - 1))
                .unwrap();
            let Some(e) = e else { break };
            self.event(e)
        }
    }
    fn expect(&mut self, frame: Frame) {
        self.events = frame.events;
        self.at = 0;
        self.updates.clear()
    }
    fn finish(&mut self, expected: &Snapshot, updates: &[u16]) {
        assert_eq!(
            self.at,
            self.events.len(),
            "{} missing callback",
            self.label
        );
        self.compare(expected);
        assert_eq!(
            self.updates, updates,
            "{} shader traversal order",
            self.label
        );
        while let Some(h) = self.owners.next_releasable() {
            self.owners.release(h).unwrap()
        }
    }
}
#[test]
fn literal_shared_registration_replacements_clears_timers_nested_factories_and_snapshots() {
    original_fixture::<Dense<16>>(false);
}
#[test]
fn shared_material_pool_matches_the_same_378_original_owner_cases() {
    original_fixture::<Shared<512>>(false);
}
#[test]
fn shared_pool_full_grid_matches_21_original_cases_with_all60_real_materials_per_actor() {
    original_fixture::<Shared<256>>(true);
}
fn original_fixture<P: Storage>(full_grid: bool) {
    let bytes: &[u8] = if full_grid {
        include_bytes!("fixtures/line_material_pool/source-owners.bin")
    } else {
        include_bytes!("fixtures/line_owners/source-owners.bin")
    };
    assert_eq!(&bytes[..8], b"WLOWN002");
    let mut r = Reader(&bytes[8..]);
    let cases = r.short();
    assert_eq!(cases, if full_grid { 21 } else { 378 });
    let mut frames = 0;
    let mut callbacks = 0;
    let mut peak = 0;
    for case in 0..cases {
        let v = r.byte() as usize;
        assert_eq!(r.byte() as usize, (v + 1) % 7);
        let paths = r.byte() as usize;
        let policy = r.byte();
        let cadlen = r.byte();
        let count = r.short();
        let cadence: Vec<_> = (0..cadlen).map(|_| r.float()).collect();
        let mut h = Harness::<P>::new(v, paths, policy);
        h.full_grid = full_grid;
        let initial = r.frame();
        let state = initial.state.clone();
        let updates = initial.updates.clone();
        callbacks += initial.events.len();
        h.expect(initial);
        h.label = format!("case{case}/v{v}/paths{paths}/policy{policy}/initial");
        h.start(0, 0);
        h.start(1, 0);
        h.finish(&state, &updates);
        for frame in 0..count {
            let expected = r.frame();
            let state = expected.state.clone();
            let updates = expected.updates.clone();
            callbacks += expected.events.len();
            h.expect(expected);
            h.label = format!("case{case}/v{v}/paths{paths}/policy{policy}/frame{frame}");
            match (policy, frame) {
                (0, 1) | (1, 40) | (4, 1) | (7, 1) | (8, 1) => h.start(0, 0),
                (0, 30) | (1, 60) | (5, 10) | (7, 4) | (8, 4) => h.end(0),
                (3, 30) => {
                    h.end(0);
                    h.end(0)
                }
                (4, 2) => h.owners.clear(h.variants[0]).unwrap(),
                (4, 3) => h.start(0, 1),
                (5, 11) => h.end(1),
                _ => {}
            }
            for bank in if policy % 2 == 1 { [1, 0] } else { [0, 1] } {
                h.update(bank, cadence[frame as usize % cadence.len()])
            }
            h.finish(&state, &updates);
            frames += 1;
        }
        peak = peak.max(h.peak_materials);
    }
    assert!(r.0.is_empty());
    assert_eq!(
        (frames, callbacks),
        if full_grid {
            (1680, 1253)
        } else {
            (30240, 3752)
        }
    );
    eprintln!(
        "original line-owner cases{cases} frames{frames} callbacks{callbacks} retained-material-peak{peak} policy-capacity{}",
        P::CAPACITY
    );
}

fn owner<const N: usize, const T: usize, const C: usize>() -> Box<Owners<N, T, C, 192>> {
    let mut storage = Box::<Owners<N, T, C, 192>>::new_uninit();
    Owners::initialize(&mut storage).unwrap();
    unsafe { storage.assume_init() }
}
fn key() -> Key<192> {
    Key::native(Some(3), 31, 5, 100, None, None, Some(&[])).unwrap()
}
fn rows() -> [[u8; 5]; 15] {
    let mut rows = [[4; 5]; 15];
    rows[0] = [0; 5];
    rows
}
fn drain<const N: usize, const T: usize, const C: usize, P: Storage>(
    o: &mut OwnerStore<N, T, C, 192, P>,
) -> Vec<Event> {
    let Some(scope) = o.current_call() else {
        return vec![];
    };
    let mut events = vec![];
    while let Some(e) = o.next_call_event(scope).unwrap() {
        events.push(e)
    }
    events
}
fn tick<const N: usize, const T: usize, const C: usize, P: Storage>(
    o: &mut OwnerStore<N, T, C, 192, P>,
    v: LineVariant,
    dt: f64,
) -> Vec<Event> {
    o.begin_update(v, dt).unwrap();
    let mut events = vec![];
    while let Some(e) = o.next_event().unwrap() {
        events.push(e)
    }
    events
}
#[test]
fn admission_refusals_preserve_old_mapping_and_all_eight_pending_end_joins() {
    use wanted_round::line_presentation::{Error as ActorError, owners::Error};
    let mut o = owner::<1, 1, 1>();
    let k = key();
    let h = o.start(LineVariant::Normal, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    let before = o.view(h).map(|v| (v.state, v.members, v.attached));
    assert_eq!(
        o.start(LineVariant::Normal, &k, 31, 5, rows()),
        Err(Error::Capacity)
    );
    assert_eq!(o.lookup(LineVariant::Normal, &k), Some(h));
    assert_eq!(o.view(h).map(|v| (v.state, v.members, v.attached)), before);
    for _ in 0..8 {
        o.end_key(LineVariant::Normal, &k).unwrap();
        drain(&mut o);
    }
    let before = o.view(h).unwrap().state;
    assert_eq!(
        o.end_key(LineVariant::Normal, &k),
        Err(Error::Actor(ActorError::Capacity))
    );
    assert_eq!(o.view(h).unwrap().state, before);
    assert_eq!(o.lookup(LineVariant::Normal, &k), Some(h));
    assert!(o.usable());
    assert_eq!(
        o.begin_update(LineVariant::Normal, f64::NAN),
        Err(Error::Input)
    );
    assert!(o.usable());
    assert_eq!(o.release(h), Err(Error::State));
}
#[test]
fn removed_lookup_key_survives_actual_snapshot_and_override_timer_then_releases_explicitly() {
    use wanted_round::line_presentation::owners::Error;
    let mut o = owner::<4, 4, 8>();
    let v = LineVariant::SuperTurbo;
    let k = key();
    let old = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    let replacement = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    o.begin_update(v, 0.).unwrap();
    let mut removed = false;
    let mut traversed = vec![];
    while let Some(e) = o
        .next_event_with_materials(|m, _| traversed.push(m))
        .unwrap()
    {
        if e == (Event::Actor {
            handle: old,
            event: ActorEvent::Removed,
        }) {
            removed = true;
            assert!(o.view(old).is_some());
            assert_eq!(o.lookup(v, &k), None);
            assert_eq!(o.release(old), Err(Error::State));
            o.clear(v).unwrap();
        }
    }
    assert!(removed);
    assert!(
        traversed
            .iter()
            .any(|m| m.handle == replacement && m.segment == 3)
    );
    assert!(o.next_releasable().is_none());
    assert_eq!(o.scheduled(), 2);
    o.begin_update(v, 0.2).unwrap();
    let mut old_gate = false;
    while let Some(e) = o.next_event().unwrap() {
        if e == (Event::Actor {
            handle: old,
            event: ActorEvent::GateReady,
        }) {
            old_gate = true;
            assert!(o.view(old).is_some());
            assert_eq!(o.release(old), Err(Error::State));
        }
    }
    assert!(old_gate);
    assert_eq!(o.scheduled(), 1);
    assert_eq!(o.next_releasable(), Some(old));
    o.release(old).unwrap();
    assert!(o.view(old).is_none());
    // Clear did not complete or discard the unmapped replacement. Its skipped
    // Component timer runs on a later update; activePresentations still owns it.
    let e = tick(&mut o, v, 0.2);
    assert!(e.contains(&Event::Actor {
        handle: replacement,
        event: ActorEvent::GateReady
    }));
    assert!(o.view(replacement).unwrap().active);
    assert!(o.next_releasable().is_none());
    assert_eq!(o.release(replacement), Err(Error::State));
    let next = o.start(v, &k, 31, 5, rows()).unwrap();
    assert_ne!(next, old);
    drain(&mut o);
    assert!(o.view(old).is_none());
    assert_eq!(o.lookup(v, &k), Some(next));
}
#[test]
fn empty_geometry_completes_without_deleting_its_lookup_or_dropping_active_source_contract() {
    let mut o = owner::<2, 2, 4>();
    let k = key();
    let v = LineVariant::NormalMultiplier;
    let h = o.start(v, &k, 31, 75, rows()).unwrap();
    let e = drain(&mut o);
    assert_eq!(
        e,
        [Event::Actor {
            handle: h,
            event: ActorEvent::GateReady
        }]
    );
    assert_eq!(o.lookup(v, &k), Some(h));
    o.end_key(v, &k).unwrap();
    assert_eq!(
        drain(&mut o),
        [Event::Actor {
            handle: h,
            event: ActorEvent::Removed
        }]
    );
    assert_eq!(o.lookup(v, &k), Some(h));
    let view = o.view(h).unwrap();
    assert!(!view.active && view.mapped && view.state.removed);
    assert!(o.next_releasable().is_none());
    o.end_key(v, &k).unwrap();
    assert!(drain(&mut o).is_empty());
    o.clear(v).unwrap();
    assert_eq!(o.next_releasable(), Some(h));
    o.release(h).unwrap();
    assert_eq!(o.retained(), 0);
}
#[test]
fn nested_call_boundary_preserves_source_duplicate_failure_instead_of_overwriting_reentrant_win() {
    use wanted_round::line_presentation::owners::Error;
    let mut o = owner::<4, 4, 8>();
    let v = LineVariant::SuperTurbo;
    let k = key();
    let old = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    o.end_key(v, &k).unwrap();
    drain(&mut o);
    let outer = o.start(v, &k, 31, 5, rows()).unwrap();
    let outer_scope = o.current_call().unwrap();
    assert_eq!(
        o.next_call_event(outer_scope).unwrap(),
        Some(Event::Actor {
            handle: old,
            event: ActorEvent::Removed
        })
    );
    assert!(o.view(outer).is_none());
    let inner = o.start(v, &k, 31, 5, rows()).unwrap();
    let inner_scope = o.current_call().unwrap();
    let mut areas = 0;
    while let Some(e) = o.next_call_event(inner_scope).unwrap() {
        if matches!(e,Event::Area{handle,..}if handle==inner) {
            areas += 1;
        }
    }
    assert_eq!(areas, 1);
    assert!(o.view(outer).is_none());
    assert_eq!(o.lookup(v, &k), Some(inner));
    assert_eq!(o.next_call_event(inner_scope), Ok(None));
    assert_eq!(o.next_call_event(outer_scope), Err(Error::Duplicate));
    assert!(!o.usable());
    assert_eq!(o.lookup(v, &k), Some(inner));
    assert_eq!(o.end_key(v, &k), Err(Error::State));
}

#[test]
fn captured_material_copy_keeps_a_timerless_removed_owner_until_the_whole_pass_returns() {
    use wanted_round::line_presentation::owners::Error;
    let mut o = owner::<4, 4, 8>();
    let v = LineVariant::TurboMultiplier;
    let k = key();
    let old = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    let replacement = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    assert_eq!(o.scheduled(), 0);
    o.begin_update(v, 0.).unwrap();
    let mut removed = false;
    let mut seen = vec![];
    while let Some(e) = o.next_event_with_materials(|m, _| seen.push(m)).unwrap() {
        if e == (Event::Actor {
            handle: old,
            event: ActorEvent::Removed,
        }) {
            removed = true;
            assert_eq!(o.release(old), Err(Error::State));
            o.clear(v).unwrap();
        }
    }
    assert!(removed);
    assert!(
        seen.iter()
            .any(|m| m.handle == replacement && m.segment == 3)
    );
    assert_eq!(o.next_releasable(), Some(old));
    assert!(o.view(old).is_some());
    o.release(old).unwrap();
    assert!(o.view(old).is_none());
    assert!(o.view(replacement).unwrap().active);
}

fn shared<const M: usize>() -> Box<SharedOwners<8, 8, 16, 192, M>> {
    let mut s = Box::<SharedOwners<8, 8, 16, 192, M>>::new_uninit();
    SharedOwners::initialize(&mut s).unwrap();
    unsafe { s.assume_init() }
}
#[test]
fn shared_capacity_refuses_before_old_mapping_or_end_join_changes_and_empty_lines_need_no_materials()
 {
    use wanted_round::line_presentation::{Error as ActorError, owners::Error};
    let mut o = shared::<4>();
    let v = LineVariant::Normal;
    let k = key();
    let h = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    assert_eq!((o.material_leases(), o.material_capacity()), (4, 4));
    let old = o
        .view(h)
        .map(|v| (v.state, v.members, v.attached, v.run_duration));
    for _ in 0..3 {
        assert_eq!(o.start(v, &k, 31, 5, rows()), Err(Error::Capacity));
    }
    assert_eq!(o.lookup(v, &k), Some(h));
    assert_eq!(
        o.view(h)
            .map(|v| (v.state, v.members, v.attached, v.run_duration)),
        old
    );
    assert!(o.current_call().is_none());
    assert_eq!(o.material_leases(), 4);
    assert!(o.usable());
    let empty = o
        .start(LineVariant::NormalMultiplier, &k, 31, 75, rows())
        .unwrap();
    drain(&mut o);
    assert_eq!(o.material_leases(), 4);
    assert_eq!(o.view(empty).unwrap().actor.paths(), 0);
    o.clear(v).unwrap();
    assert_eq!(o.material_leases(), 4);
    assert_eq!(o.release(h), Err(Error::State));
    // Force a different boundary: a new material reservation fits, but the old
    // actor's eight pending source end joins are full. Roll back ONLY new slots.
    let mut o = shared::<8>();
    let h = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    for _ in 0..8 {
        o.end_key(v, &k).unwrap();
        drain(&mut o);
    }
    let before = o.view(h).unwrap().state;
    assert_eq!(
        o.start(v, &k, 31, 5, rows()),
        Err(Error::Actor(ActorError::Capacity))
    );
    assert_eq!(o.lookup(v, &k), Some(h));
    assert_eq!(o.view(h).unwrap().state, before);
    assert_eq!(o.material_leases(), 4);
    assert!(o.current_call().is_none());
    let other = Key::native(Some(3), 31, 5, 101, None, None, Some(&[])).unwrap();
    o.start(v, &other, 31, 5, rows()).unwrap();
    drain(&mut o);
    assert_eq!(o.material_leases(), 8);
}
#[test]
fn shared_materials_survive_actual_removal_snapshot_and_timer_then_recycle_after_release() {
    use wanted_round::line_presentation::owners::Error;
    let mut o = shared::<8>();
    let v = LineVariant::SuperTurbo;
    let k = key();
    let old = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    let replacement = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    tick(&mut o, v, 0.);
    assert_eq!(o.material_leases(), 8);
    o.begin_update(v, 0.).unwrap();
    let mut removed = false;
    while let Some(e) = o.next_event().unwrap() {
        if e == (Event::Actor {
            handle: old,
            event: ActorEvent::Removed,
        }) {
            removed = true;
            assert_eq!(o.release(old), Err(Error::State));
            o.clear(v).unwrap();
            assert_eq!(o.material_leases(), 8);
        }
    }
    assert!(removed);
    assert!(o.next_releasable().is_none());
    assert_eq!(o.scheduled(), 2);
    o.begin_update(v, 0.2).unwrap();
    let mut gate = false;
    while let Some(e) = o.next_event().unwrap() {
        if e == (Event::Actor {
            handle: old,
            event: ActorEvent::GateReady,
        }) {
            gate = true;
            assert_eq!(o.release(old), Err(Error::State));
            assert_eq!(o.material_leases(), 8);
        }
    }
    assert!(gate);
    assert_eq!(o.next_releasable(), Some(old));
    o.release(old).unwrap();
    assert_eq!(o.material_leases(), 4);
    assert!(o.view(old).is_none());
    assert!(o.view(replacement).is_some());
    let next = o.start(v, &k, 31, 5, rows()).unwrap();
    drain(&mut o);
    assert_ne!(old, next);
    assert_eq!(o.material_leases(), 8);
    assert_eq!(o.lookup(v, &k), Some(next));
    assert_eq!(o.release(old), Err(Error::State));
    assert_eq!(o.material_leases(), 8);
}

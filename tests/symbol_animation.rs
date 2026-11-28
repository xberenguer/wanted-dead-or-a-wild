use wanted_round::{
    symbol_animation::*,
    tile_animation::{self as tile, Animation, Future, Material, Tile},
};
type Engine = Symbols<2, 16, 16, 16, 8>;
#[derive(Clone)]
struct Surface {
    tile: Option<Tile>,
    width: Option<f64>,
    height: Option<f64>,
    stencil: Option<u32>,
}
impl Material for Surface {
    fn targets(&self) -> usize {
        1
    }
    fn diffuse(&self, _: u8) -> Option<Tile> {
        self.tile
    }
    fn width(&self, _: u8) -> Option<f64> {
        self.width
    }
    fn height(&self, _: u8) -> Option<f64> {
        self.height
    }
    fn set_diffuse(&mut self, _: u8, v: Option<Tile>) {
        self.tile = v
    }
    fn set_width(&mut self, _: u8, v: Option<f64>) {
        self.width = v
    }
    fn set_height(&mut self, _: u8, v: Option<f64>) {
        self.height = v
    }
}
struct Item {
    node: Node,
    material: Surface,
    parent: Option<Symbol>,
    name: Option<Name>,
}
struct Graph {
    nodes: Vec<Item>,
    children: [Vec<Element>; 2],
}
impl Graph {
    fn new() -> Self {
        let mut g = Self {
            nodes: Vec::new(),
            children: core::array::from_fn(|_| Vec::new()),
        };
        for i in 0..2 {
            g.nodes.push(Item {
                node: Node {
                    position: [0.; 3],
                    flags: 131074,
                    mesh_scale: [0.625, 0.75],
                    mesh_flags: 131072,
                },
                material: Surface {
                    tile: Some(Tile(9001 + i as u32)),
                    width: Some(350.),
                    height: Some(350.),
                    stencil: Some(778 + i as u32),
                },
                parent: Some(Symbol(i as u16 + 1)),
                name: None,
            });
            g.children[i].push(Element(i as u32 + 1))
        }
        g
    }
}
impl Scene for Graph {
    type Surface = Surface;
    fn base(&self, s: Symbol) -> Result<Element, Error> {
        self.children
            .get(s.0 as usize - 1)
            .and_then(|v| v.first())
            .copied()
            .ok_or(Error::Scene)
    }
    fn overlay(&self, s: Symbol, n: Name) -> Option<Element> {
        self.children[s.0 as usize - 1]
            .iter()
            .copied()
            .find(|e| self.nodes[e.0 as usize - 1].name == Some(n))
    }
    fn create_overlay(
        &mut self,
        s: Symbol,
        n: Name,
        tile: Option<Tile>,
        clip: usize,
        b: &Bank<'_, '_>,
    ) -> Result<Element, Error> {
        let a = b.clips[clip];
        let e = Element(self.nodes.len() as u32 + 1);
        self.nodes.push(Item {
            node: Node {
                position: [0.; 3],
                flags: 131074,
                mesh_scale: [a.width / 512., a.height / 512.],
                mesh_flags: 131072,
            },
            material: Surface {
                tile,
                width: Some(a.width),
                height: Some(a.height),
                stencil: None,
            },
            parent: Some(s),
            name: Some(n),
        });
        self.children[s.0 as usize - 1].push(e);
        Ok(e)
    }
    fn node(&self, e: Element) -> Result<Node, Error> {
        self.nodes
            .get(e.0 as usize - 1)
            .map(|n| n.node)
            .ok_or(Error::Scene)
    }
    fn node_mut(&mut self, e: Element) -> Result<&mut Node, Error> {
        self.nodes
            .get_mut(e.0 as usize - 1)
            .map(|n| &mut n.node)
            .ok_or(Error::Scene)
    }
    fn material_mut(&mut self, e: Element) -> Result<&mut Surface, Error> {
        self.nodes
            .get_mut(e.0 as usize - 1)
            .map(|n| &mut n.material)
            .ok_or(Error::Scene)
    }
    fn child_count(&self, s: Symbol) -> usize {
        self.children[s.0 as usize - 1].len()
    }
    fn child_at(&self, s: Symbol, index: usize) -> Option<Element> {
        self.children[s.0 as usize - 1].get(index).copied()
    }
    fn animation_child(&self, e: Element) -> bool {
        self.nodes[e.0 as usize - 1].name.is_some()
    }
    fn detach(&mut self, e: Element) -> Result<(), Error> {
        let n = &mut self.nodes[e.0 as usize - 1];
        if let Some(p) = n.parent.take() {
            let children = &mut self.children[p.0 as usize - 1];
            let at = children.iter().position(|&v| v == e).ok_or(Error::Scene)?;
            children.remove(at);
        }
        Ok(())
    }
    fn stencil(&self, e: Element) -> Result<Option<u32>, Error> {
        Ok(self.nodes[e.0 as usize - 1].material.stencil)
    }
    fn set_stencil(&mut self, e: Element, s: Option<u32>) -> Result<(), Error> {
        self.nodes[e.0 as usize - 1].material.stencil = s;
        Ok(())
    }
}
fn float(v: Option<f64>) -> String {
    v.map_or_else(|| "-".into(), |v| format!("{:016x}", v.to_bits()))
}
fn optional<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "-".into(), |v| v.to_string())
}
fn texture(v: Option<Tile>) -> String {
    optional(v.map(|t| t.0))
}
fn future(v: Option<Future>) -> String {
    match v {
        None => "-".into(),
        Some(Future::Silent) => "s".into(),
        Some(Future::Observed(n)) => n.to_string(),
    }
}
fn core(s: tile::Snapshot, public: Option<Future>) -> String {
    let play = if matches!(s.play, Some(Future::Observed(_))) {
        public
    } else {
        s.play
    };
    vec![
        optional(s.animation),
        optional(s.transition.map(|t| t.0)),
        optional(s.transition.and_then(|t| t.1)),
        s.current.to_string(),
        s.start.to_string(),
        s.end.to_string(),
        optional(s.end_override),
        texture(s.original),
        texture(s.reset),
        float(s.width_before),
        float(s.height_before),
        float(Some(s.time)),
        float(Some(s.duration)),
        s.loops.to_string(),
        future(play),
        future(s.stop),
    ]
    .join("/")
}
fn snapshot(e: &Engine, b: &Bank<'_, '_>, g: &Graph) -> String {
    let mut owners = Vec::new();
    for symbol in [Symbol(1), Symbol(2)] {
        let s = e.state(symbol).unwrap();
        let mut handles = [Handle::EMPTY; 16];
        let n = e.mapped_handles(symbol, &mut handles).unwrap();
        let active = handles[..n]
            .iter()
            .map(|&h| {
                format!(
                    "{}:{}:{}:{}",
                    e.name(h).unwrap().0,
                    e.element(h).unwrap().0,
                    e.creation_clip(h).unwrap(),
                    core(e.tile_snapshot(h).unwrap(), e.play_future(h).unwrap())
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let done = (1..=5)
            .filter_map(|n| {
                e.done_state(symbol, Name(n))
                    .map(|(f, r)| format!("{}:{}:{}", n, future(Some(f)), u8::from(r)))
            })
            .collect::<Vec<_>>()
            .join(",");
        owners.push(
            vec![
                float(s.duration),
                optional(s.override_name.map(|n| n.0)),
                s.queue.map_or_else(
                    || "-".into(),
                    |q| format!("{}:{}", q.definition, float(Some(q.delay))),
                ),
                if active.is_empty() {
                    "-".into()
                } else {
                    active
                },
                if done.is_empty() { "-".into() } else { done },
                g.children[symbol.0 as usize - 1]
                    .iter()
                    .map(|e| e.0.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ]
            .join(";"),
        )
    }
    let nodes = g
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let mut v = vec![
                (i + 1).to_string(),
                optional(n.parent.map(|s| s.0)),
                n.name.map_or(0, |n| n.0).to_string(),
                n.node.flags.to_string(),
            ];
            v.extend(n.node.position.map(|v| float(Some(v))));
            v.push(n.node.mesh_flags.to_string());
            v.extend(n.node.mesh_scale.map(|v| float(Some(v))));
            v.extend([
                texture(n.material.tile),
                float(n.material.width),
                float(n.material.height),
                optional(n.material.stencil),
            ]);
            v.join(":")
        })
        .collect::<Vec<_>>()
        .join(",");
    let clips = b
        .clips
        .iter()
        .map(|a| format!("{}:{}", u8::from(a.looping), float(Some(a.fps))))
        .collect::<Vec<_>>()
        .join(",");
    let defs = b
        .definitions
        .iter()
        .map(|d| format!("{}:{}", d.name.0, texture(d.tile)))
        .collect::<Vec<_>>()
        .join(",");
    format!("{}#{nodes}#{clips}#{defs}", owners.join("~"))
}
fn capture(
    stage: &str,
    s: Option<Symbol>,
    tag: Option<u32>,
    e: &Engine,
    b: &Bank<'_, '_>,
    g: &Graph,
    out: &mut Vec<String>,
) {
    out.push(format!(
        "{stage}|{}|{}|{}",
        optional(s.map(|s| s.0)),
        optional(tag),
        snapshot(e, b, g)
    ))
}
fn drain(
    scope: Scope,
    s: Symbol,
    e: &mut Engine,
    b: &mut Bank<'_, '_>,
    g: &mut Graph,
    out: &mut Vec<String>,
) {
    while let Some(Event::Complete(tag)) = e.next_event(scope, b, g).unwrap() {
        capture("enter", Some(s), Some(tag), e, b, g, out);
        let commands: &[&str] = match tag {
            1001 => &["p,1,2,0,1002"],
            2001 => &["p,1,1,0.05,2002"],
            3001 => &["c,1", "p,1,2,0,3002"],
            4001 => &["p,2,5,0,4002"],
            5001 => &["s,1"],
            6001 => &["c,1", "p,1,2,0,6002"],
            7001 => &["v,1,99", "p,1,2,0,7002", "v,1,0"],
            _ => &[],
        };
        for c in commands {
            exec(c, e, b, g, out)
        }
        capture("leave", Some(s), Some(tag), e, b, g, out)
    }
    while let Some(h) = e.next_releasable() {
        e.release(h).unwrap();
    }
}
fn exec(command: &str, e: &mut Engine, b: &mut Bank<'_, '_>, g: &mut Graph, out: &mut Vec<String>) {
    let f: Vec<_> = command.split(',').collect();
    let s = Symbol(f[1].parse().unwrap());
    let scope = match f[0] {
        "p" => Some(
            e.begin_play(
                s,
                Name(f[2].parse().unwrap()),
                f[3].parse().unwrap(),
                Future::Observed(f[4].parse().unwrap()),
            )
            .unwrap(),
        ),
        "u" => Some(e.begin_update(s, f[2].parse().unwrap()).unwrap()),
        "c" => Some(e.begin_cancel(s).unwrap()),
        "s" => Some(e.begin_stop(s).unwrap()),
        "v" => {
            let n = f[2].parse::<u16>().unwrap();
            e.set_override(s, if n == 0 { None } else { Some(Name(n)) })
                .unwrap();
            None
        }
        "f" => {
            e.set_speed(s, f[2].parse().unwrap(), b).unwrap();
            None
        }
        "t" => {
            e.stencil_animations(s, f[2] == "1", g).unwrap();
            None
        }
        _ => panic!("{command}"),
    };
    if let Some(scope) = scope {
        drain(scope, s, e, b, g, out)
    }
}
#[test]
fn original_named_maps_queues_overlays_callbacks_and_shared_descriptors_match() {
    let mut groups = include_str!("fixtures/symbol_owner/goldens.txt").split("case|");
    assert!(groups.next().unwrap().starts_with('#'));
    let mut cases = 0;
    let mut snapshots = 0;
    for group in groups {
        let (head, body) = group.split_once('\n').unwrap();
        let variant: usize = head.split(',').next().unwrap().parse().unwrap();
        let frames: [Vec<_>; 4] = core::array::from_fn(|i| {
            (0..[42, 41, 25, 6][i])
                .map(|j| Some(Tile((100 + i * 100 + j) as u32)))
                .collect()
        });
        let mut clips: [Animation<'_>; 4] = core::array::from_fn(|i| Animation {
            frames: &frames[i],
            width: [350., 350., 340., 270.][i],
            height: [350., 350., 340., 240.][i],
            fps: [35., 35., 30., 20.][i],
            looping: i == 2,
            start: 0,
            end: None,
            reset: None,
            target: 0,
        });
        let styles: [Style; 4] = core::array::from_fn(|i| Style {
            overlay: i == 1 || i == 3,
            scale: if i == 1 {
                0.48
            } else if i == 3 {
                1.25
            } else {
                1.
            },
            offset: if i == 3 { Some([-0.1, 0.2, 0.3]) } else { None },
            replace: i == 3 || i == 1 && variant % 2 == 1,
            remain_after_replace: i == 3,
            keep_overlay_visible: i == 1 && variant % 2 == 0,
            reset_scale: i != 0 || variant < 2,
        });
        let mut defs: [Definition; 4] = core::array::from_fn(|i| Definition {
            name: Name(i as u16 + 1),
            tile: None,
            clip: i,
        });
        let bindings: [Binding; 5] = core::array::from_fn(|i| Binding {
            symbol: None,
            name: Name(i as u16 + 1),
            definition: if i == 4 { 0 } else { i },
        });
        let mut b = Bank {
            bindings: &bindings,
            definitions: &mut defs,
            clips: &mut clips,
            styles: &styles,
        };
        let mut g = Graph::new();
        let mut storage = Box::<Engine>::new_uninit();
        let e = Engine::initialize(&mut storage).unwrap();
        e.register(Symbol(1)).unwrap();
        e.register(Symbol(2)).unwrap();
        let expected: Vec<_> = body.lines().filter(|l| !l.is_empty()).collect();
        let mut actual = Vec::new();
        capture("initial", None, None, e, &b, &g, &mut actual);
        for line in &expected {
            let command = line.split('|').next().unwrap();
            if matches!(
                command.as_bytes().first(),
                Some(b'p' | b'u' | b'c' | b's' | b'v' | b'f' | b't')
            ) {
                exec(command, e, &mut b, &mut g, &mut actual);
                capture(command, None, None, e, &b, &g, &mut actual)
            }
        }
        assert_eq!(actual.len(), expected.len(), "case {head}");
        for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
            assert_eq!(a, b, "case{head} snapshot{i}")
        }
        snapshots += actual.len();
        cases += 1;
    }
    assert_eq!(cases, 180);
    assert_eq!(snapshots, 27348);
}
fn small_bank(f: impl FnOnce(&mut Engine, &mut Bank<'_, '_>, &mut Graph)) {
    let frames = [Some(Tile(100)); 3];
    let mut clips = [Animation {
        frames: &frames,
        width: 350.,
        height: 350.,
        fps: 35.,
        looping: false,
        start: 0,
        end: None,
        reset: None,
        target: 0,
    }];
    let styles = [Style {
        overlay: false,
        scale: 1.,
        offset: None,
        replace: false,
        remain_after_replace: false,
        keep_overlay_visible: false,
        reset_scale: true,
    }];
    let mut defs = [Definition {
        name: Name(1),
        tile: None,
        clip: 0,
    }];
    let bindings = [Binding {
        symbol: None,
        name: Name(1),
        definition: 0,
    }];
    let mut b = Bank {
        bindings: &bindings,
        definitions: &mut defs,
        clips: &mut clips,
        styles: &styles,
    };
    let mut g = Graph::new();
    let mut storage = Box::<Engine>::new_uninit();
    let e = Engine::initialize(&mut storage).unwrap();
    e.register(Symbol(1)).unwrap();
    e.register(Symbol(2)).unwrap();
    f(e, &mut b, &mut g)
}
#[test]
fn suspended_old_map_members_cannot_be_released_during_nested_cancellation() {
    small_bank(|e, b, g| {
        let root = e
            .begin_play(Symbol(1), Name(1), 0.01, Future::Observed(77))
            .unwrap();
        assert!(e.next_event(root, b, g).unwrap().is_none());
        let parent = e.begin_update(Symbol(1), 1.).unwrap();
        assert_eq!(
            e.next_event(parent, b, g).unwrap(),
            Some(Event::Complete(77))
        );
        let mut ids = [Handle::EMPTY; 16];
        assert_eq!(e.mapped_handles(Symbol(1), &mut ids).unwrap(), 1);
        let old = ids[0];
        assert_eq!(e.release(old), Err(Error::Referenced));
        let child = e.begin_cancel(Symbol(1)).unwrap();
        assert_eq!(e.next_event(parent, b, g), Err(Error::Scope));
        assert!(e.next_event(child, b, g).unwrap().is_none());
        assert_eq!(e.release(old), Err(Error::Referenced));
        assert_eq!(e.next_releasable(), None);
        assert!(e.next_event(parent, b, g).unwrap().is_none());
        assert_eq!(e.next_event(parent, b, g), Err(Error::Scope));
        assert_eq!(e.next_releasable(), Some(old));
        assert_eq!(e.release(old).unwrap(), Element(1));
        assert!(e.tile_snapshot(old).is_err());
        let next = e
            .begin_play(Symbol(1), Name(1), 0., Future::Observed(78))
            .unwrap();
        assert!(e.next_event(next, b, g).unwrap().is_none());
        assert_eq!(e.mapped_handles(Symbol(1), &mut ids).unwrap(), 1);
        assert!(ids[0].key() > old.key());
        assert_eq!(e.begin_update(Symbol(1), f64::NAN), Err(Error::Input));
        assert_eq!(e.register(Symbol(0)), Err(Error::Symbol));
        assert_eq!(e.register(Symbol(1)), Err(Error::State));
    });
}
#[test]
fn pooled_object_reuse_retains_its_queue_and_duration_without_retargeting() {
    use wanted_round::reel_objects::{Fresh, Provenance, Registration, Retained};
    let mut storage = Box::<Retained<4, 2>>::new_uninit();
    let m = Retained::initialize(
        &mut storage,
        &[
            Registration {
                kind: 1,
                preallocate: 1,
            },
            Registration {
                kind: 6,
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
    let handle = m.checkout(1, fresh).unwrap();
    m.parent_write(handle, true).unwrap();
    let s = Symbol::pooled(handle);
    assert_eq!(s, Symbol(1));
    small_bank(|e, b, g| {
        let start = e.begin_play(s, Name(1), 0.5, Future::Observed(91)).unwrap();
        assert!(e.next_event(start, b, g).unwrap().is_none());
        let before = e.state(s).unwrap();
        m.begin_remove(handle).unwrap();
        e.set_override(s, None).unwrap();
        let cancel = e.begin_cancel(s).unwrap();
        assert!(e.next_event(cancel, b, g).unwrap().is_none());
        assert!(m.finish_remove(handle).unwrap());
        m.parent_write(handle, false).unwrap();
        let reused = m.checkout(1, fresh).unwrap();
        assert_eq!(reused, handle);
        m.parent_write(reused, true).unwrap();
        assert_eq!(
            e.state(Symbol::pooled(reused)).unwrap().duration,
            before.duration
        );
        assert_eq!(
            e.state(s).unwrap().queue.unwrap().delay,
            before.queue.unwrap().delay
        );
        let update = e.begin_update(Symbol::pooled(reused), 0.6).unwrap();
        assert!(e.next_event(update, b, g).unwrap().is_none());
        let mut ids = [Handle::EMPTY; 16];
        assert_eq!(e.mapped_handles(s, &mut ids).unwrap(), 1);
        assert_eq!(e.mapped_handles(Symbol(2), &mut ids).unwrap(), 0);
        assert!(e.state(s).unwrap().queue.is_none());
        assert_eq!(e.done_state(s, Name(1)), None);
        assert_eq!(m.state(reused).unwrap().kind, 1);
        assert_eq!(m.state(reused).unwrap().references, None);
    });
}

#[test]
fn presentation_races_use_real_pooled_activity_and_requested_catalog_loop_with_overrides() {
    use wanted_round::{
        animation_presentation as ap, presentation_instances as pi,
        presentation_timers::{Cursor, TimerPool},
        reel_objects::{Fresh, Provenance, Registration, Retained},
        win_key::Key,
    };
    type Owner = pi::Instances<8, 8, 8, 8, 192, 1, 8>;
    type Front = ap::Presentations<8, 8>;
    fn drain(
        scope: ap::Scope,
        f: &mut Front,
        o: &mut Owner,
        e: &mut Engine,
        b: &mut Bank<'_, '_>,
        g: &mut Graph,
        m: &mut Retained<4, 2>,
        h: wanted_round::reel_objects::Handle,
        callbacks: &mut Vec<ap::Callback>,
        timers: &mut TimerPool<8, 1>,
        complete: &mut usize,
    ) {
        while let Some(event) = f.next_event(scope, o).unwrap() {
            match event {
                ap::Event::Activate { symbol, front, .. } => {
                    assert_eq!(symbol, Symbol::pooled(h));
                    assert!(!front);
                    m.activate_after_front_work(h).unwrap();
                }
                ap::Event::Play {
                    cell,
                    symbol,
                    name,
                    delay,
                } => {
                    let s = e
                        .begin_play(symbol, name, delay, Future::Observed(cell.value()))
                        .unwrap();
                    while let Some(Event::Complete(tag)) = e.next_event(s, b, g).unwrap() {
                        assert_eq!(tag, cell.value());
                        if let Some(child) = f.begin_symbol_done(cell).unwrap() {
                            drain(child, f, o, e, b, g, m, h, callbacks, timers, complete)
                        }
                    }
                    f.play_result(
                        scope,
                        e.state(symbol).unwrap().duration,
                        b.requested_loop(symbol, name).unwrap(),
                    )
                    .unwrap();
                }
                ap::Event::Schedule {
                    callback,
                    reg,
                    seconds,
                } => {
                    callbacks.push(callback);
                    timers
                        .schedule_source(reg, seconds, callbacks.len() as u32)
                        .unwrap()
                }
                ap::Event::Deactivate { symbol, front, .. } => {
                    assert_eq!(symbol, Symbol::pooled(h));
                    assert!(!front);
                    m.deactivate(h).unwrap()
                }
                ap::Event::Complete(_) => *complete += 1,
                ap::Event::Returned(_) | ap::Event::Publish { .. } => {}
            }
        }
    }
    for requested_loop in [false, true] {
        let mut retained_storage = Box::<Retained<4, 2>>::new_uninit();
        let m = Retained::initialize(
            &mut retained_storage,
            &[
                Registration {
                    kind: 1,
                    preallocate: 1,
                },
                Registration {
                    kind: 6,
                    preallocate: 1,
                },
            ],
            Provenance::NativePolicy { sha256: [7; 32] },
        )
        .unwrap();
        let h = m
            .checkout(
                1,
                Fresh {
                    x: 0.,
                    y: 0.,
                    z: 0.,
                    resting_z: 0.,
                    visible: true,
                    layer: 0,
                    flags: 2,
                    stenciled: None,
                },
            )
            .unwrap();
        m.parent_write(h, true).unwrap();
        let mut os = Box::<Owner>::new_uninit();
        let o = Owner::initialize(&mut os).unwrap();
        o.register(
            0,
            pi::Config {
                duration: None,
                has_end_duration: false,
                indefinite: false,
            },
        )
        .unwrap();
        let key = Key::native(Some(1), 1, 1, 100, None, None, None).unwrap();
        let call = o
            .begin_create(0, &key, pi::Win(0x1_0000_0001), Some(4))
            .unwrap();
        let mut instance = None;
        while let Some(event) = o.next_event(call).unwrap() {
            if let pi::Event::Created(h) = event {
                instance = Some(h)
            }
        }
        let instance = instance.unwrap();
        let mut fs = Box::<Front>::new_uninit();
        let f = Front::initialize(&mut fs).unwrap();
        let mut callbacks = Vec::new();
        let mut timers = TimerPool::<8, 1>::new();
        let mut complete = 0;
        small_bank(|e, original, g| {
            let mut clips = [original.clips[0]; 2];
            clips[1].fps = 10.;
            clips[1].looping = true;
            let mut definitions = [
                Definition {
                    name: Name(1),
                    tile: None,
                    clip: 0,
                },
                Definition {
                    name: Name(2),
                    tile: None,
                    clip: 1,
                },
            ];
            let bindings = [
                Binding {
                    symbol: None,
                    name: Name(1),
                    definition: 0,
                },
                Binding {
                    symbol: None,
                    name: Name(2),
                    definition: 1,
                },
            ];
            let styles = [original.styles[0]; 2];
            let b = &mut Bank {
                bindings: &bindings,
                definitions: &mut definitions,
                clips: &mut clips,
                styles: &styles,
            };
            let (requested, effective) = if requested_loop {
                (Name(2), Name(1))
            } else {
                (Name(1), Name(2))
            };
            e.set_override(Symbol::pooled(h), Some(effective)).unwrap();
            assert!(!b.requested_loop(Symbol::pooled(h), Name(99)).unwrap());
            let (cell, scope) = f
                .begin_present(
                    o,
                    instance,
                    Symbol::pooled(h),
                    0,
                    0.,
                    ap::Config {
                        duration: ap::Duration::Undefined,
                        name: requested,
                        bring_to_front: false,
                    },
                    false,
                )
                .unwrap();
            drain(
                scope,
                f,
                o,
                e,
                b,
                g,
                m,
                h,
                &mut callbacks,
                &mut timers,
                &mut complete,
            );
            let scope = f.begin_observe(cell).unwrap();
            drain(
                scope,
                f,
                o,
                e,
                b,
                g,
                m,
                h,
                &mut callbacks,
                &mut timers,
                &mut complete,
            );
            assert_eq!(m.state(h).unwrap().references, Some(1));
            assert_eq!(o.config(0).unwrap().indefinite, requested_loop);
            let duration = e.state(Symbol::pooled(h)).unwrap().duration.unwrap();
            assert_eq!(o.view(instance).unwrap().metrics.run, Some(duration));
            assert_eq!(duration, if requested_loop { 3. / 35. } else { 3. / 10. });
            let update = e.begin_update(Symbol::pooled(h), 1.).unwrap();
            let mut emitted = 0;
            while let Some(Event::Complete(token)) = e.next_event(update, b, g).unwrap() {
                assert_eq!(token, cell.value());
                emitted += 1;
                let scope = f.begin_symbol_done(cell).unwrap().unwrap();
                drain(
                    scope,
                    f,
                    o,
                    e,
                    b,
                    g,
                    m,
                    h,
                    &mut callbacks,
                    &mut timers,
                    &mut complete,
                )
            }
            assert_eq!(emitted, 1);
            assert_eq!(complete, 1);
            assert_eq!(
                m.state(h).unwrap().references,
                if requested_loop { Some(1) } else { None }
            );
            assert_eq!(timers.live(), 2);
            for _ in 0..2 {
                let mut cursor = Cursor::new(0, 2.).unwrap();
                while let Some(id) = timers.next_expired(&mut cursor) {
                    if let Some(scope) = f.begin_timer(callbacks[id as usize - 1]).unwrap() {
                        drain(
                            scope,
                            f,
                            o,
                            e,
                            b,
                            g,
                            m,
                            h,
                            &mut callbacks,
                            &mut timers,
                            &mut complete,
                        )
                    }
                }
            }
            assert_eq!(timers.live(), 0);
            assert_eq!(complete, 1);
            f.release(cell).unwrap();
        });
    }
}
